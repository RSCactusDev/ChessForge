use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// A language the app's UI and printouts can be shown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// Lithuanian — the default.
    #[default]
    Lt,
    /// English.
    En,
}

impl Language {
    /// All supported languages, default first.
    pub const ALL: [Language; 2] = [Language::Lt, Language::En];

    /// ISO 639-1 code, as used in settings and locale files.
    pub fn code(self) -> &'static str {
        match self {
            Language::Lt => "lt",
            Language::En => "en",
        }
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// The code isn't a supported language.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown language code: {0}")]
pub struct UnknownLanguage(pub String);

impl FromStr for Language {
    type Err = UnknownLanguage;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Language::ALL
            .into_iter()
            .find(|lang| lang.code() == s)
            .ok_or_else(|| UnknownLanguage(s.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_lithuanian() {
        assert_eq!(Language::default(), Language::Lt);
    }

    #[test]
    fn code_round_trips() {
        for lang in Language::ALL {
            assert_eq!(lang.code().parse::<Language>(), Ok(lang));
        }
    }

    #[test]
    fn rejects_unknown_codes() {
        assert_eq!(
            "de".parse::<Language>(),
            Err(UnknownLanguage("de".to_owned()))
        );
        assert!("LT".parse::<Language>().is_err());
        assert!("".parse::<Language>().is_err());
    }

    #[test]
    fn serializes_as_code() {
        assert_eq!(serde_json::to_string(&Language::En).unwrap(), "\"en\"");
        assert_eq!(
            serde_json::from_str::<Language>("\"lt\"").unwrap(),
            Language::Lt
        );
    }
}
