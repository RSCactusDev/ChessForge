//! The color that marks what is selected (chosen results, games, tabs), set in
//! Settings.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// The color of selected buttons, closed rounds and similar marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum HighlightColor {
    /// The default.
    #[default]
    Green,
    Blue,
    /// Black in the light theme, near-white in the dark one (black would not show).
    Black,
}

impl HighlightColor {
    pub const ALL: [HighlightColor; 3] = [
        HighlightColor::Green,
        HighlightColor::Blue,
        HighlightColor::Black,
    ];

    /// The code used in settings.
    pub fn code(self) -> &'static str {
        match self {
            HighlightColor::Green => "green",
            HighlightColor::Blue => "blue",
            HighlightColor::Black => "black",
        }
    }
}

impl fmt::Display for HighlightColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// The code isn't a known highlight color.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown highlight color code: {0}")]
pub struct UnknownHighlightColor(pub String);

impl FromStr for HighlightColor {
    type Err = UnknownHighlightColor;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        HighlightColor::ALL
            .into_iter()
            .find(|c| c.code() == s)
            .ok_or_else(|| UnknownHighlightColor(s.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip_and_unknown_ones_are_refused() {
        for color in HighlightColor::ALL {
            assert_eq!(color.code().parse::<HighlightColor>(), Ok(color));
        }
        assert_eq!(HighlightColor::default(), HighlightColor::Green);
        assert!("pink".parse::<HighlightColor>().is_err());
    }
}
