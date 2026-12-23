//! Club statistics (spec §8c): totals, top lists and each player's record, always
//! computed from the tournaments' results, never stored.
//!
//! - Only games played over the board in closed rounds count (with corrections
//!   applied). Forfeits are only totalled; byes and the games of a player withdrawn
//!   with their games annulled aren't counted at all.
//! - A tournament counts, for the club and for a player, once one of their games in it
//!   counts. Its year is that of its end date.
//! - Medals: places 1–3 of finished tournaments, by the first place of a shared one
//!   (3–4 is bronze for both). A chess + checkers tournament has one table for both
//!   games, so its medals count only when both games are shown.

use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap};

use serde::Serialize;

use crate::{
    Color, Date, GameKind, GameResult, Outcome, Player, PlayerId, RoundStatus, TimeControl,
    Tournament, TournamentError, TournamentId, TournamentPlayer, TournamentPlayerId,
    TournamentStatus, WithdrawalTreatment, compare_lt,
};

/// Players with fewer games aren't in the best-score list.
pub const MIN_GAMES_FOR_BEST_SCORE: u32 = 5;
/// The length of each top list.
const TOP: usize = 10;

/// What to count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StatisticsFilter {
    /// Tournaments ending this year; `None`: all.
    pub year: Option<u16>,
    /// Chess or checkers games; `None`: both.
    pub game: Option<GameKind>,
}

/// Games won, drawn and lost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct WinDrawLoss {
    pub wins: u32,
    pub draws: u32,
    pub losses: u32,
}

impl WinDrawLoss {
    fn add(&mut self, outcome: Outcome) {
        match outcome {
            Outcome::Win => self.wins += 1,
            Outcome::Draw => self.draws += 1,
            Outcome::Loss => self.losses += 1,
        }
    }

    pub fn games(self) -> u32 {
        self.wins + self.draws + self.losses
    }

    fn half_points(self) -> u32 {
        2 * self.wins + self.draws
    }

    /// Points scored as a percentage of the games, rounded; `None` without games.
    fn score_percent(self) -> Option<u32> {
        let games = self.games();
        (games > 0).then(|| (100 * self.half_points() + games) / (2 * games))
    }
}

/// One player's totals.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct PlayerTotals {
    pub player: PlayerId,
    pub surname: String,
    pub first_name: String,
    pub tournaments: u32,
    pub games: u32,
    pub total: WinDrawLoss,
    pub white: WinDrawLoss,
    pub black: WinDrawLoss,
    /// Points as a percentage of the games played.
    pub score_percent: u32,
    pub gold: u32,
    pub silver: u32,
    pub bronze: u32,
}

/// Players by some measure, best first; at most ten in each list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct TopLists {
    pub tournaments: Vec<PlayerId>,
    pub games: Vec<PlayerId>,
    /// Tournaments won (gold medals).
    pub wins: Vec<PlayerId>,
    /// Best score percentage, with at least `min_games_for_score` games.
    pub score: Vec<PlayerId>,
}

/// The club's statistics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct ClubStatistics {
    /// Years with counted games (whatever the filter's year), latest first.
    pub years: Vec<u16>,
    pub tournaments: u32,
    pub games: u32,
    pub white_wins: u32,
    pub draws: u32,
    pub black_wins: u32,
    /// Games decided by forfeit, not among `games`.
    pub forfeits: u32,
    /// Everyone with a counted game, by name.
    pub players: Vec<PlayerTotals>,
    pub top: TopLists,
    pub min_games_for_score: u32,
}

/// A player's record against one opponent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct OpponentRecord {
    pub opponent: PlayerId,
    pub surname: String,
    pub first_name: String,
    pub games: u32,
    pub record: WinDrawLoss,
}

/// A player's result in one tournament.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct PlayedTournament {
    pub tournament: TournamentId,
    pub name: String,
    pub end_date: Date,
    pub finished: bool,
    /// The place after the last closed round (`place_to` differs when it's shared).
    pub place: Option<u16>,
    pub place_to: Option<u16>,
    /// The counted games.
    pub record: WinDrawLoss,
}

/// One player's statistics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct PlayerStatistics {
    pub totals: PlayerTotals,
    /// Most games first, then by name.
    pub opponents: Vec<OpponentRecord>,
    /// Latest first.
    pub tournaments: Vec<PlayedTournament>,
}

struct CountedGame<'a> {
    white: &'a TournamentPlayer,
    black: &'a TournamentPlayer,
    result: GameResult,
}

/// A tournament's games that count, and how many were decided by forfeit.
fn counted_games(t: &Tournament, game: Option<GameKind>) -> (Vec<CountedGame<'_>>, u32) {
    let annulled = |player: TournamentPlayerId| {
        t.withdrawal_of(player)
            .is_some_and(|w| w.treatment == WithdrawalTreatment::Annul)
    };
    let mut games = Vec::new();
    let mut forfeits = 0;
    for round in t.rounds() {
        if round.status() != RoundStatus::Closed {
            continue;
        }
        for (board, g) in (1u16..).zip(round.games()) {
            if game.is_some_and(|kind| t.game_kind(g) != kind)
                || annulled(g.white)
                || annulled(g.black)
            {
                continue;
            }
            let (Some(result), Some(white), Some(black)) =
                (round.result(board), t.player(g.white), t.player(g.black))
            else {
                continue;
            };
            if result.is_played() {
                games.push(CountedGame {
                    white,
                    black,
                    result,
                });
            } else {
                forfeits += 1;
            }
        }
    }
    (games, forfeits)
}

fn year_of(t: &Tournament) -> u16 {
    t.settings().end_date().year()
}

/// Whether the tournament's final places say something about `game`.
fn medals_count(t: &Tournament, game: Option<GameKind>) -> bool {
    let only = match t.settings().time_control() {
        TimeControl::Checkers => GameKind::Checkers,
        _ => GameKind::Chess,
    };
    t.status() == TournamentStatus::Finished
        && game.is_none_or(|kind| !t.settings().mixed_games() && kind == only)
}

/// Names: as in the player list now, else as entered in the latest tournament.
fn names(tournaments: &[Tournament], players: &[Player]) -> HashMap<PlayerId, (String, String)> {
    let mut by_date: Vec<&Tournament> = tournaments.iter().collect();
    by_date.sort_by_key(|t| (t.settings().end_date(), t.id()));
    let mut names = HashMap::new();
    for entry in by_date.iter().flat_map(|t| t.players()) {
        names.insert(
            entry.player_id,
            (entry.surname.clone(), entry.first_name.clone()),
        );
    }
    for p in players {
        names.insert(
            p.id,
            (
                p.details.surname().to_owned(),
                p.details.first_name().to_owned(),
            ),
        );
    }
    names
}

fn compare_names(a: (&str, &str), b: (&str, &str)) -> std::cmp::Ordering {
    compare_lt(a.0, b.0).then_with(|| compare_lt(a.1, b.1))
}

/// The club's statistics. `players` is the player list (for the names).
pub fn club_statistics(
    tournaments: &[Tournament],
    players: &[Player],
    filter: StatisticsFilter,
) -> Result<ClubStatistics, TournamentError> {
    let names = names(tournaments, players);
    let mut years = BTreeSet::new();
    let mut totals: HashMap<PlayerId, PlayerTotals> = HashMap::new();
    let (mut count, mut white_wins, mut draws, mut black_wins, mut forfeits) = (0, 0, 0, 0, 0);

    for t in tournaments {
        let (games, forfeited) = counted_games(t, filter.game);
        if !games.is_empty() {
            years.insert(year_of(t));
        }
        if filter.year.is_some_and(|y| y != year_of(t)) {
            continue;
        }
        forfeits += forfeited;
        if games.is_empty() {
            continue;
        }
        count += 1;
        let mut present = BTreeSet::new();
        for g in &games {
            match g.result.outcome(Color::White) {
                Outcome::Win => white_wins += 1,
                Outcome::Draw => draws += 1,
                Outcome::Loss => black_wins += 1,
            }
            for (entry, color) in [(g.white, Color::White), (g.black, Color::Black)] {
                let outcome = g.result.outcome(color);
                let line = totals.entry(entry.player_id).or_insert_with(|| {
                    let (surname, first_name) =
                        names.get(&entry.player_id).cloned().unwrap_or_default();
                    PlayerTotals {
                        player: entry.player_id,
                        surname,
                        first_name,
                        tournaments: 0,
                        games: 0,
                        total: WinDrawLoss::default(),
                        white: WinDrawLoss::default(),
                        black: WinDrawLoss::default(),
                        score_percent: 0,
                        gold: 0,
                        silver: 0,
                        bronze: 0,
                    }
                });
                line.games += 1;
                line.total.add(outcome);
                match color {
                    Color::White => line.white.add(outcome),
                    Color::Black => line.black.add(outcome),
                }
                if present.insert(entry.player_id) {
                    line.tournaments += 1;
                }
            }
        }
        if medals_count(t, filter.game) {
            for s in t.standings()?.ranked {
                let Some(entry) = t.player(s.player) else {
                    continue;
                };
                if !present.contains(&entry.player_id) {
                    continue;
                }
                if let Some(line) = totals.get_mut(&entry.player_id) {
                    match s.place {
                        1 => line.gold += 1,
                        2 => line.silver += 1,
                        3 => line.bronze += 1,
                        _ => {}
                    }
                }
            }
        }
    }

    let mut players: Vec<PlayerTotals> = totals.into_values().collect();
    for p in &mut players {
        p.score_percent = p.total.score_percent().unwrap_or(0);
    }
    players.sort_by(|a, b| {
        compare_names((&a.surname, &a.first_name), (&b.surname, &b.first_name))
            .then(a.player.cmp(&b.player))
    });
    Ok(ClubStatistics {
        years: years.into_iter().rev().collect(),
        tournaments: count,
        games: white_wins + draws + black_wins,
        white_wins,
        draws,
        black_wins,
        forfeits,
        top: top_lists(&players),
        players,
        min_games_for_score: MIN_GAMES_FOR_BEST_SCORE,
    })
}

/// The top lists; `players` is by name, which orders the rest of a tie.
fn top_lists(players: &[PlayerTotals]) -> TopLists {
    fn top<K: Ord>(
        players: &[PlayerTotals],
        counts: impl Fn(&PlayerTotals) -> bool,
        key: impl Fn(&PlayerTotals) -> K,
    ) -> Vec<PlayerId> {
        let mut list: Vec<&PlayerTotals> = players.iter().filter(|p| counts(p)).collect();
        list.sort_by_key(|p| Reverse(key(p)));
        list.iter().take(TOP).map(|p| p.player).collect()
    }
    TopLists {
        tournaments: top(players, |_| true, |p| (p.tournaments, p.games)),
        games: top(players, |_| true, |p| (p.games, p.tournaments)),
        wins: top(players, |p| p.gold > 0, |p| (p.gold, p.silver, p.bronze)),
        score: top(
            players,
            |p| p.games >= MIN_GAMES_FOR_BEST_SCORE,
            |p| (p.score_percent, p.games),
        ),
    }
}

/// One player's statistics; `None` if none of their games count.
pub fn player_statistics(
    tournaments: &[Tournament],
    players: &[Player],
    player: PlayerId,
    filter: StatisticsFilter,
) -> Result<Option<PlayerStatistics>, TournamentError> {
    let club = club_statistics(tournaments, players, filter)?;
    let Some(totals) = club.players.into_iter().find(|p| p.player == player) else {
        return Ok(None);
    };
    let names = names(tournaments, players);
    let mut opponents: HashMap<PlayerId, WinDrawLoss> = HashMap::new();
    let mut played = Vec::new();
    for t in tournaments {
        if filter.year.is_some_and(|y| y != year_of(t)) {
            continue;
        }
        let mut record = WinDrawLoss::default();
        let mut entry = None;
        for g in counted_games(t, filter.game).0 {
            let (own, color, opponent) = if g.white.player_id == player {
                (g.white, Color::White, g.black)
            } else if g.black.player_id == player {
                (g.black, Color::Black, g.white)
            } else {
                continue;
            };
            let outcome = g.result.outcome(color);
            record.add(outcome);
            opponents
                .entry(opponent.player_id)
                .or_default()
                .add(outcome);
            entry = Some(own.id);
        }
        let Some(entry) = entry else { continue };
        let standing = t
            .standings()?
            .ranked
            .into_iter()
            .find(|s| s.player == entry);
        played.push(PlayedTournament {
            tournament: t.id(),
            name: t.settings().name().to_owned(),
            end_date: t.settings().end_date(),
            finished: t.status() == TournamentStatus::Finished,
            place: standing.as_ref().map(|s| s.place),
            place_to: standing.as_ref().map(|s| s.place_to),
            record,
        });
    }
    played.sort_by_key(|p| Reverse((p.end_date, p.tournament)));

    let mut opponents: Vec<OpponentRecord> = opponents
        .into_iter()
        .map(|(opponent, record)| {
            let (surname, first_name) = names.get(&opponent).cloned().unwrap_or_default();
            OpponentRecord {
                opponent,
                surname,
                first_name,
                games: record.games(),
                record,
            }
        })
        .collect();
    opponents.sort_by(|a, b| {
        b.games
            .cmp(&a.games)
            .then_with(|| compare_names((&a.surname, &a.first_name), (&b.surname, &b.first_name)))
            .then(a.opponent.cmp(&b.opponent))
    });
    Ok(Some(PlayerStatistics {
        totals,
        opponents,
        tournaments: played,
    }))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use proptest::prelude::*;

    use super::*;
    use crate::GameResult::{BlackWin, Draw, WhiteForfeitWin, WhiteWin};
    use crate::{
        BoardPairing, PairingSystem, PlayerDetails, PlayerInput, RoundPairings, SeededPlayer,
        SeedingRequest, SettingsInput, StartNumber, TournamentSettings,
    };

    const ALL: StatisticsFilter = StatisticsFilter {
        year: None,
        game: None,
    };

    fn person(id: i64) -> Player {
        Player {
            id: PlayerId(id),
            details: PlayerDetails::new(PlayerInput {
                surname: format!("Žaidėjas {id}"),
                first_name: "Ona".into(),
                ..Default::default()
            })
            .unwrap(),
        }
    }

    /// Three players' round-robin (one bye a round): 1–2, 3–1, 2–3.
    fn trio(
        id: i64,
        date: &str,
        time_control: TimeControl,
        mixed_games: bool,
        results: [GameResult; 3],
        closed: u16,
    ) -> Tournament {
        let day: Date = date.parse().unwrap();
        let settings = TournamentSettings::new(SettingsInput {
            time_control,
            mixed_games,
            pairing_system: PairingSystem::SingleRoundRobin,
            start_date: day,
            end_date: day,
            ..crate::settings::tests::input()
        })
        .unwrap();
        let mut t = Tournament::new(TournamentId(id), settings);
        let entry = |n: i64| TournamentPlayerId(id * 100 + n);
        for n in 1..=3 {
            t.add_player(entry(n), &person(n)).unwrap();
        }
        let numbers = (1u16..=3)
            .map(|n| SeededPlayer {
                id: entry(i64::from(n)),
                start_number: StartNumber::new(n).unwrap(),
            })
            .collect();
        t.assign_start_numbers(SeedingRequest::Manual { numbers })
            .unwrap();
        t.start().unwrap();
        for (number, (w, b, bye)) in (1u16..=closed).zip([(1, 2, 3), (3, 1, 2), (2, 3, 1)]) {
            t.add_round(RoundPairings {
                games: vec![BoardPairing {
                    white: entry(w),
                    black: entry(b),
                }],
                bye: Some(entry(bye)),
            })
            .unwrap();
            t.publish_round(number).unwrap();
            t.set_result(number, 1, Some(results[usize::from(number) - 1]))
                .unwrap();
            if mixed_games {
                // Set each round: a new round starts with the previous round's game.
                let kind = if number == 2 {
                    GameKind::Checkers
                } else {
                    GameKind::Chess
                };
                t.set_game_kind(number, 1, kind).unwrap();
            }
            t.close_round(number).unwrap();
        }
        t
    }

    fn chess(id: i64, date: &str, results: [GameResult; 3]) -> Tournament {
        trio(id, date, TimeControl::Standard, false, results, 3)
    }

    fn of(s: &ClubStatistics, player: i64) -> &PlayerTotals {
        s.players
            .iter()
            .find(|p| p.player == PlayerId(player))
            .unwrap()
    }

    fn wdl(wins: u32, draws: u32, losses: u32) -> WinDrawLoss {
        WinDrawLoss {
            wins,
            draws,
            losses,
        }
    }

    #[test]
    fn totals_colors_and_medals() {
        // 1 beats 2, 3–1 drawn, 2–3 won by Black: 3 and 1 have 1½, 2 has 0.
        let s = club_statistics(
            &[chess(1, "2026-01-10", [WhiteWin, Draw, BlackWin])],
            &[],
            ALL,
        )
        .unwrap();
        assert_eq!((s.tournaments, s.games, s.forfeits), (1, 3, 0));
        assert_eq!((s.white_wins, s.draws, s.black_wins), (1, 1, 1));
        let one = of(&s, 1);
        assert_eq!((one.white, one.black), (wdl(1, 0, 0), wdl(0, 1, 0)));
        assert_eq!((one.games, one.score_percent), (2, 75));
        assert_eq!(of(&s, 2).bronze, 1);
        let medals: u32 = s.players.iter().map(|p| p.gold + p.silver + p.bronze).sum();
        assert_eq!(medals, 3);
    }

    #[test]
    fn forfeits_and_byes_are_not_games_played() {
        let s = club_statistics(
            &[chess(
                1,
                "2026-01-10",
                [WhiteForfeitWin, WhiteWin, WhiteWin],
            )],
            &[],
            ALL,
        )
        .unwrap();
        assert_eq!((s.games, s.forfeits), (2, 1));
        assert_eq!(of(&s, 1).games, 1);
    }

    #[test]
    fn a_running_tournament_counts_its_closed_rounds_without_medals() {
        let running = trio(
            1,
            "2026-01-10",
            TimeControl::Standard,
            false,
            [WhiteWin, Draw, Draw],
            1,
        );
        let s = club_statistics(&[running], &[], ALL).unwrap();
        assert_eq!((s.tournaments, s.games, s.players.len()), (1, 1, 2));
        assert_eq!(of(&s, 1).gold, 0);
        assert!(s.top.wins.is_empty());
    }

    #[test]
    fn filters_by_year_and_game() {
        let all = [
            chess(1, "2025-12-30", [WhiteWin, WhiteWin, WhiteWin]),
            trio(
                2,
                "2026-02-01",
                TimeControl::Rapid,
                true,
                [WhiteWin, BlackWin, Draw],
                3,
            ),
        ];
        let with =
            |year, game| club_statistics(&all, &[], StatisticsFilter { year, game }).unwrap();
        assert_eq!(with(None, None).years, [2026, 2025]);
        let y2026 = with(Some(2026), None);
        assert_eq!((y2026.tournaments, y2026.games), (1, 3));
        assert_eq!(y2026.years, [2026, 2025]);
        // The mixed tournament: two chess games and one checkers game (round 2).
        let checkers = with(None, Some(GameKind::Checkers));
        assert_eq!((checkers.tournaments, checkers.games), (1, 1));
        assert_eq!(checkers.years, [2026]);
        assert_eq!(with(None, Some(GameKind::Chess)).games, 5);
        // Its medals count only with both games.
        assert_eq!(y2026.players.iter().map(|p| p.gold).sum::<u32>(), 1);
        assert!(checkers.players.iter().all(|p| p.gold == 0));
    }

    #[test]
    fn best_score_needs_enough_games() {
        let win = [WhiteWin, BlackWin, Draw]; // 1 wins both games
        let two: Vec<Tournament> = (1..=2).map(|i| chess(i, "2026-01-10", win)).collect();
        let s = club_statistics(&two, &[], ALL).unwrap();
        assert!(s.top.score.is_empty(), "4 games each");
        assert_eq!(s.top.wins, [PlayerId(1)]);
        let three: Vec<Tournament> = (1..=3).map(|i| chess(i, "2026-01-10", win)).collect();
        let s = club_statistics(&three, &[], ALL).unwrap();
        assert_eq!(s.top.score[0], PlayerId(1));
        assert_eq!(of(&s, 1).gold, 3);
    }

    #[test]
    fn a_players_record_against_each_opponent() {
        let all = [
            chess(1, "2026-01-10", [WhiteWin, Draw, Draw]),
            chess(2, "2026-02-10", [BlackWin, Draw, Draw]),
        ];
        // The player list's current name is used.
        let mut renamed = person(2);
        renamed.details = PlayerDetails::new(PlayerInput {
            surname: "Ąžuolas".into(),
            first_name: "Jonas".into(),
            ..Default::default()
        })
        .unwrap();
        let one = player_statistics(&all, &[renamed], PlayerId(1), ALL)
            .unwrap()
            .unwrap();
        assert_eq!(one.totals.tournaments, 2);
        let records: Vec<_> = one
            .opponents
            .iter()
            .map(|o| (o.surname.as_str(), o.games, o.record))
            .collect();
        assert_eq!(
            records,
            [
                ("Ąžuolas", 2, wdl(1, 0, 1)),
                ("Žaidėjas 3", 2, wdl(0, 2, 0))
            ]
        );
        assert_eq!(
            one.tournaments
                .iter()
                .map(|t| (t.tournament.0, t.record))
                .collect::<Vec<_>>(),
            [(2, wdl(0, 1, 1)), (1, wdl(1, 1, 0))]
        );
        assert!(
            player_statistics(&all, &[], PlayerId(9), ALL)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn annulled_games_do_not_count() {
        let mut t = trio(
            1,
            "2026-01-10",
            TimeControl::Standard,
            false,
            [WhiteWin, Draw, Draw],
            1,
        );
        t.withdraw(TournamentPlayerId(102), WithdrawalTreatment::Annul)
            .unwrap();
        let s = club_statistics(&[t], &[], ALL).unwrap();
        assert_eq!((s.tournaments, s.games), (0, 0));
        assert!(s.players.is_empty());
    }

    proptest! {
        /// Every game is one game for two players, and one side's win is the other's loss.
        #[test]
        fn games_add_up(results in prop::collection::vec(prop::array::uniform3(0usize..6), 1..5)) {
            let all: Vec<Tournament> = (1i64..)
                .zip(&results)
                .map(|(id, r)| chess(id, "2026-01-10", r.map(|i| GameResult::ALL[i])))
                .collect();
            let s = club_statistics(&all, &[], ALL).unwrap();
            prop_assert_eq!(usize::try_from(s.games + s.forfeits).unwrap(), 3 * all.len());
            prop_assert_eq!(s.players.iter().map(|p| p.games).sum::<u32>(), 2 * s.games);
            prop_assert_eq!(
                s.players.iter().map(|p| p.total.wins).sum::<u32>(),
                s.players.iter().map(|p| p.total.losses).sum::<u32>()
            );
            for p in &s.players {
                prop_assert_eq!(p.white.games() + p.black.games(), p.games);
                let detail = player_statistics(&all, &[], p.player, ALL).unwrap().unwrap();
                prop_assert_eq!(detail.opponents.iter().map(|o| o.games).sum::<u32>(), p.games);
            }
        }
    }
}
