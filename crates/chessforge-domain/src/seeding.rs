//! Assigning start numbers: by rating, by random draw, or entered by the arbiter.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use crate::collation::compare_lt;
use crate::{Rating, SeededPlayer, TimeControl, TournamentPlayer, TournamentPlayerId};

/// How start numbers were assigned. Kept with the tournament so the draw can be checked later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase", tag = "method")]
pub enum Seeding {
    /// Highest rating first.
    ByRating,
    /// Drawn by the app. The same seed and the same players always give the same draw.
    Random { seed: u32 },
    /// Entered by the arbiter (e.g. after drawing lots at the venue).
    Manual,
}

/// What the arbiter asked for.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase", tag = "method")]
pub enum SeedingRequest {
    ByRating,
    /// The seed comes from the caller: the domain has no randomness of its own.
    Random {
        seed: u32,
    },
    Manual {
        numbers: Vec<SeededPlayer>,
    },
}

/// Players ordered for start numbers by rating: highest rating first, unrated last.
/// Equal ratings are ordered by surname, then first name (Lithuanian alphabetical
/// order), then by entry ID so the order is always the same.
pub fn order_by_rating(
    players: &[TournamentPlayer],
    time_control: TimeControl,
) -> Vec<TournamentPlayerId> {
    order_by(players, |p| p.ratings.for_time_control(time_control))
}

/// [`order_by_rating`] with the rating each player is seeded by given by `rating`
/// (e.g. the local checkers rating).
pub(crate) fn order_by(
    players: &[TournamentPlayer],
    rating: impl Fn(&TournamentPlayer) -> Option<Rating>,
) -> Vec<TournamentPlayerId> {
    let mut sorted: Vec<&TournamentPlayer> = players.iter().collect();
    sorted.sort_by(|a, b| {
        compare_ratings_desc(rating(a), rating(b))
            .then_with(|| compare_lt(&a.surname, &b.surname))
            .then_with(|| compare_lt(&a.first_name, &b.first_name))
            .then_with(|| a.id.cmp(&b.id))
    });
    sorted.into_iter().map(|p| p.id).collect()
}

fn compare_ratings_desc(a: Option<Rating>, b: Option<Rating>) -> Ordering {
    match (a, b) {
        (Some(a), Some(b)) => b.cmp(&a),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

/// Players in a random order drawn from `seed`.
///
/// Reproducible: players are first sorted by entry ID, then shuffled (Fisher–Yates)
/// with a SplitMix64 generator started from `seed`.
pub fn order_randomly(players: &[TournamentPlayer], seed: u32) -> Vec<TournamentPlayerId> {
    let mut ids: Vec<TournamentPlayerId> = players.iter().map(|p| p.id).collect();
    ids.sort_unstable();
    let mut rng = SplitMix64(u64::from(seed));
    for i in (1..ids.len()).rev() {
        let j = rng.below(i as u64 + 1) as usize;
        ids.swap(i, j);
    }
    ids
}

/// SplitMix64 (Steele, Lea & Flood, 2014). Small, fast and fully deterministic.
struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..bound` without modulo bias (rejection sampling).
    fn below(&mut self, bound: u64) -> u64 {
        let zone = u64::MAX - (u64::MAX % bound);
        loop {
            let x = self.next();
            if x < zone {
                return x % bound;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PlayerId, Ratings};
    use proptest::prelude::*;

    fn tp(id: i64, surname: &str, first_name: &str, standard: Option<u16>) -> TournamentPlayer {
        TournamentPlayer {
            id: TournamentPlayerId(id),
            player_id: PlayerId(id),
            surname: surname.into(),
            first_name: first_name.into(),
            fide_id: None,
            ratings: Ratings {
                standard: standard.map(|r| Rating::new(r).unwrap()),
                rapid: None,
                blitz: None,
            },
            title: None,
            city: None,
            club: None,
            birth_year: None,
            sex: None,
            start_number: None,
            k_factor: None,
        }
    }

    fn ids(ids: &[i64]) -> Vec<TournamentPlayerId> {
        ids.iter().map(|&i| TournamentPlayerId(i)).collect()
    }

    #[test]
    fn by_rating_highest_first_unrated_last() {
        let players = [
            tp(1, "Adomaitis", "Jonas", None),
            tp(2, "Butkus", "Petras", Some(1900)),
            tp(3, "Čepas", "Ona", Some(2200)),
            tp(4, "Dagys", "Rūta", Some(1500)),
        ];
        assert_eq!(
            order_by_rating(&players, TimeControl::Standard),
            ids(&[3, 2, 4, 1])
        );
    }

    #[test]
    fn by_rating_ties_use_lithuanian_alphabetical_order() {
        // Šimkus sorts after Sabonis and Szulc (š is a separate letter after s).
        // Yla sorts with the i-words (y is a variant of i), so before Ilgūnas ("la" < "lg").
        // Same order as Intl.Collator('lt').
        let players = [
            tp(1, "Šimkus", "Jonas", Some(1800)),
            tp(2, "Szulc", "Adam", Some(1800)),
            tp(3, "Sabonis", "Arvydas", Some(1800)),
            tp(4, "Yla", "Ona", None),
            tp(5, "Jankus", "Ona", None),
            tp(6, "Ilgūnas", "Ona", None),
        ];
        assert_eq!(
            order_by_rating(&players, TimeControl::Standard),
            ids(&[3, 2, 1, 4, 6, 5])
        );
    }

    #[test]
    fn by_rating_equal_names_use_first_name_then_id() {
        let players = [
            tp(9, "Kazlauskas", "Tomas", None),
            tp(2, "Kazlauskas", "Tomas", None),
            tp(5, "Kazlauskas", "Andrius", None),
        ];
        assert_eq!(
            order_by_rating(&players, TimeControl::Standard),
            ids(&[5, 2, 9])
        );
    }

    #[test]
    fn by_rating_uses_tournament_time_control() {
        let mut rapid_star = tp(1, "A", "A", Some(1500));
        rapid_star.ratings.rapid = Some(Rating::new(2400).unwrap());
        let players = [rapid_star, tp(2, "B", "B", Some(2000))];
        assert_eq!(
            order_by_rating(&players, TimeControl::Standard),
            ids(&[2, 1])
        );
        assert_eq!(order_by_rating(&players, TimeControl::Rapid), ids(&[1, 2]));
    }

    /// Pins the generator: if this changes, old draws can no longer be reproduced.
    /// Expected values computed by an independent Python implementation.
    #[test]
    fn random_draw_is_stable_for_a_seed() {
        let players: Vec<_> = (1..=8).map(|i| tp(i, "X", "Y", None)).collect();
        assert_eq!(order_randomly(&players, 0), ids(&[3, 6, 1, 4, 5, 7, 2, 8]));
        assert_eq!(
            order_randomly(&players, 2026),
            ids(&[8, 6, 1, 5, 2, 7, 3, 4])
        );
    }

    #[test]
    fn splitmix64_reference_values() {
        // First outputs for seed 1234567 from the reference implementation.
        let mut rng = SplitMix64(1_234_567);
        assert_eq!(rng.next(), 6_457_827_717_110_365_317);
        assert_eq!(rng.next(), 3_203_168_211_198_807_973);
        assert_eq!(rng.next(), 9_817_491_932_198_370_423);
    }

    proptest! {
        /// A draw uses every player exactly once, whatever the input order.
        #[test]
        fn random_draw_is_a_permutation(n in 0usize..40, seed: u32) {
            let players: Vec<_> = (0..n as i64).map(|i| tp(i * 7 + 3, "X", "Y", None)).collect();
            let mut drawn = order_randomly(&players, seed);

            let mut reversed = players.clone();
            reversed.reverse();
            prop_assert_eq!(&order_randomly(&reversed, seed), &drawn);

            drawn.sort_unstable();
            let mut expected: Vec<_> = players.iter().map(|p| p.id).collect();
            expected.sort_unstable();
            prop_assert_eq!(drawn, expected);
        }
    }
}
