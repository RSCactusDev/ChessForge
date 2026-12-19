//! The look of printouts and PDFs, chosen in the print dialog.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// A printout template. The content is the same in each; only the look differs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "lowercase")]
pub enum PrintTemplate {
    /// Black on white, plain tables — the default.
    #[default]
    Classical,
    /// Soft colour accents and shaded rows.
    Modern,
    /// Rounded, pastel and friendly, with medals and a trophy (for children's events).
    Charming,
}

impl PrintTemplate {
    pub const ALL: [PrintTemplate; 3] = [
        PrintTemplate::Classical,
        PrintTemplate::Modern,
        PrintTemplate::Charming,
    ];

    /// The code used in settings.
    pub fn code(self) -> &'static str {
        match self {
            PrintTemplate::Classical => "classical",
            PrintTemplate::Modern => "modern",
            PrintTemplate::Charming => "charming",
        }
    }
}

impl fmt::Display for PrintTemplate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// The code isn't a known print template.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown print template code: {0}")]
pub struct UnknownPrintTemplate(pub String);

impl FromStr for PrintTemplate {
    type Err = UnknownPrintTemplate;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        PrintTemplate::ALL
            .into_iter()
            .find(|t| t.code() == s)
            .ok_or_else(|| UnknownPrintTemplate(s.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_classical_and_codes_round_trip() {
        assert_eq!(PrintTemplate::default(), PrintTemplate::Classical);
        for t in PrintTemplate::ALL {
            assert_eq!(t.code().parse::<PrintTemplate>(), Ok(t));
            assert_eq!(
                serde_json::to_string(&t).unwrap(),
                format!("\"{}\"", t.code())
            );
        }
        assert!("fancy".parse::<PrintTemplate>().is_err());
    }
}
