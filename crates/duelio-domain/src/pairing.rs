//! Types shared by the domain and the pairing crate.

use serde::{Deserialize, Serialize};

use crate::TournamentPlayerId;

/// A player's start number (1-based). In round-robin it picks their row in the Berger table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(transparent)]
pub struct StartNumber(u16);

impl StartNumber {
    /// `None` for 0.
    pub fn new(number: u16) -> Option<Self> {
        (number >= 1).then_some(StartNumber(number))
    }

    pub fn get(self) -> u16 {
        self.0
    }
}

/// A player with their start number, as input to pairing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct SeededPlayer {
    pub id: TournamentPlayerId,
    pub start_number: StartNumber,
}

/// One game in a round's pairings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct BoardPairing {
    pub white: TournamentPlayerId,
    pub black: TournamentPlayerId,
}

/// The pairings for one round. Board 1 is `games[0]`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct RoundPairings {
    pub games: Vec<BoardPairing>,
    /// The player sitting out this round (odd number of players).
    pub bye: Option<TournamentPlayerId>,
}

/// Checks that start numbers are exactly 1..=n, each used once.
pub fn is_start_number_permutation(numbers: impl IntoIterator<Item = StartNumber>) -> bool {
    let mut numbers: Vec<u16> = numbers.into_iter().map(StartNumber::get).collect();
    numbers.sort_unstable();
    numbers
        .iter()
        .zip(1u16..)
        .all(|(&n, expected)| n == expected)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sn(numbers: &[u16]) -> Vec<StartNumber> {
        numbers
            .iter()
            .map(|&n| StartNumber::new(n).unwrap())
            .collect()
    }

    #[test]
    fn zero_is_not_a_start_number() {
        assert_eq!(StartNumber::new(0), None);
        assert_eq!(StartNumber::new(1).map(StartNumber::get), Some(1));
    }

    #[test]
    fn permutation_check() {
        assert!(is_start_number_permutation(sn(&[3, 1, 2])));
        assert!(is_start_number_permutation(sn(&[])));
        assert!(!is_start_number_permutation(sn(&[1, 2, 2])));
        assert!(!is_start_number_permutation(sn(&[1, 2, 4])));
        assert!(!is_start_number_permutation(sn(&[2, 3])));
    }
}
