//! The crosstable: every ranked player's result against every other, in ranking order.

use serde::Serialize;

use crate::round::RoundStatus;
use crate::{
    AbsenceKind, Color, Points, Standing, Tournament, TournamentError, TournamentPlayerId,
};

/// One game in a crosstable cell, from the row player's point of view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct CrossGame {
    pub round: u16,
    /// The row player's color.
    pub color: Color,
    /// Points the row player scored.
    pub points: Points,
    /// Decided by forfeit (shown as `+` or `-`), not over the board.
    pub forfeit: bool,
}

/// A row: the player's standing and their games against each column player.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct CrosstableRow {
    pub standing: Standing,
    /// One cell per column, in the same order as the rows. Each cell lists the games
    /// against that opponent in round order (empty on the diagonal and for games not
    /// yet counted).
    pub cells: Vec<Vec<CrossGame>>,
    /// Rounds in which the player had the pairing-allocated bye.
    pub byes: Vec<u16>,
    /// Rounds the player was left out by request or absence, in round order.
    pub absences: Vec<RoundAbsence>,
}

/// A round a player was left out by request (½ point) or absence (0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct RoundAbsence {
    pub round: u16,
    pub kind: AbsenceKind,
}

/// The crosstable after a round.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Crosstable {
    /// The last round counted; 0 before any round is closed.
    pub after_round: u16,
    /// Games per pair: 1 for single round-robin, 2 for double (two cells per opponent).
    pub games_per_pair: u16,
    /// In ranking order; columns follow the same order.
    pub rows: Vec<CrosstableRow>,
    /// Players withdrawn with their games annulled: not in the grid, listed below.
    pub annulled: Vec<TournamentPlayerId>,
}

impl Tournament {
    /// The crosstable after the last closed round.
    pub fn crosstable(&self) -> Result<Crosstable, TournamentError> {
        self.crosstable_from(self.standings()?)
    }

    /// The crosstable counting rounds 1 to `round`, which must be closed.
    pub fn crosstable_after(&self, round: u16) -> Result<Crosstable, TournamentError> {
        self.crosstable_from(self.standings_after(round)?)
    }

    fn crosstable_from(&self, standings: crate::Standings) -> Result<Crosstable, TournamentError> {
        let order: Vec<TournamentPlayerId> = standings.ranked.iter().map(|s| s.player).collect();
        let column = |id: TournamentPlayerId| order.iter().position(|&p| p == id);
        let mut rows: Vec<CrosstableRow> = standings
            .ranked
            .into_iter()
            .map(|standing| CrosstableRow {
                standing,
                cells: vec![Vec::new(); order.len()],
                byes: Vec::new(),
                absences: Vec::new(),
            })
            .collect();

        let counted = self
            .rounds()
            .iter()
            .filter(|r| r.number() <= standings.after_round && r.status() == RoundStatus::Closed);
        for round in counted {
            for (board, game) in (1u16..).zip(round.games()) {
                let (Some(white), Some(black)) = (column(game.white), column(game.black)) else {
                    continue; // against a player whose games are annulled
                };
                let Some(result) = round.result(board) else {
                    continue;
                };
                for (me, opponent, color) in
                    [(white, black, Color::White), (black, white, Color::Black)]
                {
                    rows[me].cells[opponent].push(CrossGame {
                        round: round.number(),
                        color,
                        points: result.points(color),
                        forfeit: !result.is_played(),
                    });
                }
            }
            if let Some(bye) = round.bye().and_then(column) {
                rows[bye].byes.push(round.number());
            }
            for absence in round.absences() {
                if let Some(row) = column(absence.player) {
                    rows[row].absences.push(RoundAbsence {
                        round: round.number(),
                        kind: absence.kind,
                    });
                }
            }
        }

        Ok(Crosstable {
            after_round: standings.after_round,
            games_per_pair: self.settings().pairing_system().cycles(),
            rows,
            annulled: standings.annulled,
        })
    }
}
