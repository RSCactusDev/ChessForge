//! Data for print views: everything each printout shows, with players, scores and
//! results filled in. Language-neutral: the frontend translates labels and formats
//! numbers and dates in the printout's language.

use duelio_domain::{
    AbsenceKind, CategoryFilter, Color, ColorCell, Date, GameKind, GameResult, PairingSystem,
    Points, Rating, RoundAbsence, RoundCell, RoundStatus, StartPositionBoard, Tiebreak,
    TiebreakValue, TimeControl, Title, Tournament, TournamentError, TournamentPlayer,
    TournamentPlayerId, WithdrawalTreatment, compare_lt,
};
use std::cmp::Ordering;

use serde::Serialize;

/// The header every printout carries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct PrintHeader {
    pub name: String,
    pub place: Option<String>,
    pub start_date: Date,
    pub end_date: Date,
    pub time_control: TimeControl,
    pub time_control_text: Option<String>,
    /// Chess + checkers: boards play chess or checkers (checkers games marked "š").
    pub mixed_games: bool,
    pub chess960: bool,
}

/// A player as printed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct PrintPlayer {
    pub id: TournamentPlayerId,
    pub start_number: Option<u16>,
    pub title: Option<Title>,
    pub surname: String,
    pub first_name: String,
    /// The rating for the tournament's time control (chess + checkers: the chess
    /// rating; checkers: the local checkers rating before the tournament).
    pub rating: Option<Rating>,
    /// Chess + checkers: the local checkers rating before the tournament.
    pub checkers_rating: Option<Rating>,
    pub city: Option<String>,
    pub club: Option<String>,
}

/// One board on the pairings sheet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct PairingLine {
    pub board: u16,
    pub white: PrintPlayer,
    /// Score before the round (`None` for a player whose games are annulled).
    pub white_points: Option<Points>,
    pub black: PrintPlayer,
    pub black_points: Option<Points>,
    /// The result that counts (corrections applied), if any.
    pub result: Option<GameResult>,
    /// Not played because of an annulled withdrawal.
    pub not_played: bool,
    /// Decided in advance by a withdrawal (a forfeit known before the round).
    pub decided_by_withdrawal: bool,
    /// A checkers game in a chess + checkers tournament.
    pub checkers: bool,
}

/// The player with a bye in a round.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct ByeLine {
    pub player: PrintPlayer,
    pub points_before: Option<Points>,
    /// What the bye scores.
    pub bye_points: Points,
}

/// A player left out of a round by request (½ point) or absence (0).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct AbsenceLine {
    pub player: PrintPlayer,
    pub points_before: Option<Points>,
    pub kind: AbsenceKind,
}

/// Round pairings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct PairingsSheet {
    pub header: PrintHeader,
    pub round: u16,
    pub round_count: u16,
    pub status: RoundStatus,
    pub boards: Vec<PairingLine>,
    pub bye: Option<ByeLine>,
    /// In start-number order.
    pub absences: Vec<AbsenceLine>,
    /// Chess960: the starting position every board plays.
    pub start_position: Option<StartPositionBoard>,
}

/// One slip: a board for the players to fill in and sign.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct ResultSlip {
    pub board: u16,
    pub white: PrintPlayer,
    pub black: PrintPlayer,
    /// A checkers game in a chess + checkers tournament.
    pub checkers: bool,
}

/// Pairings with results of every published or closed round, in order; with
/// `up_to`, only rounds up to that one.
pub fn all_pairings(
    t: &Tournament,
    up_to: Option<u16>,
) -> Result<Vec<PairingsSheet>, TournamentError> {
    t.rounds()
        .iter()
        .filter(|r| r.status() != RoundStatus::Pending)
        .map(|r| r.number())
        .filter(|&n| up_to.is_none_or(|last| n <= last))
        .map(|n| pairings(t, n))
        .collect()
}

/// Result slips for a round: one per game to be played.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct ResultSlips {
    pub header: PrintHeader,
    pub round: u16,
    pub slips: Vec<ResultSlip>,
    /// Chess960: the starting position every board plays.
    pub start_position: Option<StartPositionBoard>,
}

/// A line of the standings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct StandingLine {
    /// The place in the tournament, or in the category if the sheet shows one.
    pub place: u16,
    pub place_to: u16,
    /// In a category: the place in the whole tournament.
    pub overall: Option<OverallPlace>,
    pub player: PrintPlayer,
    pub points: Points,
    /// In the tournament's tiebreak order; `None` where a tiebreak doesn't apply.
    pub tiebreaks: Vec<Option<TiebreakValue>>,
    /// Withdrawn with remaining games forfeited (still ranked).
    pub withdrawn: bool,
    /// Rating change estimate (`None` for unrated players).
    pub rating_change: Option<i32>,
}

/// A place in the whole tournament (`place` to `place_to` if shared).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct OverallPlace {
    pub place: u16,
    pub place_to: u16,
}

/// Standings after a round.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct StandingsSheet {
    pub header: PrintHeader,
    pub after_round: u16,
    pub round_count: u16,
    pub tiebreaks: Vec<Tiebreak>,
    pub lines: Vec<StandingLine>,
    /// Only the players of this category are listed, with their places in it.
    pub category: Option<CategoryFilter>,
    /// Withdrawn with games annulled: not ranked. Empty for a category.
    pub annulled: Vec<PrintPlayer>,
}

/// One game in a crosstable cell, from the row player's side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct CrossResult {
    pub round: u16,
    pub color: Color,
    pub points: Points,
    pub forfeit: bool,
    /// A checkers game in a chess + checkers tournament (marked "š").
    pub checkers: bool,
}

/// A crosstable row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct CrossLine {
    pub place: u16,
    pub place_to: u16,
    pub player: PrintPlayer,
    /// One cell per column (same order as rows), each with `games_per_pair` slots:
    /// slot 1 for the first cycle, slot 2 for the second. `None` = not played (yet).
    pub cells: Vec<Vec<Option<CrossResult>>>,
    pub points: Points,
    pub tiebreaks: Vec<Option<TiebreakValue>>,
    /// Rounds with the pairing-allocated bye.
    pub byes: Vec<u16>,
    /// Rounds left out by request or absence.
    pub absences: Vec<RoundAbsence>,
    /// Swiss layout: one cell per counted round (opponent's line number, color,
    /// result).
    pub rounds: Vec<RoundCell>,
}

/// The crosstable after a round.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct CrosstableSheet {
    pub header: PrintHeader,
    pub after_round: u16,
    pub round_count: u16,
    pub games_per_pair: u16,
    /// Swiss: print round by round ([`CrossLine::rounds`]), not as a grid.
    pub swiss: bool,
    pub tiebreaks: Vec<Tiebreak>,
    pub lines: Vec<CrossLine>,
    pub annulled: Vec<PrintPlayer>,
}

/// One player on the player list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct PlayerListLine {
    pub player: PrintPlayer,
    pub fide_id: Option<u32>,
    pub birth_year: Option<u16>,
    /// The first round a withdrawn player doesn't play, and how their games count.
    pub withdrawn: Option<PlayerListWithdrawal>,
}

/// A withdrawal as printed on the player list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct PlayerListWithdrawal {
    pub from_round: u16,
    /// Their games are annulled (not ranked); otherwise the rest are forfeits.
    pub annulled: bool,
}

/// The tournament's players.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct PlayerListSheet {
    pub header: PrintHeader,
    /// By start number; before the draw, by rating (highest first), then name.
    pub lines: Vec<PlayerListLine>,
}

/// The player list: by start number, or before the draw by rating and name.
pub fn player_list(t: &Tournament) -> PlayerListSheet {
    let mut entries: Vec<&TournamentPlayer> = t.players().iter().collect();
    entries.sort_by(|a, b| {
        let by_number = match (a.start_number, b.start_number) {
            (Some(x), Some(y)) => x.get().cmp(&y.get()),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        };
        by_number
            .then_with(|| t.rating_of(b).cmp(&t.rating_of(a)))
            .then_with(|| compare_lt(&a.surname, &b.surname))
            .then_with(|| compare_lt(&a.first_name, &b.first_name))
            .then_with(|| a.id.0.cmp(&b.id.0))
    });
    let lines = entries
        .into_iter()
        .map(|p| PlayerListLine {
            player: print_player(t, p),
            fide_id: p.fide_id.map(|id| id.get()),
            birth_year: p.birth_year,
            withdrawn: t.withdrawal_of(p.id).map(|w| PlayerListWithdrawal {
                from_round: w.from_round,
                annulled: w.treatment == WithdrawalTreatment::Annul,
            }),
        })
        .collect();
    PlayerListSheet {
        header: header(t),
        lines,
    }
}

/// One player's colors as printed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct ColorsLine {
    pub player: PrintPlayer,
    pub cells: Vec<ColorCell>,
    pub whites: u16,
    pub blacks: u16,
}

/// Every player's colors round by round, by start number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct ColorsSheet {
    pub header: PrintHeader,
    /// Rounds paired so far.
    pub rounds: u16,
    /// Rounds per cycle in a double round-robin (0 otherwise), to mark where the
    /// second cycle starts.
    pub cycle: u16,
    pub lines: Vec<ColorsLine>,
}

/// The colors sheet: each player's colors round by round, runs of three or more flagged.
pub fn colors(t: &Tournament) -> Result<ColorsSheet, TournamentError> {
    let history = t.color_history();
    let lines = history
        .rows
        .into_iter()
        .map(|row| {
            Ok(ColorsLine {
                player: player(t, row.player)?,
                cells: row.cells,
                whites: row.whites,
                blacks: row.blacks,
            })
        })
        .collect::<Result<_, TournamentError>>()?;
    let cycle = if t.settings().pairing_system() == PairingSystem::DoubleRoundRobin {
        t.round_count() / 2
    } else {
        0
    };
    Ok(ColorsSheet {
        header: header(t),
        rounds: history.rounds,
        cycle,
        lines,
    })
}

fn header(t: &Tournament) -> PrintHeader {
    let s = t.settings();
    PrintHeader {
        name: s.name().to_owned(),
        place: s.place().map(str::to_owned),
        start_date: s.start_date(),
        end_date: s.end_date(),
        time_control: s.time_control(),
        time_control_text: s.time_control_text().map(str::to_owned),
        mixed_games: s.mixed_games(),
        chess960: s.chess960().is_some(),
    }
}

/// A board of `kind` is marked as checkers (chess + checkers tournaments only).
fn is_marked(t: &Tournament, kind: GameKind) -> bool {
    t.settings().mixed_games() && kind == GameKind::Checkers
}

fn print_player(t: &Tournament, p: &TournamentPlayer) -> PrintPlayer {
    PrintPlayer {
        id: p.id,
        start_number: p.start_number.map(|n| n.get()),
        // FIDE titles are chess titles: a checkers tournament prints none (a chess +
        // checkers one keeps them).
        title: if t.settings().time_control() == TimeControl::Checkers {
            None
        } else {
            p.title
        },
        surname: p.surname.clone(),
        first_name: p.first_name.clone(),
        rating: if t.settings().mixed_games() {
            t.chess_rating_of(p)
        } else {
            t.rating_of(p)
        },
        checkers_rating: if t.settings().mixed_games() {
            t.checkers_rating_of(p)
        } else {
            None
        },
        city: p.city.clone(),
        club: p.club.clone(),
    }
}

fn player(t: &Tournament, id: TournamentPlayerId) -> Result<PrintPlayer, TournamentError> {
    t.player(id)
        .map(|p| print_player(t, p))
        .ok_or(TournamentError::PlayerNotInTournament)
}

fn players(
    t: &Tournament,
    ids: &[TournamentPlayerId],
) -> Result<Vec<PrintPlayer>, TournamentError> {
    ids.iter().map(|&id| player(t, id)).collect()
}

/// Round pairings, with scores before the round and results so far.
pub fn pairings(t: &Tournament, round: u16) -> Result<PairingsSheet, TournamentError> {
    let details = t.round_details(round)?;
    let score = |id: TournamentPlayerId| {
        details
            .scores_before
            .iter()
            .find(|s| s.player == id)
            .map(|s| s.points)
    };
    let boards = details
        .boards
        .iter()
        .map(|b| {
            Ok(PairingLine {
                board: b.board,
                white: player(t, b.white)?,
                white_points: score(b.white),
                black: player(t, b.black)?,
                black_points: score(b.black),
                result: b.result,
                not_played: b.not_played,
                decided_by_withdrawal: b.set_by_withdrawal,
                checkers: is_marked(t, b.kind),
            })
        })
        .collect::<Result<_, TournamentError>>()?;
    let bye = details
        .bye
        .map(|id| {
            Ok::<_, TournamentError>(ByeLine {
                player: player(t, id)?,
                points_before: score(id),
                bye_points: details.bye_points,
            })
        })
        .transpose()?;
    let absences = details
        .absences
        .iter()
        .map(|a| {
            Ok(AbsenceLine {
                player: player(t, a.player)?,
                points_before: score(a.player),
                kind: a.kind,
            })
        })
        .collect::<Result<_, TournamentError>>()?;
    Ok(PairingsSheet {
        header: header(t),
        round,
        round_count: t.round_count(),
        status: details.status,
        boards,
        bye,
        absences,
        start_position: details.start_position,
    })
}

/// Result slips: one per game still to be played over the board (games decided by a
/// withdrawal get none).
pub fn result_slips(t: &Tournament, round: u16) -> Result<ResultSlips, TournamentError> {
    let details = t.round_details(round)?;
    let slips = details
        .boards
        .iter()
        .filter(|b| !b.set_by_withdrawal && !b.not_played)
        .map(|b| {
            Ok(ResultSlip {
                board: b.board,
                white: player(t, b.white)?,
                black: player(t, b.black)?,
                checkers: is_marked(t, b.kind),
            })
        })
        .collect::<Result<_, TournamentError>>()?;
    Ok(ResultSlips {
        header: header(t),
        round,
        slips,
        start_position: t
            .round(round)
            .and_then(|r| r.start_position())
            .map(|p| p.board()),
    })
}

fn forfeit_withdrawn(t: &Tournament, id: TournamentPlayerId) -> bool {
    t.withdrawal_of(id)
        .is_some_and(|w| w.treatment == WithdrawalTreatment::ForfeitRemaining)
}

/// Standings after a closed round (`None`: after the last closed round), of
/// everyone or of one category.
pub fn standings(
    t: &Tournament,
    after_round: Option<u16>,
    category: Option<CategoryFilter>,
) -> Result<StandingsSheet, TournamentError> {
    let standings = match after_round {
        Some(round) => t.standings_after(round)?,
        None => t.standings()?,
    };
    let reports = t.rating_reports_after(standings.after_round)?;
    let category = category.map(|filter| t.category_standings(&standings, filter));
    let lines = standings
        .ranked
        .iter()
        .filter_map(|s| match &category {
            None => Some((s, None)),
            Some(c) => c
                .places
                .iter()
                .find(|p| p.player == s.player)
                .map(|p| (s, Some(p))),
        })
        .map(|(s, in_category)| {
            Ok(StandingLine {
                place: in_category.map_or(s.place, |p| p.place),
                place_to: in_category.map_or(s.place_to, |p| p.place_to),
                overall: in_category.map(|p| OverallPlace {
                    place: p.overall_place,
                    place_to: p.overall_place_to,
                }),
                player: player(t, s.player)?,
                points: s.points,
                tiebreaks: s.tiebreaks.iter().map(|tb| tb.value).collect(),
                withdrawn: forfeit_withdrawn(t, s.player),
                rating_change: reports
                    .iter()
                    .find(|r| r.player == s.player)
                    .and_then(|r| r.change),
            })
        })
        .collect::<Result<_, TournamentError>>()?;
    Ok(StandingsSheet {
        header: header(t),
        after_round: standings.after_round,
        round_count: t.round_count(),
        tiebreaks: t.settings().tiebreaks().as_slice().to_vec(),
        lines,
        annulled: if category.is_some() {
            Vec::new()
        } else {
            players(t, &standings.annulled)?
        },
        category: category.map(|c| c.filter),
    })
}

/// The crosstable after a closed round (`None`: after the last closed round).
pub fn crosstable(
    t: &Tournament,
    after_round: Option<u16>,
) -> Result<CrosstableSheet, TournamentError> {
    let table = match after_round {
        Some(round) => t.crosstable_after(round)?,
        None => t.crosstable()?,
    };
    let slots = usize::from(table.games_per_pair.max(1));
    let rounds_per_cycle = (t.round_count() / table.games_per_pair.max(1)).max(1);
    let lines = table
        .rows
        .iter()
        .map(|row| {
            let cells = row
                .cells
                .iter()
                .map(|games| {
                    let mut cell = vec![None; slots];
                    for g in games {
                        let slot = usize::from((g.round - 1) / rounds_per_cycle).min(slots - 1);
                        cell[slot] = Some(CrossResult {
                            round: g.round,
                            color: g.color,
                            points: g.points,
                            forfeit: g.forfeit,
                            checkers: g.checkers,
                        });
                    }
                    cell
                })
                .collect();
            Ok(CrossLine {
                place: row.standing.place,
                place_to: row.standing.place_to,
                player: player(t, row.standing.player)?,
                cells,
                points: row.standing.points,
                tiebreaks: row.standing.tiebreaks.iter().map(|tb| tb.value).collect(),
                byes: row.byes.clone(),
                absences: row.absences.clone(),
                rounds: row.rounds.clone(),
            })
        })
        .collect::<Result<_, TournamentError>>()?;
    Ok(CrosstableSheet {
        header: header(t),
        after_round: table.after_round,
        round_count: t.round_count(),
        games_per_pair: table.games_per_pair,
        swiss: table.swiss,
        tiebreaks: t.settings().tiebreaks().as_slice().to_vec(),
        lines,
        annulled: players(t, &table.annulled)?,
    })
}
