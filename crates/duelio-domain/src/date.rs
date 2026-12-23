use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A calendar date without time or time zone (e.g. a tournament's start date).
/// Serialized as `YYYY-MM-DD`. Display formatting is done by the frontend with `Intl`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "specta", specta(type = String))]
pub struct Date {
    // Field order matters: the derived Ord compares year, then month, then day.
    year: u16,
    month: u8,
    day: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("invalid date")]
pub struct InvalidDate;

impl Date {
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self, InvalidDate> {
        if !(1..=9999).contains(&year) || !(1..=12).contains(&month) {
            return Err(InvalidDate);
        }
        if day == 0 || day > days_in_month(year, month) {
            return Err(InvalidDate);
        }
        Ok(Date { year, month, day })
    }

    pub fn year(self) -> u16 {
        self.year
    }
    pub fn month(self) -> u8 {
        self.month
    }
    pub fn day(self) -> u8 {
        self.day
    }
}

fn is_leap_year(year: u16) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for Date {
    type Err = InvalidDate;

    /// Parses exactly `YYYY-MM-DD`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bytes = s.as_bytes();
        let well_formed = bytes.len() == 10
            && bytes[4] == b'-'
            && bytes[7] == b'-'
            && bytes
                .iter()
                .enumerate()
                .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit());
        if !well_formed {
            return Err(InvalidDate);
        }
        let year = s[0..4].parse().map_err(|_| InvalidDate)?;
        let month = s[5..7].parse().map_err(|_| InvalidDate)?;
        let day = s[8..10].parse().map_err(|_| InvalidDate)?;
        Date::new(year, month, day)
    }
}

impl Serialize for Date {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Date {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_days_per_month() {
        assert!(Date::new(2026, 4, 30).is_ok());
        assert_eq!(Date::new(2026, 4, 31), Err(InvalidDate));
        assert_eq!(Date::new(2026, 13, 1), Err(InvalidDate));
        assert_eq!(Date::new(2026, 1, 0), Err(InvalidDate));
    }

    #[test]
    fn leap_years() {
        assert!(Date::new(2028, 2, 29).is_ok());
        assert!(Date::new(2000, 2, 29).is_ok());
        assert_eq!(Date::new(2026, 2, 29), Err(InvalidDate));
        assert_eq!(Date::new(2100, 2, 29), Err(InvalidDate));
    }

    #[test]
    fn parses_and_formats_iso() {
        let date: Date = "2026-12-05".parse().unwrap();
        assert_eq!((date.year(), date.month(), date.day()), (2026, 12, 5));
        assert_eq!(date.to_string(), "2026-12-05");
    }

    #[test]
    fn rejects_malformed_strings() {
        for s in [
            "2026-2-05",
            "2026/12/05",
            "26-12-05",
            "2026-12-5",
            "2026-12-05T00:00",
            "+026-12-05",
        ] {
            assert_eq!(s.parse::<Date>(), Err(InvalidDate), "{s}");
        }
    }

    #[test]
    fn orders_chronologically() {
        let d = |s: &str| s.parse::<Date>().unwrap();
        assert!(d("2026-01-31") < d("2026-02-01"));
        assert!(d("2025-12-31") < d("2026-01-01"));
    }

    #[test]
    fn serde_round_trip() {
        let date = Date::new(2026, 12, 12).unwrap();
        let json = serde_json::to_string(&date).unwrap();
        assert_eq!(json, "\"2026-12-12\"");
        assert_eq!(serde_json::from_str::<Date>(&json).unwrap(), date);
        assert!(serde_json::from_str::<Date>("\"2026-02-30\"").is_err());
    }
}
