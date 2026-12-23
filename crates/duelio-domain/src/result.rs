use serde::{Deserialize, Serialize};

use crate::Points;

/// Which side of the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub fn opposite(self) -> Color {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

/// How a game ended, from one player's point of view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    Win,
    Draw,
    Loss,
}

/// The result of a game between two players.
///
/// A bye is not a game result: it's a player without an opponent in a round,
/// scored with the tournament's [`ByePoints`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum GameResult {
    /// `1-0`
    WhiteWin,
    /// `½-½`
    Draw,
    /// `0-1`
    BlackWin,
    /// `+/-` — Black didn't play; White wins by forfeit.
    WhiteForfeitWin,
    /// `-/+` — White didn't play; Black wins by forfeit.
    BlackForfeitWin,
    /// `-/-` — neither player played; both lose.
    DoubleForfeit,
}

impl GameResult {
    pub const ALL: [GameResult; 6] = [
        GameResult::WhiteWin,
        GameResult::Draw,
        GameResult::BlackWin,
        GameResult::WhiteForfeitWin,
        GameResult::BlackForfeitWin,
        GameResult::DoubleForfeit,
    ];

    /// Whether the game was actually played over the board (not a forfeit).
    pub fn is_played(self) -> bool {
        matches!(
            self,
            GameResult::WhiteWin | GameResult::Draw | GameResult::BlackWin
        )
    }

    /// The outcome for the player with `color`.
    pub fn outcome(self, color: Color) -> Outcome {
        match (self, color) {
            (GameResult::Draw, _) => Outcome::Draw,
            (GameResult::WhiteWin | GameResult::WhiteForfeitWin, Color::White)
            | (GameResult::BlackWin | GameResult::BlackForfeitWin, Color::Black) => Outcome::Win,
            // Everything else, including -/- for both sides, is a loss.
            _ => Outcome::Loss,
        }
    }

    /// Points scored by the player with `color` (classic 1 / ½ / 0 scoring).
    pub fn points(self, color: Color) -> Points {
        match self.outcome(color) {
            Outcome::Win => Points::ONE,
            Outcome::Draw => Points::HALF,
            Outcome::Loss => Points::ZERO,
        }
    }

    /// Standard notation: `1-0`, `½-½`, `0-1`, `+/-`, `-/+`, `-/-`.
    pub fn notation(self) -> &'static str {
        match self {
            GameResult::WhiteWin => "1-0",
            GameResult::Draw => "½-½",
            GameResult::BlackWin => "0-1",
            GameResult::WhiteForfeitWin => "+/-",
            GameResult::BlackForfeitWin => "-/+",
            GameResult::DoubleForfeit => "-/-",
        }
    }

    /// The same game seen with colors reversed (e.g. `1-0` ↔ `0-1`).
    pub fn swapped(self) -> GameResult {
        match self {
            GameResult::WhiteWin => GameResult::BlackWin,
            GameResult::BlackWin => GameResult::WhiteWin,
            GameResult::WhiteForfeitWin => GameResult::BlackForfeitWin,
            GameResult::BlackForfeitWin => GameResult::WhiteForfeitWin,
            GameResult::Draw => GameResult::Draw,
            GameResult::DoubleForfeit => GameResult::DoubleForfeit,
        }
    }
}

/// Points a player gets for a bye (sitting out a round when the player count is odd).
/// Set per tournament.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum ByePoints {
    #[default]
    Zero,
    Half,
    One,
}

impl ByePoints {
    pub fn points(self) -> Points {
        match self {
            ByePoints::Zero => Points::ZERO,
            ByePoints::Half => Points::HALF,
            ByePoints::One => Points::ONE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn half_points(result: GameResult) -> (u32, u32) {
        (
            result.points(Color::White).half_points(),
            result.points(Color::Black).half_points(),
        )
    }

    #[test]
    fn points_per_result() {
        assert_eq!(half_points(GameResult::WhiteWin), (2, 0));
        assert_eq!(half_points(GameResult::Draw), (1, 1));
        assert_eq!(half_points(GameResult::BlackWin), (0, 2));
        assert_eq!(half_points(GameResult::WhiteForfeitWin), (2, 0));
        assert_eq!(half_points(GameResult::BlackForfeitWin), (0, 2));
        assert_eq!(half_points(GameResult::DoubleForfeit), (0, 0));
    }

    #[test]
    fn only_over_the_board_results_are_played() {
        let played: Vec<_> = GameResult::ALL
            .into_iter()
            .filter(|r| r.is_played())
            .collect();
        assert_eq!(
            played,
            [GameResult::WhiteWin, GameResult::Draw, GameResult::BlackWin]
        );
    }

    #[test]
    fn double_forfeit_is_a_loss_for_both() {
        assert_eq!(
            GameResult::DoubleForfeit.outcome(Color::White),
            Outcome::Loss
        );
        assert_eq!(
            GameResult::DoubleForfeit.outcome(Color::Black),
            Outcome::Loss
        );
    }

    #[test]
    fn notation() {
        let all: Vec<_> = GameResult::ALL.iter().map(|r| r.notation()).collect();
        assert_eq!(all, ["1-0", "½-½", "0-1", "+/-", "-/+", "-/-"]);
    }

    #[test]
    fn bye_points() {
        assert_eq!(ByePoints::default(), ByePoints::Zero);
        assert_eq!(ByePoints::Zero.points(), Points::ZERO);
        assert_eq!(ByePoints::Half.points(), Points::HALF);
        assert_eq!(ByePoints::One.points(), Points::ONE);
    }

    #[test]
    fn serializes_as_camel_case_codes() {
        assert_eq!(
            serde_json::to_string(&GameResult::WhiteForfeitWin).unwrap(),
            "\"whiteForfeitWin\""
        );
    }

    fn any_result() -> impl Strategy<Value = GameResult> {
        proptest::sample::select(GameResult::ALL.to_vec())
    }

    proptest! {
        /// A game hands out 1 point in total, except -/- which hands out none.
        #[test]
        fn a_game_hands_out_one_point_or_none(result in any_result()) {
            let total = result.points(Color::White) + result.points(Color::Black);
            let expected = if result == GameResult::DoubleForfeit { Points::ZERO } else { Points::ONE };
            prop_assert_eq!(total, expected);
        }

        /// Swapping colors swaps the points, and swapping twice gives the original.
        #[test]
        fn swapping_colors_swaps_points(result in any_result()) {
            let swapped = result.swapped();
            prop_assert_eq!(swapped.points(Color::White), result.points(Color::Black));
            prop_assert_eq!(swapped.points(Color::Black), result.points(Color::White));
            prop_assert_eq!(swapped.swapped(), result);
            prop_assert_eq!(swapped.is_played(), result.is_played());
        }
    }
}
