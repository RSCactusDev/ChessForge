//! Each player's colors round by round, to check the color balance (e.g. no one
//! getting the same color three times in a row).

use serde::Serialize;

use crate::{AbsenceKind, GameResult, Tournament, TournamentPlayerId};

/// What a player had in one round.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum RoundColor {
    White,
    Black,
    /// Pairing-allocated bye.
    Bye,
    /// A bye the player asked for (½ point).
    HalfPointBye,
    /// A known absence (0 points).
    ZeroPointBye,
    /// Not paired, or the game was annulled by a withdrawal.
    None,
}

/// One round in a player's color history.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct ColorCell {
    pub round: u16,
    pub color: RoundColor,
    /// Decided by forfeit, not played over the board: not counted in runs.
    pub forfeit: bool,
    /// Part of a run of three or more games with the same color.
    pub in_long_run: bool,
    /// A checkers game in a chess + checkers tournament (marked "š").
    pub checkers: bool,
}

/// A player's colors in every paired round.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct ColorRow {
    pub player: TournamentPlayerId,
    pub cells: Vec<ColorCell>,
    /// Games with White / Black played over the board.
    pub whites: u16,
    pub blacks: u16,
    /// The longest run of one color over the board.
    pub longest_run: u16,
}

/// Colors of every player, by start number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct ColorHistory {
    /// Rounds paired so far (open ones included: their colors are already known).
    pub rounds: u16,
    pub rows: Vec<ColorRow>,
}

/// A run this long or longer is flagged.
pub const LONG_RUN: u16 = 3;

impl Tournament {
    /// Colors per player and round. Runs count only games played over the board:
    /// byes, annulled games and forfeits neither break nor extend them.
    pub fn color_history(&self) -> ColorHistory {
        let mut players: Vec<_> = self.players().iter().collect();
        players.sort_by_key(|p| (p.start_number.map(|n| n.get()), p.id.0));
        let rows = players.into_iter().map(|p| self.color_row(p.id)).collect();
        ColorHistory {
            rounds: u16::try_from(self.rounds().len()).unwrap_or(u16::MAX),
            rows,
        }
    }

    fn color_row(&self, player: TournamentPlayerId) -> ColorRow {
        let mut cells: Vec<ColorCell> = self
            .rounds()
            .iter()
            .map(|round| {
                let number = round.number();
                let cell = |color, forfeit| ColorCell {
                    round: number,
                    color,
                    forfeit,
                    in_long_run: false,
                    checkers: false,
                };
                if round.bye() == Some(player) {
                    return cell(RoundColor::Bye, false);
                }
                match round.absence_of(player) {
                    Some(AbsenceKind::HalfPointBye) => {
                        return cell(RoundColor::HalfPointBye, false);
                    }
                    Some(AbsenceKind::ZeroPointBye) => {
                        return cell(RoundColor::ZeroPointBye, false);
                    }
                    None => {}
                }
                let found = (1u16..)
                    .zip(round.games())
                    .find(|(_, g)| g.white == player || g.black == player);
                let Some((board, game)) = found else {
                    return cell(RoundColor::None, false);
                };
                if self.annulled_unplayed(number, game) {
                    return cell(RoundColor::None, false);
                }
                let forfeit = matches!(
                    round.result(board),
                    Some(
                        GameResult::WhiteForfeitWin
                            | GameResult::BlackForfeitWin
                            | GameResult::DoubleForfeit
                    )
                );
                let color = if game.white == player {
                    RoundColor::White
                } else {
                    RoundColor::Black
                };
                ColorCell {
                    checkers: self.is_marked_checkers(game),
                    ..cell(color, forfeit)
                }
            })
            .collect();

        // Runs over the games played over the board, in round order.
        let played: Vec<usize> = (0..cells.len())
            .filter(|&i| {
                let c = &cells[i];
                !c.forfeit && matches!(c.color, RoundColor::White | RoundColor::Black)
            })
            .collect();
        let mut longest_run = 0u16;
        let mut start = 0;
        while start < played.len() {
            let color = cells[played[start]].color;
            let mut end = start;
            while end + 1 < played.len() && cells[played[end + 1]].color == color {
                end += 1;
            }
            let length = u16::try_from(end - start + 1).unwrap_or(u16::MAX);
            longest_run = longest_run.max(length);
            if length >= LONG_RUN {
                for &i in &played[start..=end] {
                    cells[i].in_long_run = true;
                }
            }
            start = end + 1;
        }
        let count = |color| {
            let n = played.iter().filter(|&&i| cells[i].color == color).count();
            u16::try_from(n).unwrap_or(u16::MAX)
        };
        ColorRow {
            player,
            whites: count(RoundColor::White),
            blacks: count(RoundColor::Black),
            longest_run,
            cells,
        }
    }
}
