use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::Date;

/// A moment in UTC, as ISO 8601 text: `YYYY-MM-DDTHH:MM:SS[.fraction]Z`.
///
/// The domain never reads the clock: the caller passes timestamps in.
/// Kept as text so it round-trips exactly through storage.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "specta", specta(type = String))]
pub struct UtcTimestamp(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("invalid UTC timestamp (expected YYYY-MM-DDTHH:MM:SS[.fff]Z)")]
pub struct InvalidTimestamp;

impl UtcTimestamp {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for UtcTimestamp {
    type Err = InvalidTimestamp;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let rest = s.strip_suffix('Z').ok_or(InvalidTimestamp)?;
        let (date, time) = rest.split_once('T').ok_or(InvalidTimestamp)?;
        date.parse::<Date>().map_err(|_| InvalidTimestamp)?;

        let (hms, fraction) = match time.split_once('.') {
            Some((hms, fraction)) => (hms, Some(fraction)),
            None => (time, None),
        };
        if let Some(fraction) = fraction
            && (fraction.is_empty()
                || fraction.len() > 9
                || !fraction.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err(InvalidTimestamp);
        }

        let parts: Vec<&str> = hms.split(':').collect();
        let [h, m, sec] = parts.as_slice() else {
            return Err(InvalidTimestamp);
        };
        let field = |text: &str, max: u8| -> Result<(), InvalidTimestamp> {
            let ok = text.len() == 2
                && text.bytes().all(|b| b.is_ascii_digit())
                && text.parse::<u8>().is_ok_and(|v| v <= max);
            if ok { Ok(()) } else { Err(InvalidTimestamp) }
        };
        field(h, 23)?;
        field(m, 59)?;
        field(sec, 59)?;
        Ok(UtcTimestamp(s.to_owned()))
    }
}

impl fmt::Display for UtcTimestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for UtcTimestamp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for UtcTimestamp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_utc_iso_timestamps() {
        for s in [
            "2026-12-12T09:30:00Z",
            "2026-12-12T09:30:00.000Z",
            "2026-12-12T23:59:59.123456789Z",
        ] {
            assert_eq!(s.parse::<UtcTimestamp>().unwrap().as_str(), s);
        }
    }

    #[test]
    fn rejects_non_utc_or_malformed() {
        for s in [
            "2026-12-12T09:30:00",       // no Z: not explicitly UTC
            "2026-12-12T09:30:00+02:00", // local offset
            "2026-12-12 09:30:00Z",
            "2026-12-12T24:00:00Z",
            "2026-12-12T09:60:00Z",
            "2026-12-12T9:30:00Z",
            "2026-02-30T09:30:00Z",
            "2026-12-12T09:30:00.Z",
            "2026-12-12T09:30Z",
        ] {
            assert_eq!(s.parse::<UtcTimestamp>(), Err(InvalidTimestamp), "{s}");
        }
    }

    #[test]
    fn serde_round_trip() {
        let ts: UtcTimestamp = "2026-12-12T09:30:00.000Z".parse().unwrap();
        let json = serde_json::to_string(&ts).unwrap();
        assert_eq!(serde_json::from_str::<UtcTimestamp>(&json).unwrap(), ts);
        assert!(serde_json::from_str::<UtcTimestamp>("\"2026-12-12\"").is_err());
    }
}
