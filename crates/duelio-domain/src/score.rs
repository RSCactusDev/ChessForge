use std::iter::Sum;
use std::ops::{Add, AddAssign};

use serde::{Deserialize, Serialize};

/// A score in **half-points**: `Points::from_half_points(7)` is 3½ points.
///
/// Scores are never floats. Serialized as the half-point count (an integer).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(transparent)]
pub struct Points(u32);

impl Points {
    pub const ZERO: Points = Points(0);
    pub const HALF: Points = Points(1);
    pub const ONE: Points = Points(2);

    pub const fn from_half_points(half_points: u32) -> Self {
        Points(half_points)
    }

    pub const fn from_whole(points: u32) -> Self {
        Points(points * 2)
    }

    /// The score in half-points (e.g. 7 for 3½).
    pub const fn half_points(self) -> u32 {
        self.0
    }

    /// The whole-point part (e.g. 3 for 3½).
    pub const fn whole(self) -> u32 {
        self.0 / 2
    }

    /// Whether the score has a trailing ½.
    pub const fn has_half(self) -> bool {
        self.0 % 2 == 1
    }
}

impl Add for Points {
    type Output = Points;

    fn add(self, rhs: Points) -> Points {
        Points(self.0 + rhs.0)
    }
}

impl AddAssign for Points {
    fn add_assign(&mut self, rhs: Points) {
        self.0 += rhs.0;
    }
}

impl Sum for Points {
    fn sum<I: Iterator<Item = Points>>(iter: I) -> Points {
        iter.fold(Points::ZERO, Add::add)
    }
}

impl<'a> Sum<&'a Points> for Points {
    fn sum<I: Iterator<Item = &'a Points>>(iter: I) -> Points {
        iter.copied().sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(Points::ZERO.half_points(), 0);
        assert_eq!(Points::HALF.half_points(), 1);
        assert_eq!(Points::ONE.half_points(), 2);
        assert_eq!(Points::from_whole(3), Points::from_half_points(6));
    }

    #[test]
    fn whole_and_half_parts() {
        let p = Points::from_half_points(7); // 3½
        assert_eq!(p.whole(), 3);
        assert!(p.has_half());

        let p = Points::from_whole(4);
        assert_eq!(p.whole(), 4);
        assert!(!p.has_half());
    }

    #[test]
    fn sums() {
        let total: Points = [Points::ONE, Points::HALF, Points::ZERO, Points::ONE]
            .iter()
            .sum();
        assert_eq!(total, Points::from_half_points(5)); // 2½
    }

    #[test]
    fn serializes_as_half_points() {
        assert_eq!(
            serde_json::to_string(&Points::from_half_points(7)).unwrap(),
            "7"
        );
    }
}
