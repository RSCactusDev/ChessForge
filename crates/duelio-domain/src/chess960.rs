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
    pub castling: CastlingMoves,
}

/// Both ways to castle from a starting position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct CastlingMoves {
    /// O-O, with the rook on the king's h-file side: king to g, rook to f.
    pub short: Castling,
    /// O-O-O, with the rook on the king's a-file side: king to c, rook to d.
    pub long: Castling,
}

/// Where the king and rook go when castling, as files 0 (a) to 7 (h). They may already
/// stand on their final squares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Castling {
    pub king_from: u8,
    pub king_to: u8,
    pub rook_from: u8,
    pub rook_to: u8,
    /// Files whose squares must have no other piece: every square the king or the rook
    /// crosses or lands on.
    pub must_be_empty: Vec<u8>,
}

impl Castling {
    fn new(king_from: u8, king_to: u8, rook_from: u8, rook_to: u8) -> Self {
        let on_path = |file: u8, a: u8, b: u8| (a.min(b)..=a.max(b)).contains(&file);
        Castling {
            king_from,
            king_to,
            rook_from,
            rook_to,
            must_be_empty: (0..8)
                .filter(|&f| f != king_from && f != rook_from)
                .filter(|&f| on_path(f, king_from, king_to) || on_path(f, rook_from, rook_to))
                .collect(),
        }
    }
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
            castling: self.castling(),
        }
    }

    pub fn castling(self) -> CastlingMoves {
        const C: u8 = 2;
        const D: u8 = 3;
        const F: u8 = 5;
        const G: u8 = 6;
        // The king always starts between the rooks.
        let (mut king, mut left_rook, mut right_rook) = (0, None, 0);
        for (file, piece) in (0u8..).zip(self.back_rank()) {
            match piece {
                BackRankPiece::King => king = file,
                BackRankPiece::Rook if left_rook.is_none() => left_rook = Some(file),
                BackRankPiece::Rook => right_rook = file,
                _ => {}
            }
        }
        CastlingMoves {
            short: Castling::new(king, G, right_rook, F),
            long: Castling::new(king, C, left_rook.unwrap_or(0), D),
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

    /// "e1g1 h1f1, empty f g": the king's move, the rook's, and the files to clear.
    fn castles(c: &Castling) -> String {
        let file = |f: u8| char::from(b'a' + f);
        let empty: String = c.must_be_empty.iter().map(|&f| file(f)).collect();
        format!(
            "K{}{} R{}{} [{empty}]",
            file(c.king_from),
            file(c.king_to),
            file(c.rook_from),
            file(c.rook_to)
        )
    }

    #[test]
    fn castling_from_known_positions() {
        let both = |number| {
            let moves = StartPosition::new(number).unwrap().castling();
            (castles(&moves.short), castles(&moves.long))
        };
        // Ordinary chess.
        assert_eq!(
            both(518),
            ("Keg Rhf [fg]".to_owned(), "Kec Rad [bcd]".to_owned())
        );
        // BBQNNRKR: the king already stands on g1; the rook on f1 crosses to d1.
        assert_eq!(
            both(0),
            ("Kgg Rhf [f]".to_owned(), "Kgc Rfd [cde]".to_owned())
        );
        // RKRNNQBB: for O-O-O the other rook stands on c1, where the king goes.
        assert_eq!(
            both(959),
            ("Kbg Rcf [defg]".to_owned(), "Kbc Rad [cd]".to_owned())
        );
    }

    #[test]
    fn castling_is_consistent_in_all_960() {
        for number in 0..=StartPosition::MAX {
            let position = StartPosition::new(number).unwrap();
            let rank = position.back_rank();
            let moves = position.castling();
            for (c, king_to, rook_to) in [(&moves.short, 6, 5), (&moves.long, 2, 3)] {
                assert_eq!((c.king_to, c.rook_to), (king_to, rook_to));
                assert_eq!(rank[usize::from(c.king_from)], BackRankPiece::King);
                assert_eq!(rank[usize::from(c.rook_from)], BackRankPiece::Rook);
                // The final squares are the pieces' own or must be empty, and so is
                // everything between the king and the rook.
                let (low, high) = (
                    c.king_from.min(c.rook_from).min(king_to).min(rook_to),
                    c.king_from.max(c.rook_from).max(king_to).max(rook_to),
                );
                let own = [c.king_from, c.rook_from];
                for file in [king_to, rook_to] {
                    assert!(own.contains(&file) || c.must_be_empty.contains(&file));
                }
                let between = c.king_from.min(c.rook_from) + 1..c.king_from.max(c.rook_from);
                assert!(between.into_iter().all(|f| c.must_be_empty.contains(&f)));
                assert!(
                    c.must_be_empty
                        .iter()
                        .all(|f| !own.contains(f) && (low..=high).contains(f))
                );
            }
            assert!(moves.short.rook_from > moves.short.king_from);
            assert!(moves.long.rook_from < moves.long.king_from);
        }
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
