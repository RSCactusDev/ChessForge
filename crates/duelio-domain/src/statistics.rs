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

use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeSet, HashMap};
use std::hash::Hash;

use serde::Serialize;

use crate::{
    Color, Date, GameKind, GameResult, Outcome, Player, PlayerId, Rating, RoundStatus, Sex,
    TimeControl, Tournament, TournamentError, TournamentId, TournamentPlayer, TournamentPlayerId,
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
    round: u16,
    kind: GameKind,
    white: &'a TournamentPlayer,
    black: &'a TournamentPlayer,
    result: GameResult,
}

/// Whether the player was withdrawn with their games annulled.
fn is_annulled(t: &Tournament, player: TournamentPlayerId) -> bool {
    t.withdrawal_of(player)
        .is_some_and(|w| w.treatment == WithdrawalTreatment::Annul)
}

/// A tournament's games that count, in round and board order, and the round of each
/// game decided by forfeit.
fn counted_games(t: &Tournament, game: Option<GameKind>) -> (Vec<CountedGame<'_>>, Vec<u16>) {
    let mut games = Vec::new();
    let mut forfeits = Vec::new();
    for round in t.rounds() {
        if round.status() != RoundStatus::Closed {
            continue;
        }
        for (board, g) in (1u16..).zip(round.games()) {
            if game.is_some_and(|kind| t.game_kind(g) != kind)
                || is_annulled(t, g.white)
                || is_annulled(t, g.black)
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
                    round: round.number(),
                    kind: t.game_kind(g),
                    white,
                    black,
                    result,
                });
            } else {
                forfeits.push(round.number());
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

fn compare_names(a: (&str, &str), b: (&str, &str)) -> Ordering {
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
    let (mut count, mut white_wins, mut draws, mut black_wins, mut forfeits) = (0, 0, 0, 0, 0usize);

    for t in tournaments {
        let (games, forfeited) = counted_games(t, filter.game);
        if !games.is_empty() {
            years.insert(year_of(t));
        }
        if filter.year.is_some_and(|y| y != year_of(t)) {
            continue;
        }
        forfeits += forfeited.len();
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
        forfeits: u32::try_from(forfeits).unwrap_or(u32::MAX),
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

/// Rated games a player needs for the best performance: one win alone would top it.
pub const MIN_GAMES_FOR_BEST_PERFORMANCE: u32 = 3;
/// The shortest winning streak worth showing.
const MIN_STREAK: u32 = 2;

/// How a tournament's (or a round's) games ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct ResultTotals {
    /// Played over the board: White wins + draws + Black wins.
    pub games: u32,
    pub white_wins: u32,
    pub draws: u32,
    pub black_wins: u32,
    /// Not among `games`.
    pub forfeits: u32,
}

impl ResultTotals {
    fn add(&mut self, result: GameResult) {
        self.games += 1;
        match result.outcome(Color::White) {
            Outcome::Win => self.white_wins += 1,
            Outcome::Draw => self.draws += 1,
            Outcome::Loss => self.black_wins += 1,
        }
    }
}

/// How one closed round's games ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct RoundTotals {
    pub round: u16,
    pub totals: ResultTotals,
}

/// A game the lower-rated player won, by the rating for the game that was played.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Upset {
    pub round: u16,
    pub game: GameKind,
    pub winner: TournamentPlayerId,
    pub winner_rating: Rating,
    pub loser: TournamentPlayerId,
    pub loser_rating: Rating,
}

impl Upset {
    fn gap(&self) -> u16 {
        self.loser_rating
            .get()
            .saturating_sub(self.winner_rating.get())
    }
}

/// Games won in a row. A bye or a forfeit neither counts nor ends a streak.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct WinningStreak {
    pub player: TournamentPlayerId,
    pub wins: u32,
    pub from_round: u16,
    pub to_round: u16,
}

/// A player's performance rating.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Performance {
    pub player: TournamentPlayerId,
    pub performance: i32,
}

/// Players by the age they reach in the year the tournament ends (as FIDE's youth and
/// senior categories count it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum AgeGroup {
    UpTo10,
    From11To14,
    From15To18,
    From19To49,
    From50To64,
    From65,
}

impl AgeGroup {
    fn of(birth_year: u16, year: u16) -> Self {
        match year.saturating_sub(birth_year) {
            0..=10 => AgeGroup::UpTo10,
            11..=14 => AgeGroup::From11To14,
            15..=18 => AgeGroup::From15To18,
            19..=49 => AgeGroup::From19To49,
            50..=64 => AgeGroup::From50To64,
            _ => AgeGroup::From65,
        }
    }
}

/// How many players share a value; `None`: not filled in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct PlayerCount<T> {
    pub value: Option<T>,
    pub players: u32,
}

/// One tournament's statistics. The highlights list everyone who shares the best.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct TournamentStatistics {
    pub totals: ResultTotals,
    /// The closed rounds, in order.
    pub rounds: Vec<RoundTotals>,
    pub upsets: Vec<Upset>,
    pub streaks: Vec<WinningStreak>,
    /// Always empty with checkers games: FIDE performance is for chess.
    pub performances: Vec<Performance>,
    pub min_games_for_performance: u32,
    /// Everyone entered, also withdrawn players. Most players first, not filled in last.
    pub cities: Vec<PlayerCount<String>>,
    pub clubs: Vec<PlayerCount<String>>,
    /// Youngest first, not filled in last.
    pub ages: Vec<PlayerCount<AgeGroup>>,
    /// Women, men, not filled in.
    pub sexes: Vec<PlayerCount<Sex>>,
}

/// One tournament's statistics after its closed rounds. A tournament with checkers
/// games needs its local ratings (see [`Tournament::set_local_ratings`]) for upsets.
pub fn tournament_statistics(t: &Tournament) -> Result<TournamentStatistics, TournamentError> {
    let (games, forfeits) = counted_games(t, None);
    let mut totals = ResultTotals::default();
    let mut rounds: Vec<RoundTotals> = t
        .rounds()
        .iter()
        .filter(|r| r.status() == RoundStatus::Closed)
        .map(|r| RoundTotals {
            round: r.number(),
            totals: ResultTotals::default(),
        })
        .collect();
    for g in &games {
        totals.add(g.result);
        if let Some(r) = rounds.iter_mut().find(|r| r.round == g.round) {
            r.totals.add(g.result);
        }
    }
    for &round in &forfeits {
        totals.forfeits += 1;
        if let Some(r) = rounds.iter_mut().find(|r| r.round == round) {
            r.totals.forfeits += 1;
        }
    }

    let year = year_of(t);
    let players = t.players();
    Ok(TournamentStatistics {
        totals,
        rounds,
        upsets: best_by_key(upsets(t, &games), Upset::gap),
        streaks: best_by_key(streaks(t, &games), |s| s.wins),
        performances: best_by_key(performances(t)?, |p| p.performance),
        min_games_for_performance: MIN_GAMES_FOR_BEST_PERFORMANCE,
        cities: count_names(players.iter().map(|p| p.city.as_deref())),
        clubs: count_names(players.iter().map(|p| p.club.as_deref())),
        ages: count(
            players
                .iter()
                .map(|p| p.birth_year.map(|born| AgeGroup::of(born, year))),
            Ord::cmp,
        ),
        sexes: count(players.iter().map(|p| p.sex), |a, b| {
            (*a == Sex::Male).cmp(&(*b == Sex::Male))
        }),
    })
}

/// All the items with the highest key, in their order.
fn best_by_key<T, K: Ord>(items: Vec<T>, key: impl Fn(&T) -> K) -> Vec<T> {
    let Some(best) = items.iter().map(&key).max() else {
        return Vec::new();
    };
    items.into_iter().filter(|i| key(i) == best).collect()
}

fn upsets(t: &Tournament, games: &[CountedGame<'_>]) -> Vec<Upset> {
    games
        .iter()
        .filter_map(|g| {
            let (winner, loser) = match g.result.outcome(Color::White) {
                Outcome::Win => (g.white, g.black),
                Outcome::Loss => (g.black, g.white),
                Outcome::Draw => return None,
            };
            let rating = |p| match g.kind {
                GameKind::Chess => t.chess_rating_of(p),
                GameKind::Checkers => t.checkers_rating_of(p),
            };
            let upset = Upset {
                round: g.round,
                game: g.kind,
                winner: winner.id,
                winner_rating: rating(winner)?,
                loser: loser.id,
                loser_rating: rating(loser)?,
            };
            (upset.gap() > 0).then_some(upset)
        })
        .collect()
}

/// Every streak of at least [`MIN_STREAK`] wins.
fn streaks(t: &Tournament, games: &[CountedGame<'_>]) -> Vec<WinningStreak> {
    let mut streaks = Vec::new();
    for player in t.players() {
        let mut current: Option<WinningStreak> = None;
        for g in games {
            let color = if g.white.id == player.id {
                Color::White
            } else if g.black.id == player.id {
                Color::Black
            } else {
                continue;
            };
            if g.result.outcome(color) == Outcome::Win {
                let streak = current.get_or_insert(WinningStreak {
                    player: player.id,
                    wins: 0,
                    from_round: g.round,
                    to_round: g.round,
                });
                streak.wins += 1;
                streak.to_round = g.round;
            } else {
                streaks.extend(current.take());
            }
        }
        streaks.extend(current);
    }
    streaks.retain(|s| s.wins >= MIN_STREAK);
    streaks
}

fn performances(t: &Tournament) -> Result<Vec<Performance>, TournamentError> {
    if t.status() == TournamentStatus::Draft || t.plays_checkers() {
        return Ok(Vec::new());
    }
    let min = usize::try_from(MIN_GAMES_FOR_BEST_PERFORMANCE).unwrap_or(usize::MAX);
    Ok(t.rating_reports()?
        .into_iter()
        .filter(|r| r.games.len() >= min && !is_annulled(t, r.player))
        .filter_map(|r| {
            Some(Performance {
                player: r.player,
                performance: r.performance?,
            })
        })
        .collect())
}

/// Counts each value, in `order`, with those not filled in last.
fn count<T: Eq + Hash>(
    values: impl Iterator<Item = Option<T>>,
    order: impl Fn(&T, &T) -> Ordering,
) -> Vec<PlayerCount<T>> {
    let mut counts: HashMap<Option<T>, u32> = HashMap::new();
    for value in values {
        *counts.entry(value).or_default() += 1;
    }
    let mut counts: Vec<PlayerCount<T>> = counts
        .into_iter()
        .map(|(value, players)| PlayerCount { value, players })
        .collect();
    counts.sort_by(|a, b| match (&a.value, &b.value) {
        (Some(a), Some(b)) => order(a, b),
        (a, b) => a.is_none().cmp(&b.is_none()),
    });
    counts
}

/// Counts names (cities, clubs): most players first, then by name.
fn count_names<'a>(names: impl Iterator<Item = Option<&'a str>>) -> Vec<PlayerCount<String>> {
    let mut counts = count(names.map(|n| n.map(str::to_owned)), |a, b| {
        compare_lt(a, b).then_with(|| a.cmp(b))
    });
    counts.sort_by_key(|c| (c.value.is_none(), Reverse(c.players)));
    counts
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
        let players = [person(1), person(2), person(3)];
        trio_of(
            players,
            id,
            date,
            time_control,
            mixed_games,
            results,
            closed,
        )
    }

    fn trio_of(
        players: [Player; 3],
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
        for (n, player) in (1..).zip(&players) {
            t.add_player(entry(n), player).unwrap();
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

    fn rated(id: i64, rating: u16, city: Option<&str>, born: Option<u16>) -> Player {
        Player {
            id: PlayerId(id),
            details: PlayerDetails::new(PlayerInput {
                surname: format!("Žaidėjas {id}"),
                first_name: "Ona".into(),
                standard_rating: Some(rating),
                city: city.map(str::to_owned),
                birth_year: born,
                sex: (id == 2).then_some(Sex::Female),
                ..Default::default()
            })
            .unwrap(),
        }
    }

    fn rated_trio(mixed: bool, results: [GameResult; 3]) -> Tournament {
        let players = [
            rated(1, 1500, Some("Šiauliai"), Some(2012)),
            rated(2, 1900, None, Some(1976)),
            rated(3, 1700, Some("Šiauliai"), None),
        ];
        trio_of(
            players,
            1,
            "2026-01-10",
            TimeControl::Standard,
            mixed,
            results,
            3,
        )
    }

    const fn entry(n: i64) -> TournamentPlayerId {
        TournamentPlayerId(100 + n)
    }

    #[test]
    fn a_tournaments_results_by_round() {
        let s =
            tournament_statistics(&rated_trio(false, [WhiteWin, WhiteForfeitWin, Draw])).unwrap();
        assert_eq!(
            s.totals,
            ResultTotals {
                games: 2,
                white_wins: 1,
                draws: 1,
                black_wins: 0,
                forfeits: 1
            }
        );
        let by_round: Vec<_> = s
            .rounds
            .iter()
            .map(|r| (r.round, r.totals.games, r.totals.forfeits))
            .collect();
        assert_eq!(by_round, [(1, 1, 0), (2, 0, 1), (3, 1, 0)]);
    }

    #[test]
    fn biggest_upset_and_longest_streak() {
        // 1 (1500) beats 2 (1900) and then 3 (1700); 3 beats 2, a smaller upset.
        let s = tournament_statistics(&rated_trio(false, [WhiteWin, BlackWin, BlackWin])).unwrap();
        assert_eq!(s.upsets.len(), 1);
        let u = s.upsets[0];
        assert_eq!(
            (u.round, u.winner, u.loser, u.gap()),
            (1, entry(1), entry(2), 400)
        );
        assert_eq!(
            s.streaks,
            [WinningStreak {
                player: entry(1),
                wins: 2,
                from_round: 1,
                to_round: 2
            }]
        );
        assert!(s.performances.is_empty(), "only two games each");
        // The favourites win: no upset.
        let s = tournament_statistics(&rated_trio(false, [BlackWin, WhiteWin, WhiteWin])).unwrap();
        assert!(s.upsets.is_empty());
    }

    #[test]
    fn everyone_with_the_same_best_is_listed() {
        // 1 beats 2 (400 higher in chess), then 3 (400 higher in checkers).
        let mut t = rated_trio(true, [WhiteWin, BlackWin, Draw]);
        // Round 2 is checkers.
        let r = |n| Rating::new(n).unwrap();
        t.set_local_ratings(HashMap::from([
            (entry(1), r(1200)),
            (entry(2), r(1200)),
            (entry(3), r(1600)),
        ]));
        let s = tournament_statistics(&t).unwrap();
        let upsets: Vec<_> = s
            .upsets
            .iter()
            .map(|u| (u.round, u.game, u.gap()))
            .collect();
        assert_eq!(
            upsets,
            [(1, GameKind::Chess, 400), (2, GameKind::Checkers, 400)]
        );
    }

    #[test]
    fn best_performance_needs_enough_games() {
        let games = |n: usize| {
            let settings = TournamentSettings::new(SettingsInput {
                pairing_system: PairingSystem::SingleRoundRobin,
                ..crate::settings::tests::input()
            })
            .unwrap();
            let mut t = Tournament::new(TournamentId(1), settings);
            for n in 1u16..=4 {
                t.add_player(entry(n.into()), &rated(n.into(), 1500, None, None))
                    .unwrap();
            }
            let numbers = (1u16..=4)
                .map(|n| SeededPlayer {
                    id: entry(n.into()),
                    start_number: StartNumber::new(n).unwrap(),
                })
                .collect();
            t.assign_start_numbers(SeedingRequest::Manual { numbers })
                .unwrap();
            t.start().unwrap();
            let rounds = [[(1, 4), (2, 3)], [(4, 3), (1, 2)], [(2, 4), (3, 1)]];
            for (number, round) in (1u16..).zip(&rounds[..n]) {
                t.add_round(RoundPairings {
                    games: round
                        .iter()
                        .map(|&(w, b)| BoardPairing {
                            white: entry(w),
                            black: entry(b),
                        })
                        .collect(),
                    bye: None,
                })
                .unwrap();
                t.publish_round(number).unwrap();
                for (board, &(w, _)) in (1u16..).zip(round) {
                    let result = if w == 1 { WhiteWin } else { Draw };
                    t.set_result(number, board, Some(result)).unwrap();
                }
                t.close_round(number).unwrap();
            }
            tournament_statistics(&t).unwrap()
        };
        assert!(games(2).performances.is_empty());
        let best = games(3).performances;
        assert_eq!(best.len(), 1);
        assert_eq!(best[0].player, entry(1));
        assert!(best[0].performance > 1500);
    }

    #[test]
    fn players_by_city_age_and_sex() {
        let s = tournament_statistics(&rated_trio(false, [Draw, Draw, Draw])).unwrap();
        let cities: Vec<_> = s
            .cities
            .iter()
            .map(|c| (c.value.as_deref(), c.players))
            .collect();
        assert_eq!(cities, [(Some("Šiauliai"), 2), (None, 1)]);
        assert_eq!(
            s.clubs,
            [PlayerCount {
                value: None,
                players: 3
            }]
        );
        let ages: Vec<_> = s.ages.iter().map(|c| (c.value, c.players)).collect();
        assert_eq!(
            ages,
            [
                (Some(AgeGroup::From11To14), 1),
                (Some(AgeGroup::From50To64), 1),
                (None, 1)
            ]
        );
        assert_eq!(s.sexes[0].value, Some(Sex::Female));
        assert_eq!(
            s.sexes[1],
            PlayerCount {
                value: None,
                players: 2
            }
        );
    }

    #[test]
    fn a_draft_only_counts_its_players() {
        let mut t = Tournament::new(
            TournamentId(1),
            TournamentSettings::new(crate::settings::tests::input()).unwrap(),
        );
        t.add_player(entry(1), &person(1)).unwrap();
        let s = tournament_statistics(&t).unwrap();
        assert_eq!((s.totals, s.rounds.len()), (ResultTotals::default(), 0));
        assert_eq!(s.cities[0].players, 1);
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
            for t in &all {
                let one = tournament_statistics(t).unwrap();
                prop_assert_eq!(one.totals.games + one.totals.forfeits, 3);
                prop_assert_eq!(
                    one.rounds.iter().map(|r| r.totals.games).sum::<u32>(),
                    one.totals.games
                );
            }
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
