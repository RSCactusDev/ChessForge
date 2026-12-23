//! Rounds, games, corrections and withdrawals.

use serde::{Deserialize, Serialize};

use crate::{GameResult, Points, StartPosition, TournamentPlayerId, UtcTimestamp};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum RoundStatus {
    /// Paired but not published: board order and colors can still be changed.
    Pending,
    /// Published: results are being entered.
    Published,
    /// Closed: results are final. Changes only through corrections.
    Closed,
}

/// Which game a board plays. Only a chess + checkers tournament has both; in the
/// others every game is the tournament's own game (see [`crate::Tournament::game_kind`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum GameKind {
    #[default]
    Chess,
    Checkers,
    /// Every game of a Chess960 tournament; never set on a single board.
    Chess960,
}

/// A game in a round. Its board number is its position in the round (1-based).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub white: TournamentPlayerId,
    pub black: TournamentPlayerId,
    /// The result as entered when the round was open. After closing it never changes;
    /// see [`Round::result`] for the result with corrections applied.
    pub result: Option<GameResult>,
    /// Chess or checkers (chess + checkers tournaments; chess elsewhere). Fixed
    /// once the round is closed.
    pub kind: GameKind,
}

impl Game {
    pub fn involves(&self, player: TournamentPlayerId) -> bool {
        self.white == player || self.black == player
    }
}

/// A change to a result in a closed round.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Correction {
    /// 1-based board number in the round.
    pub board: u16,
    pub previous: GameResult,
    pub corrected: GameResult,
    pub reason: String,
    pub at: UtcTimestamp,
}

/// Why a player isn't paired in a round, decided before pairing (Swiss).
/// The pairing-allocated bye is separate: [`Round::bye`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum AbsenceKind {
    /// A bye the player asked for: ½ point, not rated (TRF `H`).
    HalfPointBye,
    /// A known absence: 0 points, not rated (TRF `Z`).
    ZeroPointBye,
}

impl AbsenceKind {
    pub fn points(self) -> Points {
        match self {
            AbsenceKind::HalfPointBye => Points::HALF,
            AbsenceKind::ZeroPointBye => Points::ZERO,
        }
    }
}

/// A player left out of a round's pairing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Absence {
    pub player: TournamentPlayerId,
    pub kind: AbsenceKind,
}

/// One round of a tournament.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Round {
    pub(crate) number: u16,
    pub(crate) status: RoundStatus,
    pub(crate) games: Vec<Game>,
    /// The pairing-allocated bye (odd number of players).
    pub(crate) bye: Option<TournamentPlayerId>,
    /// Players left out of the pairing by request or absence, in start-number order.
    pub(crate) absences: Vec<Absence>,
    /// In the order they were made.
    pub(crate) corrections: Vec<Correction>,
    /// Chess960: the starting position every board plays.
    pub(crate) start_position: Option<StartPosition>,
}

impl Round {
    /// Rebuilds a round loaded from storage.
    pub fn from_parts(
        number: u16,
        status: RoundStatus,
        games: Vec<Game>,
        bye: Option<TournamentPlayerId>,
        corrections: Vec<Correction>,
    ) -> Self {
        Round {
            number,
            status,
            games,
            bye,
            absences: Vec::new(),
            corrections,
            start_position: None,
        }
    }

    /// Adds the absences of a round loaded from storage.
    pub fn with_absences(mut self, absences: Vec<Absence>) -> Self {
        self.absences = absences;
        self
    }

    /// Adds the Chess960 position of a round loaded from storage.
    pub fn with_start_position(mut self, position: Option<StartPosition>) -> Self {
        self.start_position = position;
        self
    }

    pub fn number(&self) -> u16 {
        self.number
    }
    pub fn status(&self) -> RoundStatus {
        self.status
    }
    pub fn games(&self) -> &[Game] {
        &self.games
    }
    pub fn bye(&self) -> Option<TournamentPlayerId> {
        self.bye
    }
    pub fn absences(&self) -> &[Absence] {
        &self.absences
    }
    /// Whether `player` is left out of this round by request or absence.
    pub fn absence_of(&self, player: TournamentPlayerId) -> Option<AbsenceKind> {
        self.absences
            .iter()
            .find(|a| a.player == player)
            .map(|a| a.kind)
    }
    /// The Chess960 starting position (`None` in other games).
    pub fn start_position(&self) -> Option<StartPosition> {
        self.start_position
    }
    pub fn corrections(&self) -> &[Correction] {
        &self.corrections
    }

    /// The game on a 1-based board number.
    pub fn game(&self, board: u16) -> Option<&Game> {
        board
            .checked_sub(1)
            .and_then(|i| self.games.get(usize::from(i)))
    }

    /// The result on a board with corrections applied (the latest one wins).
    pub fn result(&self, board: u16) -> Option<GameResult> {
        self.corrections
            .iter()
            .rev()
            .find(|c| c.board == board)
            .map(|c| c.corrected)
            .or_else(|| self.game(board).and_then(|g| g.result))
    }

    /// The board number of a player's game in this round.
    pub fn board_of(&self, player: TournamentPlayerId) -> Option<u16> {
        self.games
            .iter()
            .position(|g| g.involves(player))
            .and_then(|i| u16::try_from(i + 1).ok())
    }

    pub(crate) fn game_mut(&mut self, board: u16) -> Option<&mut Game> {
        board
            .checked_sub(1)
            .and_then(|i| self.games.get_mut(usize::from(i)))
    }
}

/// What happens to a withdrawn player's games. The arbiter decides per case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum WithdrawalTreatment {
    /// All the player's games are left out of standings and tiebreaks
    /// (played games stay on record). Their remaining games aren't played.
    Annul,
    /// Played games stand; every remaining game is lost by forfeit.
    ForfeitRemaining,
}

/// A player who left the tournament.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Withdrawal {
    pub player: TournamentPlayerId,
    pub treatment: WithdrawalTreatment,
    /// The first round the player doesn't play.
    pub from_round: u16,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ts() -> UtcTimestamp {
        "2026-12-12T10:00:00Z".parse().unwrap()
    }

    fn round() -> Round {
        Round::from_parts(
            1,
            RoundStatus::Closed,
            vec![
                Game {
                    kind: crate::GameKind::Chess,
                    white: TournamentPlayerId(1),
                    black: TournamentPlayerId(2),
                    result: Some(GameResult::WhiteWin),
                },
                Game {
                    kind: crate::GameKind::Chess,
                    white: TournamentPlayerId(3),
                    black: TournamentPlayerId(4),
                    result: Some(GameResult::Draw),
                },
            ],
            Some(TournamentPlayerId(5)),
            vec![],
        )
    }

    #[test]
    fn boards_are_one_based() {
        let r = round();
        assert_eq!(r.game(0), None);
        assert_eq!(r.game(1).map(|g| g.white), Some(TournamentPlayerId(1)));
        assert_eq!(r.game(3), None);
        assert_eq!(r.board_of(TournamentPlayerId(4)), Some(2));
        assert_eq!(r.board_of(TournamentPlayerId(5)), None);
    }

    #[test]
    fn latest_correction_wins() {
        let mut r = round();
        assert_eq!(r.result(1), Some(GameResult::WhiteWin));
        r.corrections.push(Correction {
            board: 1,
            previous: GameResult::WhiteWin,
            corrected: GameResult::Draw,
            reason: "Wrong slip".into(),
            at: ts(),
        });
        r.corrections.push(Correction {
            board: 1,
            previous: GameResult::Draw,
            corrected: GameResult::BlackWin,
            reason: "Checked scoresheets".into(),
            at: ts(),
        });
        assert_eq!(r.result(1), Some(GameResult::BlackWin));
        // The original result is kept.
        assert_eq!(r.game(1).unwrap().result, Some(GameResult::WhiteWin));
        assert_eq!(r.result(2), Some(GameResult::Draw));
    }
}
