use serde::{Deserialize, Serialize};

/// ID of a player in the shared player database. Assigned by storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(transparent)]
pub struct PlayerId(
    // Exported to TypeScript as `number`: SQLite row IDs stay far below 2^53.
    #[cfg_attr(feature = "specta", specta(type = u32))] pub i64,
);

/// FIDE ID: a positive number of at most 9 digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(transparent)]
pub struct FideId(u32);

impl FideId {
    pub const MAX: u32 = 999_999_999;

    pub fn new(id: u32) -> Result<Self, PlayerError> {
        if (1..=Self::MAX).contains(&id) {
            Ok(FideId(id))
        } else {
            Err(PlayerError::InvalidFideId)
        }
    }

    pub fn get(self) -> u32 {
        self.0
    }
}

/// An Elo rating.
///
/// The accepted range (1–3500) is only a guard against typing mistakes,
/// not a FIDE rule such as the rating floor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(transparent)]
pub struct Rating(u16);

impl Rating {
    pub const MIN: u16 = 1;
    pub const MAX: u16 = 3500;

    /// `value` limited to 1–3500.
    pub(crate) fn clamped(value: i32) -> Self {
        let clamped = value.clamp(i32::from(Self::MIN), i32::from(Self::MAX));
        Rating(u16::try_from(clamped).unwrap_or(Self::MIN))
    }

    pub fn new(rating: u16) -> Result<Self, PlayerError> {
        if (Self::MIN..=Self::MAX).contains(&rating) {
            Ok(Rating(rating))
        } else {
            Err(PlayerError::InvalidRating)
        }
    }

    pub fn get(self) -> u16 {
        self.0
    }
}

/// A player's FIDE ratings. `None` = unrated in that time control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Ratings {
    pub standard: Option<Rating>,
    pub rapid: Option<Rating>,
    pub blitz: Option<Rating>,
}

/// FIDE titles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Title {
    GM,
    IM,
    FM,
    CM,
    WGM,
    WIM,
    WFM,
    WCM,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum Sex {
    Male,
    Female,
}

/// Unvalidated player details, as entered in a form.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct PlayerInput {
    pub surname: String,
    pub first_name: String,
    pub fide_id: Option<u32>,
    pub standard_rating: Option<u16>,
    pub rapid_rating: Option<u16>,
    pub blitz_rating: Option<u16>,
    pub title: Option<Title>,
    pub city: Option<String>,
    pub club: Option<String>,
    pub birth_year: Option<u16>,
    pub sex: Option<Sex>,
}

/// Validated player details. Only constructed through [`PlayerDetails::new`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct PlayerDetails {
    surname: String,
    first_name: String,
    fide_id: Option<FideId>,
    ratings: Ratings,
    title: Option<Title>,
    city: Option<String>,
    club: Option<String>,
    birth_year: Option<u16>,
    sex: Option<Sex>,
}

impl PlayerDetails {
    /// Longest accepted name part, city or club name, in characters.
    pub const MAX_TEXT_LEN: usize = 100;
    /// Accepted birth years. A guard against typing mistakes only.
    pub const BIRTH_YEARS: std::ops::RangeInclusive<u16> = 1900..=2100;

    /// Validates the input. Names are trimmed at both ends but otherwise kept exactly
    /// as entered (full Unicode, never transliterated). An empty city or club becomes `None`.
    pub fn new(input: PlayerInput) -> Result<Self, PlayerError> {
        let surname = required_text(&input.surname, PlayerError::SurnameEmpty)?;
        let first_name = required_text(&input.first_name, PlayerError::FirstNameEmpty)?;
        let optional = |text: Option<&str>| match text.map(str::trim) {
            None | Some("") => Ok(None),
            Some(text) => bounded_text(text).map(Some),
        };
        let city = optional(input.city.as_deref())?;
        let club = optional(input.club.as_deref())?;
        let rating = |r: Option<u16>| r.map(Rating::new).transpose();
        if let Some(year) = input.birth_year
            && !Self::BIRTH_YEARS.contains(&year)
        {
            return Err(PlayerError::InvalidBirthYear);
        }

        Ok(PlayerDetails {
            surname,
            first_name,
            fide_id: input.fide_id.map(FideId::new).transpose()?,
            ratings: Ratings {
                standard: rating(input.standard_rating)?,
                rapid: rating(input.rapid_rating)?,
                blitz: rating(input.blitz_rating)?,
            },
            title: input.title,
            city,
            club,
            birth_year: input.birth_year,
            sex: input.sex,
        })
    }

    pub fn surname(&self) -> &str {
        &self.surname
    }
    pub fn first_name(&self) -> &str {
        &self.first_name
    }
    pub fn fide_id(&self) -> Option<FideId> {
        self.fide_id
    }
    pub fn ratings(&self) -> Ratings {
        self.ratings
    }

    /// The same details with other ratings (e.g. from the FIDE list).
    pub fn with_ratings(mut self, ratings: Ratings) -> Self {
        self.ratings = ratings;
        self
    }
    pub fn title(&self) -> Option<Title> {
        self.title
    }
    pub fn city(&self) -> Option<&str> {
        self.city.as_deref()
    }
    pub fn club(&self) -> Option<&str> {
        self.club.as_deref()
    }
    pub fn birth_year(&self) -> Option<u16> {
        self.birth_year
    }
    pub fn sex(&self) -> Option<Sex> {
        self.sex
    }
}

/// A player in the shared player database.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub id: PlayerId,
    pub details: PlayerDetails,
}

/// Why player details were rejected. Sent to the frontend as a code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, thiserror::Error)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum PlayerError {
    #[error("surname is empty")]
    SurnameEmpty,
    #[error("first name is empty")]
    FirstNameEmpty,
    #[error("text is longer than {} characters", PlayerDetails::MAX_TEXT_LEN)]
    TextTooLong,
    #[error("FIDE ID must be 1–{}", FideId::MAX)]
    InvalidFideId,
    #[error("rating must be {}–{}", Rating::MIN, Rating::MAX)]
    InvalidRating,
    #[error("birth year is out of range")]
    InvalidBirthYear,
}

fn required_text(text: &str, if_empty: PlayerError) -> Result<String, PlayerError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(if_empty);
    }
    bounded_text(text)
}

fn bounded_text(text: &str) -> Result<String, PlayerError> {
    if text.chars().count() > PlayerDetails::MAX_TEXT_LEN {
        return Err(PlayerError::TextTooLong);
    }
    Ok(text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> PlayerInput {
        PlayerInput {
            surname: "Žukauskaitė".into(),
            first_name: "Ūla".into(),
            ..Default::default()
        }
    }

    #[test]
    fn keeps_lithuanian_names_exactly() {
        let details = PlayerDetails::new(PlayerInput {
            surname: "  Šilėnas-Ąžuolaitis ".into(),
            first_name: "Česlovas  Jonas".into(),
            ..input()
        })
        .unwrap();
        assert_eq!(details.surname(), "Šilėnas-Ąžuolaitis");
        // Only the ends are trimmed; inner spacing stays as entered.
        assert_eq!(details.first_name(), "Česlovas  Jonas");
    }

    #[test]
    fn requires_both_names() {
        let err = |i| PlayerDetails::new(i).unwrap_err();
        assert_eq!(
            err(PlayerInput {
                surname: "   ".into(),
                ..input()
            }),
            PlayerError::SurnameEmpty
        );
        assert_eq!(
            err(PlayerInput {
                first_name: String::new(),
                ..input()
            }),
            PlayerError::FirstNameEmpty
        );
    }

    #[test]
    fn name_length_counts_characters_not_bytes() {
        // 100 two-byte characters is fine; 101 is too long.
        let ok = PlayerDetails::new(PlayerInput {
            surname: "ž".repeat(100),
            ..input()
        });
        assert!(ok.is_ok());
        let too_long = PlayerDetails::new(PlayerInput {
            surname: "ž".repeat(101),
            ..input()
        });
        assert_eq!(too_long.unwrap_err(), PlayerError::TextTooLong);
    }

    #[test]
    fn empty_city_and_club_become_none() {
        let details = PlayerDetails::new(PlayerInput {
            city: Some("   ".into()),
            club: Some("".into()),
            ..input()
        })
        .unwrap();
        assert_eq!((details.city(), details.club()), (None, None));

        let details = PlayerDetails::new(PlayerInput {
            city: Some(" Vilnius ".into()),
            club: Some(" ŠK Vilnius ".into()),
            ..input()
        })
        .unwrap();
        assert_eq!(details.city(), Some("Vilnius"));
        assert_eq!(details.club(), Some("ŠK Vilnius"));
    }

    #[test]
    fn too_long_club_is_refused() {
        let err = PlayerDetails::new(PlayerInput {
            club: Some("k".repeat(PlayerDetails::MAX_TEXT_LEN + 1)),
            ..input()
        })
        .unwrap_err();
        assert_eq!(err, PlayerError::TextTooLong);
    }

    #[test]
    fn validates_numbers() {
        let err = |i| PlayerDetails::new(i).unwrap_err();
        assert_eq!(
            err(PlayerInput {
                fide_id: Some(0),
                ..input()
            }),
            PlayerError::InvalidFideId
        );
        assert_eq!(
            err(PlayerInput {
                fide_id: Some(1_000_000_000),
                ..input()
            }),
            PlayerError::InvalidFideId
        );
        assert_eq!(
            err(PlayerInput {
                rapid_rating: Some(0),
                ..input()
            }),
            PlayerError::InvalidRating
        );
        assert_eq!(
            err(PlayerInput {
                blitz_rating: Some(3501),
                ..input()
            }),
            PlayerError::InvalidRating
        );
        assert_eq!(
            err(PlayerInput {
                birth_year: Some(1899),
                ..input()
            }),
            PlayerError::InvalidBirthYear
        );
    }

    #[test]
    fn accepts_full_details() {
        let details = PlayerDetails::new(PlayerInput {
            fide_id: Some(12_800_000),
            standard_rating: Some(2150),
            rapid_rating: Some(2100),
            blitz_rating: None,
            title: Some(Title::FM),
            birth_year: Some(2008),
            sex: Some(Sex::Female),
            ..input()
        })
        .unwrap();
        assert_eq!(details.fide_id().map(FideId::get), Some(12_800_000));
        assert_eq!(details.ratings().standard.map(Rating::get), Some(2150));
        assert_eq!(details.ratings().blitz, None);
        assert_eq!(details.title(), Some(Title::FM));
    }
}
