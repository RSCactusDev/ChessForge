//! Chess960 (Fischer random) starting positions, numbered 0–959 as in the FIDE
//! Laws' usual numbering (Scharnagl): 518 is the ordinary chess position.

use serde::{Deserialize, Serialize};

/// A Chess960 starting position's number, 0–959.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(try_from = "u16", into = "u16")]
#[cfg_attr(feature = "specta", specta(transparent))]
pub struct StartPosition(u16);

/// A Chess960 position number above 959.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a Chess960 position number is 0 to 959")]
pub struct InvalidStartPosition;

/// A piece on the back rank.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum BackRankPiece {
    King,
    Queen,
    Rook,
    Bishop,
    Knight,
}

/// A starting position as shown on a board.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct StartPositionBoard {
    pub number: StartPosition,
    /// The pieces from the a-file to the h-file, the same for White and Black.
    pub back_rank: Vec<BackRankPiece>,
}

/// How a Chess960 tournament chooses its starting positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Chess960Settings {
    /// The one position of every round; `None`: a new one is drawn for each round.
    pub same_position: Option<StartPosition>,
}

/// The two knights' places among the five squares left after bishops and queen.
const KNIGHTS: [(usize, usize); 10] = [
    (0, 1),
    (0, 2),
    (0, 3),
    (0, 4),
    (1, 2),
    (1, 3),
    (1, 4),
    (2, 3),
    (2, 4),
    (3, 4),
];

impl StartPosition {
    pub const MAX: u16 = 959;

    pub fn new(number: u16) -> Result<Self, InvalidStartPosition> {
        if number <= Self::MAX {
            Ok(StartPosition(number))
        } else {
            Err(InvalidStartPosition)
        }
    }

    pub fn get(self) -> u16 {
        self.0
    }

    /// The pieces from the a-file to the h-file.
    pub fn back_rank(self) -> [BackRankPiece; 8] {
        use BackRankPiece::{Bishop, King, Knight, Queen, Rook};
        let n = usize::from(self.0);
        let light_bishop = 2 * (n % 4) + 1; // b, d, f, h
        let dark_bishop = 2 * (n / 4 % 4); // a, c, e, g
        let mut free: Vec<usize> = (0..8)
            .filter(|&file| file != light_bishop && file != dark_bishop)
            .collect();
        let queen = free.remove(n / 16 % 6);
        let (first, second) = KNIGHTS[n / 96 % 10];
        let knights = [free[first], free[second]];
        free.retain(|file| !knights.contains(file));

        // What's left, in order: rook, king, rook.
        let mut rank = [Rook; 8];
        rank[light_bishop] = Bishop;
        rank[dark_bishop] = Bishop;
        rank[queen] = Queen;
        for knight in knights {
            rank[knight] = Knight;
        }
        rank[free[1]] = King;
        rank
    }

    pub fn board(self) -> StartPositionBoard {
        StartPositionBoard {
            number: self,
            back_rank: self.back_rank().to_vec(),
        }
    }
}

impl TryFrom<u16> for StartPosition {
    type Error = InvalidStartPosition;
    fn try_from(number: u16) -> Result<Self, Self::Error> {
        StartPosition::new(number)
    }
}

impl From<StartPosition> for u16 {
    fn from(position: StartPosition) -> u16 {
        position.0
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn letters(number: u16) -> String {
        StartPosition::new(number)
            .unwrap()
            .back_rank()
            .iter()
            .map(|p| match p {
                BackRankPiece::King => 'K',
                BackRankPiece::Queen => 'Q',
                BackRankPiece::Rook => 'R',
                BackRankPiece::Bishop => 'B',
                BackRankPiece::Knight => 'N',
            })
            .collect()
    }

    #[test]
    fn known_numbers() {
        assert_eq!(letters(518), "RNBQKBNR"); // ordinary chess
        assert_eq!(letters(0), "BBQNNRKR");
        assert_eq!(letters(959), "RKRNNQBB");
        assert_eq!(StartPosition::new(960), Err(InvalidStartPosition));
    }

    #[test]
    fn all_960_are_different_and_legal() {
        let all: HashSet<String> = (0..=StartPosition::MAX).map(letters).collect();
        assert_eq!(all.len(), 960);
        for rank in all {
            let files =
                |piece| -> Vec<usize> { rank.match_indices(piece).map(|(i, _)| i).collect() };
            let (bishops, rooks, king) = (files('B'), files('R'), files('K'));
            assert_eq!((bishops.len(), rooks.len(), king.len()), (2, 2, 1));
            assert_eq!((files('N').len(), files('Q').len()), (2, 1));
            assert_ne!(
                bishops[0] % 2,
                bishops[1] % 2,
                "bishops on both colors: {rank}"
            );
            assert!(
                rooks[0] < king[0] && king[0] < rooks[1],
                "king between: {rank}"
            );
        }
    }
}
