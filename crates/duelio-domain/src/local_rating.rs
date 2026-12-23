//! The club's local ratings (spec §8a): one per time control, checkers and Chess960
//! their own, always recalculated
//! from the finished tournaments marked "rated locally", in order of their end date.
//!
//! - FIDE Elo: change = K × (score − expected), expected from the FIDE table with the
//!   400-point rule ([`expected_score`]). Each tournament is one rating period: its
//!   games use the ratings from before it, and the change applies once it's over.
//! - K (FIDE B.02 8.3.3, on local games): 40 for the first 30 local games, and for
//!   juniors (to the end of the year they turn 18) rated under 2300; 10 once the local
//!   rating has reached 2400; otherwise 20. Then the 700 cap ([`KFactor::capped`]).
//! - A player's starting rating is their FIDE rating for the time control (rapid and
//!   blitz fall back to standard) as entered in their first locally rated tournament,
//!   else the club's default.
//! - Only games played over the board count; forfeits, byes and games of a player
//!   withdrawn with their games annulled don't.
//! - Performance: as for FIDE ([`Tournament::rating_reports`]), against the
//!   opponents' local ratings.

use std::collections::HashMap;

use serde::Serialize;

use crate::rating::{calculation_rating, dp, round_hundredths};
use crate::{
    Color, Date, KFactor, Player, PlayerId, Points, RatedGame, Rating, Ratings, RoundStatus,
    TimeControl, Tournament, TournamentError, TournamentId, TournamentPlayer, TournamentPlayerId,
    TournamentStatus, expected_score,
};

/// Local games after which K drops from 40.
const NEW_PLAYER_GAMES: u32 = 30;

/// Which local rating a game counts for: chess has one per time control; checkers
/// and Chess960 have one each, whatever the time control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum RatingPool {
    Standard,
    Rapid,
    Blitz,
    Checkers,
    Chess960,
}

impl From<TimeControl> for RatingPool {
    fn from(time_control: TimeControl) -> Self {
        match time_control {
            TimeControl::Standard => RatingPool::Standard,
            TimeControl::Rapid => RatingPool::Rapid,
            TimeControl::Blitz => RatingPool::Blitz,
            TimeControl::Checkers => RatingPool::Checkers,
        }
    }
}

/// The time control whose FIDE rating and rules `pool` uses in `t`: Chess960 uses
/// the tournament's.
fn rules_of(pool: RatingPool, t: &Tournament) -> TimeControl {
    match pool {
        RatingPool::Standard => TimeControl::Standard,
        RatingPool::Rapid => TimeControl::Rapid,
        RatingPool::Blitz => TimeControl::Blitz,
        RatingPool::Checkers => TimeControl::Checkers,
        RatingPool::Chess960 => t.settings().time_control(),
    }
}

impl Tournament {
    /// The local rating the tournament counts for (chess + checkers: its chess one).
    pub fn own_rating_pool(&self) -> RatingPool {
        if self.settings().chess960().is_some() {
            RatingPool::Chess960
        } else {
            self.settings().time_control().into()
        }
    }
}

/// One player's local rating state in one time control.
#[derive(Debug, Clone, Copy)]
struct State {
    rating: Rating,
    games: u32,
    /// Has the rating ever reached 2400 (K 10 from then on).
    reached_2400: bool,
    start: Rating,
    start_from_fide: bool,
}

impl State {
    fn k_factor(&self, birth_year: Option<u16>, year: u16) -> KFactor {
        let junior = birth_year.is_some_and(|born| year <= born.saturating_add(18));
        if self.games < NEW_PLAYER_GAMES || (junior && self.rating.get() < 2300) {
            KFactor::K40
        } else if self.reached_2400 {
            KFactor::K10
        } else {
            KFactor::K20
        }
    }
}

/// A player's local rating calculation for one tournament.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct LocalRatingReport {
    pub player: TournamentPlayerId,
    /// The rating this report is for: the tournament's time control, or in a chess
    /// + checkers tournament its chess time control or checkers, or Chess960.
    pub time_control: RatingPool,
    pub player_id: PlayerId,
    /// The local rating before this tournament.
    pub before: Rating,
    /// This is the player's first locally rated tournament in its time control.
    pub first: bool,
    /// The starting rating came from the FIDE rating (else the club default).
    pub start_from_fide: bool,
    /// Local games played before this tournament.
    pub games_before: u32,
    /// K after the 700 cap, and before it.
    pub k_factor: KFactor,
    pub k_factor_before_cap: KFactor,
    /// Games played over the board, in round order, against opponents' local ratings.
    pub games: Vec<RatedGame>,
    pub score: Points,
    /// Sum of expected scores, in hundredths of a point.
    pub expected: u32,
    /// The rating change, rounded.
    pub change: i32,
    pub after: Rating,
    /// Ra + dp against local ratings. `None` without games.
    pub performance: Option<i32>,
}

/// One tournament in a player's local rating history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct LocalRatingEvent {
    pub tournament: TournamentId,
    pub name: String,
    pub end_date: Date,
    pub report: LocalRatingReport,
}

/// A player's local rating in one time control, with its history (oldest first).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct LocalRating {
    pub player: PlayerId,
    /// The name as entered in the player's latest tournament.
    pub surname: String,
    pub first_name: String,
    pub time_control: RatingPool,
    pub rating: Rating,
    pub start: Rating,
    pub start_from_fide: bool,
    pub games: u32,
    pub history: Vec<LocalRatingEvent>,
}

/// Every player's local ratings, per time control (players with no locally rated
/// tournament in it aren't listed), highest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct LocalRatings {
    pub standard: Vec<LocalRating>,
    pub rapid: Vec<LocalRating>,
    pub blitz: Vec<LocalRating>,
    pub checkers: Vec<LocalRating>,
    pub chess960: Vec<LocalRating>,
}

/// Counted tournaments in rating order: finished, rated locally, by end date then ID.
fn rating_order(tournaments: &[Tournament]) -> Vec<&Tournament> {
    let mut counted: Vec<&Tournament> = tournaments
        .iter()
        .filter(|t| t.status() == TournamentStatus::Finished && t.settings().rated_locally())
        .collect();
    counted.sort_by_key(|t| (t.settings().end_date(), t.id()));
    counted
}

/// Where a player's first local rating comes from: their FIDE rating for the time
/// control (the tournament's copy, else the player list's), else `default`.
#[derive(Debug, Clone)]
pub struct LocalStart {
    pub default: Rating,
    /// The player list's current FIDE ratings.
    pub current: HashMap<PlayerId, Ratings>,
}

impl LocalStart {
    pub fn new(default: Rating, players: &[Player]) -> Self {
        LocalStart {
            default,
            current: players
                .iter()
                .map(|p| (p.id, p.details.ratings()))
                .collect(),
        }
    }
}

type States = HashMap<(PlayerId, RatingPool), State>;

/// The ratings a tournament's games count for: its time control, for chess +
/// checkers its chess time control and checkers, or Chess960.
fn rated_pools(t: &Tournament) -> Vec<RatingPool> {
    let own = t.own_rating_pool();
    if t.settings().mixed_games() {
        vec![own, RatingPool::Checkers]
    } else {
        vec![own]
    }
}

/// Rates `t` in every time control its games count for (see [`rate`]).
fn rate_all(
    t: &Tournament,
    states: &States,
    start: &LocalStart,
) -> Result<Vec<LocalRatingReport>, TournamentError> {
    let mut reports = Vec::new();
    for time_control in rated_pools(t) {
        reports.extend(rate(t, states, start, time_control)?);
    }
    Ok(reports)
}

/// Rates the games of `t` played in `time_control` (a chess + checkers tournament
/// rates its chess and its checkers games apart), counting its closed rounds, from
/// the ratings in `states` (unchanged).
fn rate(
    t: &Tournament,
    states: &States,
    start: &LocalStart,
    time_control: RatingPool,
) -> Result<Vec<LocalRatingReport>, TournamentError> {
    let year = t.settings().end_date().year();
    let annulled = t.standings()?.annulled;
    let rules = rules_of(time_control, t);
    let state_of = |player: TournamentPlayerId| -> Option<(PlayerId, State, bool)> {
        let entry = t.player(player)?;
        Some(match states.get(&(entry.player_id, time_control)) {
            Some(state) => (entry.player_id, *state, false),
            None => (entry.player_id, starting_state(entry, start, rules), true),
        })
    };

    let mut reports = Vec::with_capacity(t.players().len());
    for entry in t.players() {
        if annulled.contains(&entry.id) {
            continue;
        }
        let Some((player_id, state, first)) = state_of(entry.id) else {
            continue;
        };
        let mut games = Vec::new();
        for round in t
            .rounds()
            .iter()
            .filter(|r| r.status == RoundStatus::Closed)
        {
            let Some(board) = round.board_of(entry.id) else {
                continue;
            };
            let (Some(game), Some(result)) = (round.game(board), round.result(board)) else {
                continue;
            };
            if !result.is_played() || t.rating_pool(game) != time_control {
                continue;
            }
            let (color, opponent) = if game.white == entry.id {
                (Color::White, game.black)
            } else {
                (Color::Black, game.white)
            };
            if annulled.contains(&opponent) {
                continue;
            }
            let Some((_, opponent_state, _)) = state_of(opponent) else {
                continue;
            };
            games.push(RatedGame {
                round: round.number,
                opponent,
                opponent_rating: opponent_state.rating,
                score: result.points(color),
                expected: expected_score(state.rating, opponent_state.rating, rules),
                change: None,
            });
        }
        // A player with no games over the board isn't rated in this tournament.
        if games.is_empty() {
            continue;
        }

        let count = u16::try_from(games.len()).unwrap_or(u16::MAX);
        let before_cap = state.k_factor(entry.birth_year, year);
        let k = before_cap.capped(count);
        for g in &mut games {
            let delta =
                i32::try_from(g.score.half_points() * 50).unwrap_or(0) - i32::from(g.expected);
            g.change = Some(delta * i32::from(k.get()));
        }
        let score: Points = games.iter().map(|g| g.score).sum();
        let expected = games.iter().map(|g| u32::from(g.expected)).sum();
        let change = round_hundredths(games.iter().filter_map(|g| g.change).sum());
        let n = u32::from(count);
        let total: u32 = games
            .iter()
            .map(|g| u32::from(g.opponent_rating.get()))
            .sum();
        let average = (2 * total + n) / (2 * n);
        let p = (score.half_points() * 100 + n) / (2 * n);
        reports.push(LocalRatingReport {
            player: entry.id,
            time_control,
            player_id,
            before: state.rating,
            first,
            start_from_fide: state.start_from_fide,
            games_before: state.games,
            k_factor: k,
            k_factor_before_cap: before_cap,
            score,
            expected,
            change,
            after: Rating::clamped(i32::from(state.rating.get()) + change),
            performance: Some(i32::try_from(average).unwrap_or(0) + dp(p)),
            games,
        });
    }
    Ok(reports)
}

/// A player's state before their first locally rated tournament: from the FIDE
/// rating (the tournament's copy, else the player list's current one, since the
/// player may have been linked to FIDE after joining), else the club default.
fn starting_state(
    entry: &TournamentPlayer,
    start: &LocalStart,
    time_control: TimeControl,
) -> State {
    let fide = calculation_rating(entry.ratings, time_control).or_else(|| {
        start
            .current
            .get(&entry.player_id)
            .and_then(|r| calculation_rating(*r, time_control))
    });
    let rating = fide.unwrap_or(start.default);
    State {
        rating,
        games: 0,
        reached_2400: rating.get() >= 2400,
        start: rating,
        start_from_fide: fide.is_some(),
    }
}

/// Each player's local rating in `time_control` going into `target` (in any status,
/// a draft too): after every counted tournament rated before it, else their starting
/// rating.
pub fn local_ratings_before(
    tournaments: &[Tournament],
    target: &Tournament,
    start: &LocalStart,
    time_control: RatingPool,
) -> Result<HashMap<TournamentPlayerId, Rating>, TournamentError> {
    let key = (target.settings().end_date(), target.id());
    let mut states = States::new();
    for t in rating_order(tournaments) {
        if (t.settings().end_date(), t.id()) >= key {
            break;
        }
        let reports = rate_all(t, &states, start)?;
        apply(&mut states, &reports);
    }
    Ok(target
        .players()
        .iter()
        .map(|entry| {
            let rating = states.get(&(entry.player_id, time_control)).map_or_else(
                || starting_state(entry, start, rules_of(time_control, target)).rating,
                |s| s.rating,
            );
            (entry.id, rating)
        })
        .collect())
}

/// Applies a tournament's reports to the states.
fn apply(states: &mut States, reports: &[LocalRatingReport]) {
    for r in reports {
        let state = states
            .entry((r.player_id, r.time_control))
            .or_insert(State {
                rating: r.before,
                games: 0,
                reached_2400: r.before.get() >= 2400,
                start: r.before,
                start_from_fide: r.start_from_fide,
            });
        state.rating = r.after;
        state.games += u32::try_from(r.games.len()).unwrap_or(u32::MAX);
        state.reached_2400 |= r.after.get() >= 2400;
    }
}

/// Every player's local ratings from `tournaments` (any order, any status: only
/// finished ones marked "rated locally" count).
pub fn local_ratings(
    tournaments: &[Tournament],
    start: &LocalStart,
) -> Result<LocalRatings, TournamentError> {
    let mut states = States::new();
    let mut ratings: HashMap<(PlayerId, RatingPool), LocalRating> = HashMap::new();
    for t in rating_order(tournaments) {
        let reports = rate_all(t, &states, start)?;
        apply(&mut states, &reports);
        for report in reports {
            let time_control = report.time_control;
            let Some(entry) = t.player(report.player) else {
                continue;
            };
            let state = states
                .get(&(report.player_id, time_control))
                .copied()
                .ok_or(TournamentError::PlayerNotInTournament)?;
            let line = ratings
                .entry((report.player_id, time_control))
                .or_insert_with(|| LocalRating {
                    player: report.player_id,
                    surname: String::new(),
                    first_name: String::new(),
                    time_control,
                    rating: state.rating,
                    start: state.start,
                    start_from_fide: state.start_from_fide,
                    games: 0,
                    history: Vec::new(),
                });
            line.surname.clone_from(&entry.surname);
            line.first_name.clone_from(&entry.first_name);
            line.rating = state.rating;
            line.games = state.games;
            line.history.push(LocalRatingEvent {
                tournament: t.id(),
                name: t.settings().name().to_owned(),
                end_date: t.settings().end_date(),
                report,
            });
        }
    }

    let mut out = LocalRatings {
        standard: Vec::new(),
        rapid: Vec::new(),
        blitz: Vec::new(),
        checkers: Vec::new(),
        chess960: Vec::new(),
    };
    for line in ratings.into_values() {
        match line.time_control {
            RatingPool::Standard => out.standard.push(line),
            RatingPool::Rapid => out.rapid.push(line),
            RatingPool::Blitz => out.blitz.push(line),
            RatingPool::Checkers => out.checkers.push(line),
            RatingPool::Chess960 => out.chess960.push(line),
        }
    }
    for list in [
        &mut out.standard,
        &mut out.rapid,
        &mut out.blitz,
        &mut out.checkers,
        &mut out.chess960,
    ] {
        list.sort_by(|a, b| {
            b.rating
                .cmp(&a.rating)
                .then_with(|| crate::compare_lt(&a.surname, &b.surname))
                .then_with(|| crate::compare_lt(&a.first_name, &b.first_name))
        });
    }
    Ok(out)
}

/// The local rating calculation for one tournament (also a running one, counting
/// its closed rounds), from the ratings after every counted tournament rated before
/// it. A finished, counted tournament gives the same figures as in the history.
pub fn local_rating_reports(
    tournaments: &[Tournament],
    target: &Tournament,
    start: &LocalStart,
) -> Result<Vec<LocalRatingReport>, TournamentError> {
    if target.status() == TournamentStatus::Draft {
        return Err(TournamentError::NotStarted);
    }
    let key = (target.settings().end_date(), target.id());
    let mut states = States::new();
    for t in rating_order(tournaments) {
        if (t.settings().end_date(), t.id()) >= key {
            break;
        }
        let reports = rate_all(t, &states, start)?;
        apply(&mut states, &reports);
    }
    rate_all(target, &states, start)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GameResult::{self, BlackWin, Draw, WhiteWin};
    use crate::{
        BoardPairing, PairingSystem, Player, PlayerDetails, PlayerInput, RoundPairings,
        SeededPlayer, SeedingRequest, SettingsInput, StartNumber, TournamentSettings,
    };

    fn r(rating: u16) -> Rating {
        Rating::new(rating).unwrap()
    }

    /// A finished round-robin tournament `id` ending on `date`, in `time_control`.
    /// `players`: (shared player ID, standard FIDE rating, birth year). `rounds`: per
    /// round, the games (white, black, result) by position in `players` (1-based).
    fn tournament(
        id: i64,
        date: &str,
        time_control: TimeControl,
        players: &[(i64, Option<u16>, Option<u16>)],
        rounds: &[&[(u16, u16, GameResult)]],
    ) -> Tournament {
        let settings = TournamentSettings::new(SettingsInput {
            name: format!("Turnyras {id}"),
            start_date: date.parse().unwrap(),
            end_date: date.parse().unwrap(),
            time_control,
            pairing_system: if players.len() <= 2 {
                PairingSystem::DoubleRoundRobin
            } else {
                PairingSystem::SingleRoundRobin
            },
            ..crate::settings::tests::input()
        })
        .unwrap();
        let mut t = Tournament::new(TournamentId(id), settings);
        let entry = |n: u16| TournamentPlayerId(id * 100 + i64::from(n));
        for (n, &(player, rating, born)) in (1u16..).zip(players) {
            let player = Player {
                id: PlayerId(player),
                details: PlayerDetails::new(PlayerInput {
                    surname: format!("Žaidėjas {player}"),
                    first_name: "Ona".into(),
                    standard_rating: rating,
                    birth_year: born,
                    ..Default::default()
                })
                .unwrap(),
            };
            t.add_player(entry(n), &player).unwrap();
        }
        let numbers = (1..=u16::try_from(players.len()).unwrap())
            .map(|n| SeededPlayer {
                id: entry(n),
                start_number: StartNumber::new(n).unwrap(),
            })
            .collect();
        t.assign_start_numbers(SeedingRequest::Manual { numbers })
            .unwrap();
        t.start().unwrap();
        for (number, games) in (1u16..).zip(rounds) {
            let paired: Vec<u16> = games.iter().flat_map(|&(w, b, _)| [w, b]).collect();
            let bye = (1..=u16::try_from(players.len()).unwrap()).find(|n| !paired.contains(n));
            t.add_round(RoundPairings {
                games: games
                    .iter()
                    .map(|&(w, b, _)| BoardPairing {
                        white: entry(w),
                        black: entry(b),
                    })
                    .collect(),
                bye: bye.map(entry),
            })
            .unwrap();
            t.publish_round(number).unwrap();
            for (board, &(_, _, result)) in (1u16..).zip(*games) {
                t.set_result(number, board, Some(result)).unwrap();
            }
            t.close_round(number).unwrap();
        }
        assert_eq!(t.status(), TournamentStatus::Finished);
        t
    }

    fn start() -> LocalStart {
        LocalStart::new(r(1200), &[])
    }

    fn line(list: &[LocalRating], player: i64) -> &LocalRating {
        list.iter().find(|l| l.player == PlayerId(player)).unwrap()
    }

    /// Two players, two games (double round-robin).
    fn duel(
        id: i64,
        date: &str,
        a: (i64, Option<u16>),
        b: (i64, Option<u16>),
        results: [GameResult; 2],
    ) -> Tournament {
        tournament(
            id,
            date,
            TimeControl::Standard,
            &[(a.0, a.1, None), (b.0, b.1, None)],
            &[&[(1, 2, results[0])], &[(2, 1, results[1])]],
        )
    }

    #[test]
    fn starts_from_fide_or_the_default_and_applies_elo() {
        // 1 (FIDE 1800) against 2 (no FIDE: 1200): 600 apart counts as 400 → expected
        // .92 and .08. 1 scores 1½ of 2: (1.5 − 1.84) × 40 = −13.6 → −14.
        // 2: (0.5 − 0.16) × 40 = +13.6 → +14.
        let t = duel(
            1,
            "2026-01-10",
            (1, Some(1800)),
            (2, None),
            [WhiteWin, Draw],
        );
        let ratings = local_ratings(&[t], &start()).unwrap();
        let one = line(&ratings.standard, 1);
        assert_eq!(
            (one.start, one.start_from_fide, one.rating, one.games),
            (r(1800), true, r(1786), 2)
        );
        let two = line(&ratings.standard, 2);
        assert_eq!(
            (two.start, two.start_from_fide, two.rating, two.games),
            (r(1200), false, r(1214), 2)
        );
        let report = &one.history[0].report;
        assert_eq!(report.expected, 184);
        assert_eq!(report.k_factor.get(), 40);
        assert_eq!(report.performance, Some(1200 + 193)); // 75 % → dp 193
        assert!(ratings.rapid.is_empty() && ratings.blitz.is_empty());
    }

    #[test]
    fn later_tournaments_use_the_new_ratings_in_date_order() {
        // Given out of order: the January duel is rated first.
        let feb = duel(
            2,
            "2026-02-10",
            (1, Some(1800)),
            (2, None),
            [WhiteWin, WhiteWin],
        );
        let jan = duel(
            1,
            "2026-01-10",
            (1, Some(1800)),
            (2, None),
            [WhiteWin, Draw],
        );
        let ratings = local_ratings(&[feb, jan], &start()).unwrap();
        let one = line(&ratings.standard, 1);
        assert_eq!(
            one.history
                .iter()
                .map(|e| e.tournament.0)
                .collect::<Vec<_>>(),
            [1, 2]
        );
        // February: 1786 v 1214 (572 → 400): expected .92 each game; 1 point and 0.
        // White wins both: 1 scores 1 of 2 → (1 − 1.84) × 40 = −33.6 → −34.
        let feb = &one.history[1].report;
        assert_eq!(
            (feb.before, feb.games_before, feb.change, feb.after),
            (r(1786), 2, -34, r(1752))
        );
        assert!(!feb.first);
        assert_eq!(line(&ratings.standard, 2).rating, r(1214 + 34));
    }

    #[test]
    fn k_drops_after_thirty_games_and_juniors_keep_forty() {
        // 16 players: 15 games each in a round-robin — two events make 30.
        let players: Vec<(i64, Option<u16>, Option<u16>)> = (1..=16)
            .map(|p| (p, Some(2000), if p == 1 { Some(2010) } else { None }))
            .collect();
        let rounds: Vec<Vec<(u16, u16, GameResult)>> = (0..15)
            .map(|round| {
                // Circle method: player 16 fixed, the rest rotate.
                (0..8)
                    .map(|i| {
                        let a = if i == 0 { 16 } else { ((round + i) % 15) + 1 };
                        let b = ((round + 15 - i) % 15) + 1;
                        (u16::try_from(a).unwrap(), u16::try_from(b).unwrap(), Draw)
                    })
                    .collect()
            })
            .collect();
        let refs: Vec<&[(u16, u16, GameResult)]> = rounds.iter().map(Vec::as_slice).collect();
        let events: Vec<Tournament> = ["2026-01-10", "2026-02-10", "2026-03-10"]
            .iter()
            .zip(1..)
            .map(|(date, id)| tournament(id, date, TimeControl::Standard, &players, &refs))
            .collect();
        let ratings = local_ratings(&events, &start()).unwrap();
        let adult = line(&ratings.standard, 2);
        let ks: Vec<(u32, u8, u8)> = adult
            .history
            .iter()
            .map(|e| {
                (
                    e.report.games_before,
                    e.report.k_factor_before_cap.get(),
                    e.report.k_factor.get(),
                )
            })
            .collect();
        // 40 for the first 30 games (700 / 15 = 46 doesn't cap it), then 20.
        assert_eq!(ks, [(0, 40, 40), (15, 40, 40), (30, 20, 20)]);
        // Born 2010: a junior in 2026 (18 in 2028) under 2300 keeps 40.
        let junior = line(&ratings.standard, 1);
        assert_eq!(junior.history[2].report.k_factor.get(), 40);
        // All draws between equals: nothing changes.
        assert_eq!(adult.rating, r(2000));
    }

    #[test]
    fn the_seven_hundred_cap_and_twenty_four_hundred() {
        // A 2450 player without 30 local games still gets 40 (the new-player rule
        // comes first), but 19 games make 40 × 19 = 760 > 700 → K 36.
        let mut players = vec![(1, Some(2450), None)];
        players.extend((2..=21).map(|p| (p, Some(2450), None)));
        let rounds: Vec<Vec<(u16, u16, GameResult)>> = (0..19)
            .map(|round| {
                (0..10)
                    .map(|i| {
                        let a = if i == 0 { 20 } else { ((round + i) % 19) + 1 };
                        let b = ((round + 19 - i) % 19) + 1;
                        (u16::try_from(a).unwrap(), u16::try_from(b).unwrap(), Draw)
                    })
                    .collect()
            })
            .collect();
        let refs: Vec<&[(u16, u16, GameResult)]> = rounds.iter().map(Vec::as_slice).collect();
        let t = tournament(
            1,
            "2026-01-10",
            TimeControl::Standard,
            &players[..20],
            &refs,
        );
        let ratings = local_ratings(&[t], &start()).unwrap();
        let report = &line(&ratings.standard, 1).history[0].report;
        assert_eq!(report.games.len(), 19);
        assert_eq!(
            (report.k_factor_before_cap.get(), report.k_factor.get()),
            (40, 36)
        );
    }

    #[test]
    fn chess960_has_its_own_rating_from_the_fide_one() {
        let players = [(1, Some(1800)), (2, Some(1700))];
        let game = |id, date| duel(id, date, players[0], players[1], [WhiteWin, Draw]);
        let mut second = game(2, "2026-02-10");
        second.settings = TournamentSettings::new(SettingsInput {
            time_control: TimeControl::Blitz,
            chess960: Some(crate::Chess960Settings::default()),
            ..second.settings.input()
        })
        .unwrap();
        let chess = game(1, "2026-01-10");
        let ratings = local_ratings(&[chess.clone(), second.clone()], &start()).unwrap();
        let chess_only = local_ratings(std::slice::from_ref(&chess), &start()).unwrap();
        // The chess rating is untouched; Chess960 starts from FIDE again (blitz
        // falls back to standard), not from the local chess rating.
        assert_eq!(ratings.standard, chess_only.standard);
        assert!(ratings.blitz.is_empty());
        let own = line(&ratings.chess960, 1);
        assert_eq!(
            (own.start, own.start_from_fide, own.games),
            (r(1800), true, 2)
        );
        assert_eq!(own.time_control, RatingPool::Chess960);
        assert_eq!(second.own_rating_pool(), RatingPool::Chess960);
    }

    #[test]
    fn forfeits_and_unfinished_or_unrated_events_dont_count() {
        let t = duel(
            1,
            "2026-01-10",
            (1, Some(1800)),
            (2, Some(1700)),
            [GameResult::WhiteForfeitWin, Draw],
        );
        let ratings = local_ratings(&[t], &start()).unwrap();
        // Only the draw counts.
        assert_eq!(line(&ratings.standard, 1).games, 1);

        let mut off = duel(
            2,
            "2026-02-10",
            (1, Some(1800)),
            (2, Some(1700)),
            [WhiteWin, WhiteWin],
        );
        // Switched off after it finished: allowed, and it no longer counts.
        let settings = off.settings().clone().with_rated_locally(false);
        off.update_settings(settings).unwrap();
        let ratings = local_ratings(&[off], &start()).unwrap();
        assert!(ratings.standard.is_empty());
    }

    #[test]
    fn checkers_has_its_own_rating_starting_from_the_chess_standard_rating() {
        let checkers = tournament(
            1,
            "2026-12-19",
            TimeControl::Checkers,
            &[(1, Some(1800), None), (2, None, None)],
            &[&[(1, 2, WhiteWin)], &[(2, 1, Draw)]],
        );
        let standard = duel(2, "2026-12-20", (1, Some(1800)), (2, None), [Draw, Draw]);
        let ratings = local_ratings(&[checkers, standard], &start()).unwrap();
        let one = line(&ratings.checkers, 1);
        assert_eq!((one.start, one.start_from_fide), (r(1800), true));
        assert_eq!(one.games, 2);
        assert_eq!(one.history.len(), 1);
        // The standard list counts only the standard tournament.
        assert_eq!(line(&ratings.standard, 1).games, 2);
        assert_eq!(
            line(&ratings.standard, 1).history[0].tournament,
            TournamentId(2)
        );
        assert!(ratings.rapid.is_empty() && ratings.blitz.is_empty());
    }

    #[test]
    fn checkers_tournaments_rate_and_seed_players_by_their_local_rating_before_them() {
        // Player 1 (chess 1800) loses both games to player 2 (no chess rating).
        let first = tournament(
            1,
            "2026-12-19",
            TimeControl::Checkers,
            &[(1, Some(1800), None), (2, None, None)],
            &[&[(1, 2, BlackWin)], &[(2, 1, WhiteWin)]],
        );
        let after = local_ratings(std::slice::from_ref(&first), &start()).unwrap();
        let (one, two) = (
            line(&after.checkers, 1).rating,
            line(&after.checkers, 2).rating,
        );

        // A later checkers draft with both (player 2 now has a chess rating of 2200,
        // above player 1's) and a newcomer (player 3, no rating).
        let settings = TournamentSettings::new(SettingsInput {
            start_date: "2026-12-27".parse().unwrap(),
            end_date: "2026-12-27".parse().unwrap(),
            time_control: TimeControl::Checkers,
            ..crate::settings::tests::input()
        })
        .unwrap();
        let mut draft = Tournament::new(TournamentId(9), settings);
        for (n, rating) in [(1, Some(1800)), (2, Some(2200)), (3, None)] {
            let player = Player {
                id: PlayerId(n),
                details: PlayerDetails::new(PlayerInput {
                    surname: format!("Žaidėjas {n}"),
                    first_name: "Ona".into(),
                    standard_rating: rating,
                    ..Default::default()
                })
                .unwrap(),
            };
            draft
                .add_player(TournamentPlayerId(900 + n), &player)
                .unwrap();
        }
        let before = local_ratings_before(
            &[first.clone(), draft.clone()],
            &draft,
            &start(),
            RatingPool::Checkers,
        )
        .unwrap();
        assert_eq!(before[&TournamentPlayerId(901)], one);
        assert_eq!(before[&TournamentPlayerId(902)], two);
        assert_eq!(before[&TournamentPlayerId(903)], r(1200));
        // Its own tournament doesn't count: the first one's ratings before it are the starts.
        let own = local_ratings_before(
            std::slice::from_ref(&first),
            &first,
            &start(),
            RatingPool::Checkers,
        )
        .unwrap();
        assert_eq!(own[&TournamentPlayerId(101)], r(1800));

        // Rated and seeded by the local rating, never the chess one.
        let entry = |t: &Tournament, id| t.player(TournamentPlayerId(id)).unwrap().clone();
        assert_eq!(draft.rating_of(&entry(&draft, 901)), None);
        draft.set_local_ratings(before);
        assert_eq!(draft.rating_of(&entry(&draft, 901)), Some(one));
        draft
            .assign_start_numbers(SeedingRequest::ByRating)
            .unwrap();
        let mut order: Vec<_> = draft.players().iter().collect();
        order.sort_by_key(|p| p.start_number);
        // By chess it would be 2, 1, 3; by local rating it's 1, 2, 3.
        assert!(one > two && two > r(1200));
        assert_eq!(
            order.iter().map(|p| p.id.0).collect::<Vec<_>>(),
            vec![901, 902, 903]
        );
        // The app shows the local rating where chess shows the standard one.
        let shown = draft.details();
        let p1 = shown
            .tournament
            .players()
            .iter()
            .find(|p| p.id.0 == 901)
            .unwrap();
        assert_eq!(p1.ratings.standard, Some(one));
    }

    #[test]
    fn chess_and_checkers_games_count_for_their_own_ratings() {
        // Two players, rapid chess + checkers: round 1 chess, round 2 checkers.
        let settings = TournamentSettings::new(SettingsInput {
            start_date: "2026-12-19".parse().unwrap(),
            end_date: "2026-12-19".parse().unwrap(),
            time_control: TimeControl::Rapid,
            pairing_system: PairingSystem::DoubleRoundRobin,
            mixed_games: true,
            ..crate::settings::tests::input()
        })
        .unwrap();
        let mut t = Tournament::new(TournamentId(1), settings);
        for (n, rapid) in [(1, Some(1700)), (2, Some(1500))] {
            let player = Player {
                id: PlayerId(n),
                details: PlayerDetails::new(PlayerInput {
                    surname: format!("Žaidėjas {n}"),
                    first_name: "Ona".into(),
                    rapid_rating: rapid,
                    standard_rating: Some(2000),
                    ..Default::default()
                })
                .unwrap(),
            };
            t.add_player(TournamentPlayerId(n), &player).unwrap();
        }
        let numbers = (1..=2)
            .map(|n| SeededPlayer {
                id: TournamentPlayerId(i64::from(n)),
                start_number: StartNumber::new(n).unwrap(),
            })
            .collect();
        t.assign_start_numbers(SeedingRequest::Manual { numbers })
            .unwrap();
        t.start().unwrap();
        for (round, (white, black), kind) in [
            (1, (1, 2), crate::GameKind::Chess),
            (2, (2, 1), crate::GameKind::Checkers),
        ] {
            t.add_round(RoundPairings {
                games: vec![BoardPairing {
                    white: TournamentPlayerId(white),
                    black: TournamentPlayerId(black),
                }],
                bye: None,
            })
            .unwrap();
            t.set_round_game_kind(round, kind).unwrap();
            t.publish_round(round).unwrap();
            // Player 2 wins both.
            let result = if white == 2 { WhiteWin } else { BlackWin };
            t.set_result(round, 1, Some(result)).unwrap();
            t.close_round(round).unwrap();
        }
        assert_eq!(t.status(), TournamentStatus::Finished);

        let reports = local_rating_reports(std::slice::from_ref(&t), &t, &start()).unwrap();
        let of = |tc: RatingPool, n: i64| {
            reports
                .iter()
                .find(|r| r.time_control == tc && r.player == TournamentPlayerId(n))
                .unwrap()
        };
        // Rapid: one chess game, from the rapid ratings. Checkers: one game, from the
        // standard ratings (both 2000).
        assert_eq!(reports.len(), 4);
        assert_eq!(of(RatingPool::Rapid, 1).games.len(), 1);
        assert_eq!(of(RatingPool::Rapid, 1).before, r(1700));
        assert_eq!(of(RatingPool::Checkers, 1).before, r(2000));
        assert_eq!(of(RatingPool::Checkers, 2).games[0].round, 2);
        assert!(of(RatingPool::Rapid, 2).change > 0 && of(RatingPool::Checkers, 2).change > 0);

        let ratings = local_ratings(std::slice::from_ref(&t), &start()).unwrap();
        assert_eq!(line(&ratings.rapid, 2).games, 1);
        assert_eq!(line(&ratings.checkers, 2).games, 1);
        assert!(ratings.standard.is_empty() && ratings.blitz.is_empty());

        // Shown and seeded: chess rapid rating, local checkers before, and their average.
        let before = local_ratings_before(&[], &t, &start(), RatingPool::Checkers).unwrap();
        t.set_local_ratings(before);
        let p1 = t.player(TournamentPlayerId(1)).unwrap().clone();
        assert_eq!(t.chess_rating_of(&p1), Some(r(1700)));
        assert_eq!(t.checkers_rating_of(&p1), Some(r(2000)));
        assert_eq!(t.rating_of(&p1), Some(r(1850)));
    }

    #[test]
    fn a_missing_start_rating_comes_from_the_player_list() {
        // Neither player had a FIDE rating when they joined.
        let t = duel(1, "2026-12-19", (1, None), (2, None), [Draw, Draw]);
        let listed = |id: i64, standard: Option<u16>, rapid: Option<u16>| Player {
            id: PlayerId(id),
            details: PlayerDetails::new(PlayerInput {
                surname: "Gulbinas".into(),
                first_name: "Ignas".into(),
                standard_rating: standard,
                rapid_rating: rapid,
                ..Default::default()
            })
            .unwrap(),
        };
        let start = LocalStart::new(
            r(1200),
            &[listed(1, Some(1800), None), listed(2, None, Some(1747))],
        );
        let ratings = local_ratings(&[t], &start).unwrap();
        let one = line(&ratings.standard, 1);
        assert_eq!((one.start, one.start_from_fide), (r(1800), true));
        // Only a rapid rating: a standard tournament starts from the default.
        let two = line(&ratings.standard, 2);
        assert_eq!((two.start, two.start_from_fide), (r(1200), false));
    }

    #[test]
    fn each_time_control_has_its_own_rating_and_rapid_falls_back_to_standard() {
        let rapid = tournament(
            1,
            "2026-01-10",
            TimeControl::Rapid,
            &[(1, Some(1800), None), (2, None, None)],
            &[&[(1, 2, BlackWin)], &[(2, 1, Draw)]],
        );
        let ratings = local_ratings(&[rapid], &start()).unwrap();
        assert!(ratings.standard.is_empty());
        let one = line(&ratings.rapid, 1);
        assert_eq!((one.start, one.start_from_fide), (r(1800), true));
    }

    #[test]
    fn a_tournament_report_matches_its_history_and_estimates_a_running_one() {
        let jan = duel(
            1,
            "2026-01-10",
            (1, Some(1800)),
            (2, None),
            [WhiteWin, Draw],
        );
        let feb = duel(
            2,
            "2026-02-10",
            (1, Some(1800)),
            (2, None),
            [WhiteWin, WhiteWin],
        );
        let all = [jan.clone(), feb.clone()];
        let history = local_ratings(&all, &start()).unwrap();
        let reports = local_rating_reports(&all, &feb, &start()).unwrap();
        let one = reports.iter().find(|r| r.player_id == PlayerId(1)).unwrap();
        assert_eq!(one, &line(&history.standard, 1).history[1].report);

        // A draft can't be rated; a running one counts its closed rounds.
        let mut running = Tournament::new(TournamentId(3), jan.settings().clone());
        assert_eq!(
            local_rating_reports(&all, &running, &start()).unwrap_err(),
            TournamentError::NotStarted
        );
        running = jan.clone();
        assert_eq!(
            local_rating_reports(&[], &running, &start()).unwrap().len(),
            2
        );
    }

    fn result(n: u8) -> GameResult {
        match n % 4 {
            0 => WhiteWin,
            1 => BlackWin,
            2 => Draw,
            _ => GameResult::WhiteForfeitWin,
        }
    }

    fn kind_of(kinds: &[[crate::GameKind; 2]; 3], i: usize) -> crate::GameKind {
        kinds[i / 2][i % 2]
    }

    /// A finished 4-player rapid chess + checkers round-robin: `kinds[r][b]` is the
    /// game on board `b` of round `r`.
    fn mixed_four(kinds: [[crate::GameKind; 2]; 3], results: [[GameResult; 2]; 3]) -> Tournament {
        let settings = TournamentSettings::new(SettingsInput {
            time_control: TimeControl::Rapid,
            mixed_games: true,
            ..crate::settings::tests::input()
        })
        .unwrap();
        let mut t = Tournament::new(TournamentId(1), settings);
        for n in 1..=4 {
            let player = Player {
                id: PlayerId(n),
                details: PlayerDetails::new(PlayerInput {
                    surname: format!("Žaidėjas {n}"),
                    first_name: "Ona".into(),
                    rapid_rating: Some(1500 + 50 * u16::try_from(n).unwrap()),
                    ..Default::default()
                })
                .unwrap(),
            };
            t.add_player(TournamentPlayerId(n), &player).unwrap();
        }
        let numbers = (1..=4)
            .map(|n| SeededPlayer {
                id: TournamentPlayerId(i64::from(n)),
                start_number: StartNumber::new(n).unwrap(),
            })
            .collect();
        t.assign_start_numbers(SeedingRequest::Manual { numbers })
            .unwrap();
        t.start().unwrap();
        let berger = [[(1, 4), (2, 3)], [(4, 3), (1, 2)], [(2, 4), (3, 1)]];
        for (r, round) in (1u16..).zip(berger) {
            t.add_round(RoundPairings {
                games: round
                    .iter()
                    .map(|&(w, b)| BoardPairing {
                        white: TournamentPlayerId(w),
                        black: TournamentPlayerId(b),
                    })
                    .collect(),
                bye: None,
            })
            .unwrap();
            let i = usize::from(r - 1);
            for board in 1..=2u16 {
                let b = usize::from(board - 1);
                t.set_game_kind(r, board, kinds[i][b]).unwrap();
            }
            t.publish_round(r).unwrap();
            for board in 1..=2u16 {
                t.set_result(r, board, Some(results[i][usize::from(board - 1)]))
                    .unwrap();
            }
            t.close_round(r).unwrap();
        }
        t
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig::with_cases(64))]

        #[test]
        fn every_mixed_game_counts_for_exactly_one_rating(
            checkers in proptest::collection::vec(proptest::bool::ANY, 6),
            outcomes in proptest::collection::vec(0u8..4, 6),
        ) {
            let kind = |i: usize| if checkers[i] { crate::GameKind::Checkers } else { crate::GameKind::Chess };
            let kinds = [[kind(0), kind(1)], [kind(2), kind(3)], [kind(4), kind(5)]];
            let res = |i: usize| result(outcomes[i]);
            let results = [[res(0), res(1)], [res(2), res(3)], [res(4), res(5)]];
            let t = mixed_four(kinds, results);
            let reports = local_rating_reports(std::slice::from_ref(&t), &t, &start()).unwrap();
            // Each played game appears twice (once per player) in exactly its own rating.
            for (tc, kind) in [
                (RatingPool::Rapid, crate::GameKind::Chess),
                (RatingPool::Checkers, crate::GameKind::Checkers),
            ] {
                let played = (0..6)
                    .filter(|&i| kind == kind_of(&kinds, i) && result(outcomes[i]).is_played())
                    .count();
                let counted: usize = reports
                    .iter()
                    .filter(|r| r.time_control == tc)
                    .map(|r| r.games.len())
                    .sum();
                proptest::prop_assert_eq!(counted, 2 * played);
            }
            proptest::prop_assert!(reports
                .iter()
                .all(|r| matches!(r.time_control, RatingPool::Rapid | RatingPool::Checkers)));
        }

        #[test]
        fn every_history_adds_up(
            events in proptest::collection::vec((0u8..4, 0u8..4, 1u8..4, 1u8..4), 1..6),
            fide in proptest::option::of(1000u16..2700),
        ) {
            // Duels among players 1–3 on successive days.
            let tournaments: Vec<Tournament> = events
                .iter()
                .zip(1i64..)
                .map(|(&(a, b, x, y), id)| {
                    let (x, y) = (i64::from(x), if x == y { i64::from(y % 3 + 1) } else { i64::from(y) });
                    let date = format!("2026-01-{id:02}");
                    duel(id, &date, (x, fide), (y, None), [result(a), result(b)])
                })
                .collect();
            let ratings = local_ratings(&tournaments, &start()).unwrap();
            for line in &ratings.standard {
                let mut rating = line.start;
                let mut games = 0;
                for event in &line.history {
                    proptest::prop_assert_eq!(event.report.before, rating);
                    proptest::prop_assert_eq!(event.report.games_before, games);
                    proptest::prop_assert_eq!(
                        i32::from(event.report.after.get()),
                        i32::from(rating.get()) + event.report.change
                    );
                    rating = event.report.after;
                    games += u32::try_from(event.report.games.len()).unwrap();
                }
                proptest::prop_assert_eq!(line.rating, rating);
                proptest::prop_assert_eq!(line.games, games);
            }
        }
    }
}
