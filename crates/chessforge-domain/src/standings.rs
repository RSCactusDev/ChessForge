//! Standings and tiebreaks, always computed from results (never stored).
//!
//! Follows the FIDE Tiebreak Regulations (Handbook C.07, version of 1 March 2026) and
//! the decisions where C.07 is silent, recorded in docs/spec.md §7:
//! - forfeits are regular games (C.07 15.2);
//! - a bye scores its bye points but adds nothing to DE, SB or Koya; a 1-point bye
//!   counts for WIN;
//! - players withdrawn with [`WithdrawalTreatment::Annul`] are left out entirely.

use std::collections::HashMap;

use serde::Serialize;

use crate::{
    Color, Outcome, Points, RoundStatus, Tiebreak, Tournament, TournamentError, TournamentPlayerId,
    TournamentStatus, WithdrawalTreatment,
};

/// A tiebreak value. Each tiebreak always uses the same unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(tag = "unit", content = "value", rename_all = "camelCase")]
pub enum TiebreakValue {
    /// In half-points, like scores. Used by Koya.
    Points(Points),
    /// In quarter-points: 259 is 64¾. Used by Sonneborn-Berger and direct encounter
    /// (which averages a pair's two games in double round-robin).
    QuarterPoints(u32),
    /// A count. Used by WIN and WON.
    Count(u32),
}

impl TiebreakValue {
    fn key(self) -> u32 {
        match self {
            TiebreakValue::Points(p) => p.half_points(),
            TiebreakValue::QuarterPoints(n) | TiebreakValue::Count(n) => n,
        }
    }
}

/// One tiebreak's value for a player, in the tournament's tiebreak order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct TiebreakScore {
    pub tiebreak: Tiebreak,
    /// `None` for direct encounter when the player wasn't in a tie it could be applied
    /// to (not tied on points, or the tied players haven't all met yet).
    pub value: Option<TiebreakValue>,
}

/// A player's line in the standings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Standing {
    pub player: TournamentPlayerId,
    /// 1-based place. Players still tied after every tiebreak share it:
    /// `place` 3 with `place_to` 4 is shown as `3–4`.
    pub place: u16,
    /// Equal to `place` when the place isn't shared.
    pub place_to: u16,
    pub points: Points,
    pub tiebreaks: Vec<TiebreakScore>,
}

impl Standing {
    pub fn is_shared(&self) -> bool {
        self.place != self.place_to
    }
}

/// Standings after a round.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Standings {
    /// The last round counted; 0 before any round is closed.
    pub after_round: u16,
    /// Best first. Players sharing a place are listed by start number.
    pub ranked: Vec<Standing>,
    /// Players withdrawn with their games annulled: not ranked, listed below.
    pub annulled: Vec<TournamentPlayerId>,
}

impl Tournament {
    /// Standings after the last closed round.
    pub fn standings(&self) -> Result<Standings, TournamentError> {
        let last_closed = self
            .rounds
            .iter()
            .filter(|r| r.status == RoundStatus::Closed)
            .map(|r| r.number)
            .max()
            .unwrap_or(0);
        self.standings_after(last_closed)
    }

    /// Standings counting rounds 1 to `round`, which must be closed (0: before round 1).
    /// Withdrawals are applied as they stand now.
    pub fn standings_after(&self, round: u16) -> Result<Standings, TournamentError> {
        if self.status == TournamentStatus::Draft {
            return Err(TournamentError::NotStarted);
        }
        if round > 0 {
            let r = self.round(round).ok_or(TournamentError::RoundNotFound)?;
            if r.status != RoundStatus::Closed {
                return Err(TournamentError::RoundNotClosed);
            }
        }
        // Rounds are closed in order, so every round up to `round` is closed.
        Ok(Calculation::new(self, round).standings())
    }
}

/// Everything the tiebreaks need, with ranked players by index.
struct Calculation<'a> {
    tournament: &'a Tournament,
    after_round: u16,
    players: Vec<TournamentPlayerId>,
    /// Sort key for players sharing a place: start number, then ID.
    order_key: Vec<(u16, i64)>,
    /// In half-points.
    points: Vec<u32>,
    /// WIN: rounds won with or without playing.
    wins: Vec<u32>,
    /// WON: games won over the board.
    won: Vec<u32>,
    /// Each counted game as (opponent index, half-points scored).
    games: Vec<Vec<(usize, u32)>>,
    /// The maximum possible score (Koya), in half-points.
    max_points: u32,
}

impl<'a> Calculation<'a> {
    fn new(tournament: &'a Tournament, after_round: u16) -> Self {
        let annulled = |id| {
            tournament
                .withdrawal_of(id)
                .is_some_and(|w| w.treatment == WithdrawalTreatment::Annul)
        };
        let ranked: Vec<_> = tournament
            .players
            .iter()
            .filter(|p| !annulled(p.id))
            .collect();
        let index: HashMap<TournamentPlayerId, usize> =
            ranked.iter().enumerate().map(|(i, p)| (p.id, i)).collect();
        let n = ranked.len();
        let bye_points = tournament.settings.bye_points().points().half_points();

        let mut calc = Calculation {
            tournament,
            after_round,
            players: ranked.iter().map(|p| p.id).collect(),
            order_key: ranked
                .iter()
                .map(|p| (p.start_number.map_or(u16::MAX, |s| s.get()), p.id.0))
                .collect(),
            points: vec![0; n],
            wins: vec![0; n],
            won: vec![0; n],
            games: vec![Vec::new(); n],
            max_points: 0,
        };
        // The most each player could have scored in the counted rounds.
        let mut possible = vec![0u32; n];

        for round in tournament.rounds.iter().filter(|r| r.number <= after_round) {
            for (board, game) in (1u16..).zip(&round.games) {
                let (Some(&white), Some(&black)) = (index.get(&game.white), index.get(&game.black))
                else {
                    continue; // against an annulled player
                };
                let Some(result) = round.result(board) else {
                    continue;
                };
                for (me, opponent, color) in
                    [(white, black, Color::White), (black, white, Color::Black)]
                {
                    let scored = result.points(color).half_points();
                    calc.points[me] += scored;
                    calc.games[me].push((opponent, scored));
                    possible[me] += Points::ONE.half_points();
                    if result.outcome(color) == Outcome::Win {
                        calc.wins[me] += 1;
                        if result.is_played() {
                            calc.won[me] += 1;
                        }
                    }
                }
            }
            if let Some(&player) = round.bye.as_ref().and_then(|b| index.get(b)) {
                calc.points[player] += bye_points;
                possible[player] += bye_points;
                if bye_points == Points::ONE.half_points() {
                    calc.wins[player] += 1;
                }
            }
            // Requested ½-point byes and absences: points without a game, never a win.
            for absence in &round.absences {
                if let Some(&player) = index.get(&absence.player) {
                    let points = absence.kind.points().half_points();
                    calc.points[player] += points;
                    possible[player] += points;
                }
            }
        }
        calc.max_points = possible.into_iter().max().unwrap_or(0);
        calc
    }

    fn standings(&self) -> Standings {
        let tiebreaks = self.tournament.settings.tiebreaks().as_slice();
        let mut blocks = Vec::new();
        let mut direct_encounter = HashMap::new();
        let everyone: Vec<usize> = (0..self.players.len()).collect();
        self.rank(everyone, 0, &mut blocks, &mut direct_encounter);

        let mut ranked = Vec::with_capacity(self.players.len());
        let mut place: u16 = 1;
        for block in blocks {
            let size = u16::try_from(block.len()).unwrap_or(u16::MAX);
            let place_to = place.saturating_add(size - 1);
            for p in block {
                ranked.push(Standing {
                    player: self.players[p],
                    place,
                    place_to,
                    points: Points::from_half_points(self.points[p]),
                    tiebreaks: tiebreaks
                        .iter()
                        .map(|&tiebreak| TiebreakScore {
                            tiebreak,
                            value: match tiebreak {
                                Tiebreak::DirectEncounter => direct_encounter
                                    .get(&p)
                                    .copied()
                                    .map(TiebreakValue::QuarterPoints),
                                _ => self.value(tiebreak, p),
                            },
                        })
                        .collect(),
                });
            }
            place = place_to.saturating_add(1);
        }

        Standings {
            after_round: self.after_round,
            ranked,
            annulled: self
                .tournament
                .players
                .iter()
                .map(|p| p.id)
                .filter(|id| !self.players.contains(id))
                .collect(),
        }
    }

    /// Ranks `group` (players equal on everything before `level`) into blocks of
    /// players that share a place, best first. Level 0 is points; level `i` is the
    /// `i`-th tiebreak. Applied only within each group still tied (C.07 4.2).
    fn rank(
        &self,
        mut group: Vec<usize>,
        level: usize,
        blocks: &mut Vec<Vec<usize>>,
        direct_encounter: &mut HashMap<usize, u32>,
    ) {
        let tiebreaks = self.tournament.settings.tiebreaks().as_slice();
        if group.len() <= 1 || level > tiebreaks.len() {
            group.sort_by_key(|&p| self.order_key[p]);
            blocks.push(group);
            return;
        }
        let tiebreak = level.checked_sub(1).map(|i| tiebreaks[i]);
        let values: Vec<u32> = match tiebreak {
            None => group.iter().map(|&p| self.points[p]).collect(),
            Some(Tiebreak::DirectEncounter) => match self.direct_encounter(&group) {
                Some(values) => {
                    for (&p, &v) in group.iter().zip(&values) {
                        direct_encounter.entry(p).or_insert(v);
                    }
                    values
                }
                // Not all tied players have met: go on to the next tiebreak.
                None => return self.rank(group, level + 1, blocks, direct_encounter),
            },
            Some(tiebreak) => group
                .iter()
                .map(|&p| self.value(tiebreak, p).map_or(0, TiebreakValue::key))
                .collect(),
        };

        let mut by_value: Vec<(u32, usize)> = values.into_iter().zip(group).collect();
        by_value.sort_by_key(|&(value, _)| std::cmp::Reverse(value));
        let mut parts: Vec<Vec<usize>> = Vec::new();
        let mut last = None;
        for (value, p) in by_value {
            match parts.last_mut() {
                Some(part) if last == Some(value) => part.push(p),
                _ => parts.push(vec![p]),
            }
            last = Some(value);
        }

        let split = parts.len() > 1;
        for part in parts {
            // C.07 6.2: when direct encounter splits a group, it is applied again
            // to any smaller group still tied.
            let next = if split && tiebreak == Some(Tiebreak::DirectEncounter) {
                level
            } else {
                level + 1
            };
            self.rank(part, next, blocks, direct_encounter);
        }
    }

    /// The value of a per-player tiebreak (all but direct encounter).
    fn value(&self, tiebreak: Tiebreak, p: usize) -> Option<TiebreakValue> {
        Some(match tiebreak {
            Tiebreak::DirectEncounter => return None,
            Tiebreak::SonnebornBerger => TiebreakValue::QuarterPoints(
                self.games[p]
                    .iter()
                    .map(|&(opponent, scored)| self.points[opponent] * scored)
                    .sum(),
            ),
            Tiebreak::Wins => TiebreakValue::Count(self.wins[p]),
            Tiebreak::GamesWon => TiebreakValue::Count(self.won[p]),
            Tiebreak::Koya => TiebreakValue::Points(Points::from_half_points(
                self.games[p]
                    .iter()
                    .filter(|&&(opponent, _)| 2 * self.points[opponent] >= self.max_points)
                    .map(|&(_, scored)| scored)
                    .sum(),
            )),
        })
    }

    /// Direct encounter among `group` in quarter-points, or `None` if not all of them
    /// have met. A pair's games count as their average (C.07 6.1.2).
    fn direct_encounter(&self, group: &[usize]) -> Option<Vec<u32>> {
        group
            .iter()
            .map(|&p| {
                group
                    .iter()
                    .filter(|&&q| q != p)
                    .map(|&q| {
                        let scores: Vec<u32> = self.games[p]
                            .iter()
                            .filter(|&&(opponent, _)| opponent == q)
                            .map(|&(_, scored)| scored)
                            .collect();
                        let count = u32::try_from(scores.len()).ok().filter(|&c| c > 0)?;
                        // Half-points × 2 = quarter-points, then the average.
                        Some(scores.iter().sum::<u32>() * 2 / count)
                    })
                    .sum::<Option<u32>>()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::settings::tests::input as settings_input;
    use crate::{
        ByePoints, Correction, Game, GameResult, PairingSystem, PlayerId, Ratings, Round, Seeding,
        SettingsInput, StartNumber, TournamentId, TournamentParts, TournamentPlayer,
        TournamentSettings, Withdrawal,
    };

    use GameResult::*;
    use Tiebreak::*;

    /// Player with start number `n` has entry ID `10 * n`.
    fn id(n: u16) -> TournamentPlayerId {
        TournamentPlayerId(i64::from(n) * 10)
    }

    /// One round: games as (white, black, result) in start numbers, and the bye.
    type RoundSpec = (Vec<(u16, u16, Option<GameResult>)>, Option<u16>);

    struct Setup {
        players: u16,
        system: PairingSystem,
        bye_points: ByePoints,
        tiebreaks: Vec<Tiebreak>,
        rounds: Vec<RoundSpec>,
        withdrawals: Vec<Withdrawal>,
        corrections: Vec<(u16, Correction)>,
        reverse_player_list: bool,
    }

    impl Default for Setup {
        fn default() -> Self {
            Setup {
                players: 4,
                system: PairingSystem::SingleRoundRobin,
                bye_points: ByePoints::Zero,
                tiebreaks: vec![DirectEncounter, SonnebornBerger, Wins, Koya],
                rounds: Vec::new(),
                withdrawals: Vec::new(),
                corrections: Vec::new(),
                reverse_player_list: false,
            }
        }
    }

    fn played(games: &[(u16, u16, GameResult)], bye: Option<u16>) -> RoundSpec {
        (
            games.iter().map(|&(w, b, r)| (w, b, Some(r))).collect(),
            bye,
        )
    }

    fn build(setup: Setup) -> Tournament {
        let settings = TournamentSettings::new(SettingsInput {
            pairing_system: setup.system,
            bye_points: setup.bye_points,
            tiebreaks: setup.tiebreaks,
            ..settings_input()
        })
        .unwrap();
        let mut players: Vec<TournamentPlayer> = (1..=setup.players)
            .map(|n| TournamentPlayer {
                id: id(n),
                player_id: PlayerId(i64::from(n)),
                surname: format!("Žaidėjas {n}"),
                first_name: "Jonas".into(),
                fide_id: None,
                ratings: Ratings::default(),
                title: None,
                club: None,
                birth_year: None,
                sex: None,
                start_number: StartNumber::new(n),
                k_factor: None,
            })
            .collect();
        if setup.reverse_player_list {
            players.reverse();
        }
        let rounds = setup
            .rounds
            .into_iter()
            .zip(1u16..)
            .map(|((games, bye), number)| {
                let games = games
                    .into_iter()
                    .map(|(w, b, result)| Game {
                        white: id(w),
                        black: id(b),
                        result,
                    })
                    .collect();
                let corrections = setup
                    .corrections
                    .iter()
                    .filter(|(r, _)| *r == number)
                    .map(|(_, c)| c.clone())
                    .collect();
                Round::from_parts(number, RoundStatus::Closed, games, bye.map(id), corrections)
            })
            .collect();
        Tournament::from_parts(TournamentParts {
            id: TournamentId(1),
            settings,
            status: TournamentStatus::Started,
            players,
            seeding: Some(Seeding::Manual),
            rounds,
            withdrawals: setup.withdrawals,
            first_color: None,
        })
        .unwrap()
    }

    /// (start number, place, place_to, half-points) for each ranked player.
    fn table(s: &Standings) -> Vec<(i64, u16, u16, u32)> {
        s.ranked
            .iter()
            .map(|r| (r.player.0 / 10, r.place, r.place_to, r.points.half_points()))
            .collect()
    }

    fn value(s: &Standings, n: u16, tiebreak: Tiebreak) -> Option<TiebreakValue> {
        s.ranked
            .iter()
            .find(|r| r.player == id(n))
            .and_then(|r| r.tiebreaks.iter().find(|t| t.tiebreak == tiebreak))
            .and_then(|t| t.value)
    }

    fn quarters(q: u32) -> Option<TiebreakValue> {
        Some(TiebreakValue::QuarterPoints(q))
    }

    /// FIDE Berger table for 3–4 players.
    fn berger_4(results: [[GameResult; 2]; 3]) -> Vec<RoundSpec> {
        const PAIRS: [[(u16, u16); 2]; 3] = [[(1, 4), (2, 3)], [(4, 3), (1, 2)], [(2, 4), (3, 1)]];
        PAIRS
            .iter()
            .zip(results)
            .map(|(pairs, results)| {
                let games: Vec<_> = pairs
                    .iter()
                    .zip(results)
                    .map(|(&(w, b), r)| (w, b, r))
                    .collect();
                played(&games, None)
            })
            .collect()
    }

    #[test]
    fn needs_a_started_tournament_and_a_closed_round() {
        let draft = Tournament::new(
            TournamentId(1),
            TournamentSettings::new(settings_input()).unwrap(),
        );
        assert_eq!(draft.standings(), Err(TournamentError::NotStarted));

        let mut t = build(Setup {
            rounds: berger_4([[WhiteWin, Draw], [Draw, Draw], [Draw, Draw]]),
            ..Default::default()
        });
        assert_eq!(t.standings_after(4), Err(TournamentError::RoundNotFound));
        t.rounds[2].status = RoundStatus::Published;
        assert_eq!(t.standings_after(3), Err(TournamentError::RoundNotClosed));
        assert_eq!(t.standings().unwrap().after_round, 2);
    }

    #[test]
    fn before_round_one_everyone_shares_first_place() {
        let t = build(Setup::default());
        let s = t.standings().unwrap();
        assert_eq!(s.after_round, 0);
        assert_eq!(
            table(&s),
            [(1, 1, 4, 0), (2, 1, 4, 0), (3, 1, 4, 0), (4, 1, 4, 0)]
        );
        assert!(s.ranked.iter().all(Standing::is_shared));
    }

    /// Three players on 2 points, equal on every tiebreak: they share 1st–3rd.
    #[test]
    fn players_tied_on_everything_share_the_place() {
        let t = build(Setup {
            rounds: berger_4([[WhiteWin, Draw], [BlackWin, Draw], [WhiteWin, Draw]]),
            ..Default::default()
        });
        let s = t.standings().unwrap();
        assert_eq!(
            table(&s),
            [(1, 1, 3, 4), (2, 1, 3, 4), (3, 1, 3, 4), (4, 4, 4, 0)]
        );
        // DE among 1, 2, 3: two draws each = 1 point.
        for n in 1..=3 {
            assert_eq!(value(&s, n, DirectEncounter), quarters(4));
        }
        // Not tied on points: no direct encounter shown.
        assert_eq!(value(&s, 4, DirectEncounter), None);
    }

    /// C.07 6.2. Four players on 2 points; DE among them: A 2, B 1½, C 1½, D 1.
    /// B and C are still tied, so DE is applied again between just them: C beat B.
    #[test]
    fn direct_encounter_is_reapplied_to_a_smaller_tied_group() {
        // FIDE Berger table for 6 players. A=1, B=2, C=3, D=4, E=5, F=6.
        let t = build(Setup {
            players: 6,
            tiebreaks: vec![DirectEncounter],
            rounds: vec![
                played(&[(1, 6, BlackWin), (2, 5, Draw), (3, 4, Draw)], None),
                played(&[(6, 4, Draw), (5, 3, Draw), (1, 2, Draw)], None),
                played(&[(2, 6, BlackWin), (3, 1, BlackWin), (4, 5, Draw)], None),
                played(&[(6, 5, Draw), (1, 4, Draw), (2, 3, BlackWin)], None),
                played(
                    &[(3, 6, BlackWin), (4, 2, BlackWin), (5, 1, WhiteWin)],
                    None,
                ),
            ],
            ..Default::default()
        });
        let s = t.standings().unwrap();
        assert_eq!(
            table(&s),
            [
                (6, 1, 1, 8),
                (5, 2, 2, 6),
                (1, 3, 3, 4),
                (3, 4, 4, 4),
                (2, 5, 5, 4),
                (4, 6, 6, 4)
            ]
        );
        // Shown: the value among all four tied players.
        assert_eq!(value(&s, 1, DirectEncounter), quarters(8));
        assert_eq!(value(&s, 2, DirectEncounter), quarters(6));
        assert_eq!(value(&s, 3, DirectEncounter), quarters(6));
        assert_eq!(value(&s, 4, DirectEncounter), quarters(4));
    }

    /// C.07 6.1.2: in double round-robin, a pair's games count as their average.
    #[test]
    fn direct_encounter_averages_a_pairs_games() {
        // Berger table for 3 players, twice with colors reversed; byes score 0.
        let t = build(Setup {
            players: 3,
            system: PairingSystem::DoubleRoundRobin,
            rounds: vec![
                played(&[(2, 3, WhiteWin)], Some(1)),
                played(&[(1, 2, WhiteWin)], Some(3)),
                played(&[(3, 1, WhiteWin)], Some(2)),
                played(&[(3, 2, WhiteWin)], Some(1)),
                played(&[(2, 1, Draw)], Some(3)),
                played(&[(1, 3, BlackWin)], Some(2)),
            ],
            ..Default::default()
        });
        let s = t.standings().unwrap();
        assert_eq!(table(&s), [(3, 1, 1, 6), (1, 2, 2, 3), (2, 3, 3, 3)]);
        // 1 beat 2 and drew: average ¾; 2 gets ¼.
        assert_eq!(value(&s, 1, DirectEncounter), quarters(3));
        assert_eq!(value(&s, 2, DirectEncounter), quarters(1));
    }

    /// When the tied players haven't all met, DE decides nothing and the next
    /// tiebreak is used.
    #[test]
    fn direct_encounter_needs_all_tied_players_to_have_met() {
        let t = build(Setup {
            tiebreaks: vec![DirectEncounter, SonnebornBerger],
            rounds: vec![played(&[(1, 4, Draw), (2, 3, Draw)], None)],
            ..Default::default()
        });
        let s = t.standings().unwrap();
        assert_eq!(
            table(&s),
            [(1, 1, 4, 1), (2, 1, 4, 1), (3, 1, 4, 1), (4, 1, 4, 1)]
        );
        assert!((1..=4).all(|n| value(&s, n, DirectEncounter).is_none()));
        // SB: ½ × ½ each.
        assert!((1..=4).all(|n| value(&s, n, SonnebornBerger) == quarters(1)));
    }

    /// Byes, a forfeit win and a 1-point bye: WIN vs WON, SB and Koya by hand.
    #[test]
    fn tiebreak_values_with_byes_and_forfeits() {
        let t = build(Setup {
            players: 3,
            bye_points: ByePoints::One,
            tiebreaks: vec![SonnebornBerger, Wins, GamesWon, Koya],
            rounds: vec![
                played(&[(2, 3, WhiteForfeitWin)], Some(1)),
                played(&[(1, 2, WhiteWin)], Some(3)),
                played(&[(3, 1, Draw)], Some(2)),
            ],
            ..Default::default()
        });
        let s = t.standings().unwrap();
        // 1: bye + win + draw = 2½; 2: forfeit win + loss + bye = 2; 3: 1½.
        assert_eq!(table(&s), [(1, 1, 1, 5), (2, 2, 2, 4), (3, 3, 3, 3)]);

        // SB: 1: 1 × 2 + ½ × 1½ = 2¾. 2: forfeit win counts as a game (C.07 15.2):
        // 1 × 1½ = 1½. 3: ½ × 2½ = 1¼. Byes add nothing.
        assert_eq!(value(&s, 1, SonnebornBerger), quarters(11));
        assert_eq!(value(&s, 2, SonnebornBerger), quarters(6));
        assert_eq!(value(&s, 3, SonnebornBerger), quarters(5));

        // WIN counts the forfeit win and the 1-point bye; WON only over-the-board wins.
        let count = |n| (value(&s, n, Wins), value(&s, n, GamesWon));
        let c = |a, b| (Some(TiebreakValue::Count(a)), Some(TiebreakValue::Count(b)));
        assert_eq!(count(1), c(2, 1));
        assert_eq!(count(2), c(2, 0));
        assert_eq!(count(3), c(1, 0));

        // Koya: max 3 points (2 games + a 1-point bye), threshold 1½: everyone qualifies.
        let koya = |n| value(&s, n, Koya);
        let p = |hp| Some(TiebreakValue::Points(Points::from_half_points(hp)));
        assert_eq!((koya(1), koya(2), koya(3)), (p(3), p(2), p(1)));
    }

    #[test]
    fn koya_counts_only_opponents_with_at_least_half_the_maximum() {
        // Max 3 points, threshold 1½: 1 (3) and 2 (1½, exactly 50%) qualify.
        let t = build(Setup {
            tiebreaks: vec![Koya],
            rounds: berger_4([[WhiteWin, WhiteWin], [Draw, WhiteWin], [Draw, BlackWin]]),
            ..Default::default()
        });
        let s = t.standings().unwrap();
        // 1: 3; 2: 1½; 4: 1; 3: ½.
        assert_eq!(
            table(&s),
            [(1, 1, 1, 6), (2, 2, 2, 3), (4, 3, 3, 2), (3, 4, 4, 1)]
        );
        let p = |hp| Some(TiebreakValue::Points(Points::from_half_points(hp)));
        assert_eq!(value(&s, 1, Koya), p(2)); // beat 2
        assert_eq!(value(&s, 2, Koya), p(0)); // lost to 1
        assert_eq!(value(&s, 4, Koya), p(1)); // drew 2, who has exactly 50%
        assert_eq!(value(&s, 3, Koya), p(0));
    }

    #[test]
    fn annulled_players_are_left_out() {
        let t = build(Setup {
            rounds: vec![
                played(&[(1, 4, BlackWin), (2, 3, Draw)], None),
                (vec![(4, 3, None), (1, 2, Some(WhiteWin))], None),
                (vec![(2, 4, None), (3, 1, Some(BlackWin))], None),
            ],
            withdrawals: vec![Withdrawal {
                player: id(4),
                treatment: WithdrawalTreatment::Annul,
                from_round: 2,
            }],
            ..Default::default()
        });
        let s = t.standings().unwrap();
        // Player 1's loss to 4 doesn't count.
        assert_eq!(table(&s), [(1, 1, 1, 4), (2, 2, 3, 1), (3, 2, 3, 1)]);
        assert_eq!(s.annulled, [id(4)]);
    }

    #[test]
    fn forfeit_withdrawn_players_stay_ranked() {
        let t = build(Setup {
            rounds: vec![
                played(&[(1, 4, BlackWin), (2, 3, Draw)], None),
                played(&[(4, 3, BlackForfeitWin), (1, 2, WhiteWin)], None),
                played(&[(2, 4, WhiteForfeitWin), (3, 1, BlackWin)], None),
            ],
            withdrawals: vec![Withdrawal {
                player: id(4),
                treatment: WithdrawalTreatment::ForfeitRemaining,
                from_round: 2,
            }],
            ..Default::default()
        });
        let s = t.standings().unwrap();
        assert!(s.annulled.is_empty());
        assert_eq!(s.ranked.len(), 4);
        // 1 beat 2 and 3, who have 1½ each (forfeit wins included): SB 3.
        assert_eq!(value(&s, 1, SonnebornBerger), quarters(12));
    }

    #[test]
    fn corrections_are_applied() {
        let t = build(Setup {
            tiebreaks: vec![],
            rounds: vec![played(&[(1, 4, WhiteWin), (2, 3, Draw)], None)],
            corrections: vec![(
                1,
                Correction {
                    board: 1,
                    previous: WhiteWin,
                    corrected: BlackWin,
                    reason: "Wrong result on the slip".into(),
                    at: "2026-12-12T10:00:00Z".parse().unwrap(),
                },
            )],
            ..Default::default()
        });
        let s = t.standings().unwrap();
        assert_eq!(
            table(&s),
            [(4, 1, 1, 2), (2, 2, 3, 1), (3, 2, 3, 1), (1, 4, 4, 0)]
        );
    }

    // ---- Crosstable ----

    /// A cell as (round, color, half-points, forfeit) for the players with start
    /// numbers `row` and `col`.
    fn cell(c: &crate::Crosstable, row: u16, col: u16) -> Vec<(u16, Color, u32, bool)> {
        let index = |n| {
            c.rows
                .iter()
                .position(|r| r.standing.player == id(n))
                .unwrap()
        };
        c.rows[index(row)].cells[index(col)]
            .iter()
            .map(|g| (g.round, g.color, g.points.half_points(), g.forfeit))
            .collect()
    }

    #[test]
    fn crosstable_follows_the_ranking_and_shows_both_sides() {
        use GameResult::*;
        let t = build(Setup {
            // 1-4 1-0, 2-3 ½-½ | 4-3 0-1, 1-2 ½-½ | 2-4 +/-, 3-1 0-1
            rounds: berger_4([
                [WhiteWin, Draw],
                [BlackWin, Draw],
                [WhiteForfeitWin, BlackWin],
            ]),
            ..Default::default()
        });
        let c = t.crosstable().unwrap();
        assert_eq!(c.after_round, 3);
        assert_eq!(c.games_per_pair, 1);
        let order: Vec<i64> = c.rows.iter().map(|r| r.standing.player.0 / 10).collect();
        assert_eq!(
            order,
            t.standings()
                .unwrap()
                .ranked
                .iter()
                .map(|s| s.player.0 / 10)
                .collect::<Vec<_>>()
        );
        assert_eq!(cell(&c, 1, 4), [(1, Color::White, 2, false)]);
        assert_eq!(cell(&c, 4, 1), [(1, Color::Black, 0, false)]);
        assert_eq!(cell(&c, 2, 4), [(3, Color::White, 2, true)]);
        assert_eq!(cell(&c, 4, 2), [(3, Color::Black, 0, true)]);
        assert_eq!(cell(&c, 1, 1), []);
        // Each row's cells add up to the player's points (no byes here).
        for row in &c.rows {
            let sum: u32 = row
                .cells
                .iter()
                .flatten()
                .map(|g| g.points.half_points())
                .sum();
            assert_eq!(sum, row.standing.points.half_points());
        }
    }

    #[test]
    fn crosstable_after_an_earlier_round_and_with_corrections() {
        use GameResult::*;
        let t = build(Setup {
            rounds: berger_4([[WhiteWin, Draw], [BlackWin, Draw], [WhiteWin, BlackWin]]),
            corrections: vec![(
                1,
                Correction {
                    board: 1,
                    previous: WhiteWin,
                    corrected: Draw,
                    reason: "Slip".into(),
                    at: "2026-12-12T10:00:00Z".parse().unwrap(),
                },
            )],
            ..Default::default()
        });
        let c = t.crosstable_after(1).unwrap();
        assert_eq!(c.after_round, 1);
        assert_eq!(cell(&c, 1, 4), [(1, Color::White, 1, false)]);
        assert_eq!(cell(&c, 1, 2), []); // played in round 2, not counted yet
        assert_eq!(
            t.crosstable_after(4).unwrap_err(),
            TournamentError::RoundNotFound
        );
    }

    #[test]
    fn crosstable_double_round_robin_byes_and_annulled_players() {
        use GameResult::*;
        // 3 players, double round-robin: Berger for 3 (4 with a dummy), then reversed.
        let first = [[(1, 4), (2, 3)], [(4, 3), (1, 2)], [(2, 4), (3, 1)]];
        let rounds: Vec<RoundSpec> = first
            .iter()
            .chain(first.iter())
            .zip(0..)
            .map(|(pairs, i)| {
                let (mut games, mut bye) = (Vec::new(), None);
                for &(w, b) in pairs {
                    let (w, b) = if i >= 3 { (b, w) } else { (w, b) };
                    if w == 4 || b == 4 {
                        bye = Some(if w == 4 { b } else { w });
                    } else {
                        games.push((w, b, Some(WhiteWin)));
                    }
                }
                (games, bye)
            })
            .collect();
        let t = build(Setup {
            players: 3,
            system: PairingSystem::DoubleRoundRobin,
            rounds,
            ..Default::default()
        });
        let c = t.crosstable().unwrap();
        assert_eq!(c.games_per_pair, 2);
        // 1 met 2 in round 2 as White (won) and in round 5 as Black (lost): White wins every game.
        assert_eq!(
            cell(&c, 1, 2),
            [(2, Color::White, 2, false), (5, Color::Black, 0, false)]
        );
        let row1 = c.rows.iter().find(|r| r.standing.player == id(1)).unwrap();
        assert_eq!(row1.byes, [1, 4]);

        let mut annulled = t.clone();
        annulled.withdrawals.push(Withdrawal {
            player: id(3),
            treatment: WithdrawalTreatment::Annul,
            from_round: 7,
        });
        let c = annulled.crosstable().unwrap();
        assert_eq!(c.rows.len(), 2);
        assert_eq!(c.rows[0].cells.len(), 2);
        assert_eq!(c.annulled, [id(3)]);
    }

    /// (round, color letter, forfeit, in a long run) for one player.
    fn colors_of(h: &crate::ColorHistory, n: u16) -> (String, u16, u16, u16, Vec<u16>) {
        let row = h.rows.iter().find(|r| r.player == id(n)).unwrap();
        let letters = row
            .cells
            .iter()
            .map(|c| match (c.color, c.forfeit) {
                (crate::RoundColor::White, false) => 'W',
                (crate::RoundColor::Black, false) => 'B',
                (crate::RoundColor::White, true) => 'w',
                (crate::RoundColor::Black, true) => 'b',
                (crate::RoundColor::Bye, _) => '+',
                (crate::RoundColor::HalfPointBye, _) => 'H',
                (crate::RoundColor::ZeroPointBye, _) => 'Z',
                (crate::RoundColor::None, _) => '.',
            })
            .collect();
        let flagged = row
            .cells
            .iter()
            .filter(|c| c.in_long_run)
            .map(|c| c.round)
            .collect();
        (letters, row.whites, row.blacks, row.longest_run, flagged)
    }

    #[test]
    fn color_history_flags_three_in_a_row() {
        use GameResult::*;
        // Player 1 has White in all three rounds.
        let t = build(Setup {
            rounds: vec![
                played(&[(1, 2, Draw), (3, 4, Draw)], None),
                played(&[(1, 3, Draw), (4, 2, Draw)], None),
                played(&[(1, 4, Draw), (2, 3, Draw)], None),
            ],
            ..Default::default()
        });
        let h = t.color_history();
        assert_eq!(h.rounds, 3);
        assert_eq!(
            h.rows.iter().map(|r| r.player).collect::<Vec<_>>(),
            [id(1), id(2), id(3), id(4)]
        );
        assert_eq!(colors_of(&h, 1), ("WWW".into(), 3, 0, 3, vec![1, 2, 3]));
        assert_eq!(colors_of(&h, 2), ("BBW".into(), 1, 2, 2, vec![]));
        assert_eq!(colors_of(&h, 3), ("WBB".into(), 1, 2, 2, vec![]));
        assert_eq!(colors_of(&h, 4), ("BWB".into(), 1, 2, 1, vec![]));
    }

    #[test]
    fn color_history_skips_forfeits_and_byes() {
        use GameResult::*;
        // Round 2's 1-3 is forfeited: player 1's games over the board are W, W.
        let t = build(Setup {
            players: 5,
            rounds: vec![
                played(&[(1, 2, Draw), (3, 4, Draw)], Some(5)),
                played(&[(1, 3, WhiteForfeitWin), (5, 2, Draw)], Some(4)),
                played(&[(1, 4, Draw), (2, 3, Draw)], Some(5)),
            ],
            ..Default::default()
        });
        let h = t.color_history();
        assert_eq!(colors_of(&h, 1), ("WwW".into(), 2, 0, 2, vec![]));
        assert_eq!(colors_of(&h, 5), ("+W+".into(), 1, 0, 1, vec![]));
        assert_eq!(colors_of(&h, 4), ("B+B".into(), 0, 2, 2, vec![]));
    }

    #[test]
    fn color_history_counts_paired_rounds_not_yet_closed() {
        let t = build(Setup {
            rounds: vec![(vec![(1, 2, None), (3, 4, None)], None)],
            ..Default::default()
        });
        let h = t.color_history();
        assert_eq!(colors_of(&h, 1), ("W".into(), 1, 0, 1, vec![]));
    }

    #[test]
    fn serializes_tiebreak_values_with_their_unit() {
        let json = serde_json::to_string(&TiebreakValue::QuarterPoints(259)).unwrap();
        assert_eq!(json, r#"{"unit":"quarterPoints","value":259}"#);
    }

    /// A round-robin schedule by the circle method (any valid schedule will do here).
    /// Each round's (white, black) pairs and the bye.
    type Schedule = Vec<(Vec<(u16, u16)>, Option<u16>)>;

    fn schedule(players: u16) -> Schedule {
        let n = players + players % 2;
        let mut ring: Vec<u16> = (1..=n).collect();
        (0..n - 1)
            .map(|_| {
                let mut games = Vec::new();
                let mut bye = None;
                for i in 0..usize::from(n / 2) {
                    let (a, b) = (ring[i], ring[usize::from(n) - 1 - i]);
                    if a > players {
                        bye = Some(b);
                    } else if b > players {
                        bye = Some(a);
                    } else {
                        games.push((a, b));
                    }
                }
                ring[1..].rotate_right(1);
                (games, bye)
            })
            .collect()
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(128))]

        #[test]
        fn standings_invariants(
            players in 2u16..=12,
            results in prop::collection::vec(0usize..6, 66),
            bye in 0usize..3,
            tiebreak_order in Just(vec![DirectEncounter, SonnebornBerger, Wins, GamesWon, Koya])
                .prop_shuffle(),
        ) {
            let bye_points = [ByePoints::Zero, ByePoints::Half, ByePoints::One][bye];
            let mut next = results.iter().cycle();
            let rounds: Vec<RoundSpec> = schedule(players)
                .into_iter()
                .map(|(games, bye)| {
                    let games = games
                        .into_iter()
                        .map(|(w, b)| (w, b, Some(GameResult::ALL[*next.next().unwrap()])))
                        .collect();
                    (games, bye)
                })
                .collect();
            let setup = |reverse| Setup {
                players,
                bye_points,
                tiebreaks: tiebreak_order.clone(),
                rounds: rounds.clone(),
                reverse_player_list: reverse,
                ..Default::default()
            };
            let s = build(setup(false)).standings().unwrap();

            // Points handed out add up.
            let expected: u32 = rounds
                .iter()
                .map(|(games, bye)| {
                    games
                        .iter()
                        .map(|&(_, _, r)| {
                            let r = r.unwrap();
                            (r.points(Color::White) + r.points(Color::Black)).half_points()
                        })
                        .sum::<u32>()
                        + bye.map_or(0, |_| bye_points.points().half_points())
                })
                .sum();
            prop_assert_eq!(s.ranked.iter().map(|r| r.points.half_points()).sum::<u32>(), expected);

            // Everyone ranked exactly once, best first, places consistent.
            let mut seen: Vec<i64> = s.ranked.iter().map(|r| r.player.0).collect();
            seen.sort_unstable();
            prop_assert_eq!(seen, (1..=players).map(|n| id(n).0).collect::<Vec<_>>());
            for (i, r) in s.ranked.iter().enumerate() {
                let position = u16::try_from(i + 1).unwrap();
                prop_assert!(r.place <= position && position <= r.place_to);
                if i > 0 {
                    prop_assert!(s.ranked[i - 1].points >= r.points);
                }
            }

            // The order players are listed in never changes the standings.
            prop_assert_eq!(&build(setup(true)).standings().unwrap(), &s);
        }
    }
}
