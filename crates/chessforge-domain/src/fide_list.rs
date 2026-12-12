//! A player from FIDE's monthly rating list, and how names are matched when
//! searching it. Reading the list file is in `chessforge-trf`; storing it in
//! `chessforge-storage`.

use serde::Serialize;

use std::collections::HashMap;

use crate::{Player, PlayerId, Rating, Ratings, Sex, Title, UtcTimestamp};

/// One player of the FIDE rating list, as the app keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct FideListPlayer {
    pub fide_id: u32,
    /// "Surname" from "Surname, First name". Names without a comma are kept
    /// whole here, with an empty first name.
    pub surname: String,
    pub first_name: String,
    /// FIDE federation code, e.g. "LTU".
    pub federation: String,
    pub sex: Option<Sex>,
    /// The open title if any, else the women's title.
    pub title: Option<Title>,
    pub standard_rating: Option<u16>,
    pub rapid_rating: Option<u16>,
    pub blitz_rating: Option<u16>,
    pub birth_year: Option<u16>,
    /// FIDE marks the player inactive (no rated games for a year).
    pub inactive: bool,
}

/// The FIDE list currently imported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct FideListInfo {
    /// The file it came from, e.g. "players_list.zip".
    pub file_name: String,
    pub imported_at: UtcTimestamp,
    pub players: u32,
    /// Lines that couldn't be read.
    pub skipped: u32,
}

/// A player whose ratings differ from the FIDE list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct RatingUpdate {
    pub player: PlayerId,
    pub before: Ratings,
    /// As in the list: a rating the list doesn't have becomes unrated.
    pub after: Ratings,
}

/// What updating ratings from the FIDE list would change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct RatingUpdates {
    /// Players whose ratings would change, in the order given.
    pub updates: Vec<RatingUpdate>,
    /// Players found in the list with the same ratings.
    pub unchanged: u32,
    /// Players with a FIDE ID that the list doesn't have.
    pub not_in_list: Vec<PlayerId>,
}

/// Compares `players` that have a FIDE ID with their entries in `list`
/// (matched by FIDE ID). Players without a FIDE ID are left out.
pub fn rating_updates(players: &[Player], list: &[FideListPlayer]) -> RatingUpdates {
    let by_id: HashMap<u32, &FideListPlayer> = list.iter().map(|p| (p.fide_id, p)).collect();
    let mut result = RatingUpdates {
        updates: Vec::new(),
        unchanged: 0,
        not_in_list: Vec::new(),
    };
    for player in players {
        let Some(fide_id) = player.details.fide_id() else {
            continue;
        };
        let Some(entry) = by_id.get(&fide_id.get()) else {
            result.not_in_list.push(player.id);
            continue;
        };
        let (before, after) = (player.details.ratings(), entry.ratings());
        if before == after {
            result.unchanged = result.unchanged.saturating_add(1);
        } else {
            result.updates.push(RatingUpdate {
                player: player.id,
                before,
                after,
            });
        }
    }
    result
}

impl FideListPlayer {
    /// The list's three ratings.
    pub fn ratings(&self) -> Ratings {
        let rating = |r: Option<u16>| r.and_then(|r| Rating::new(r).ok());
        Ratings {
            standard: rating(self.standard_rating),
            rapid: rating(self.rapid_rating),
            blitz: rating(self.blitz_rating),
        }
    }

    /// The key a search matches against (see [`search_key`]).
    pub fn search_key(&self) -> String {
        search_key(&format!("{} {}", self.surname, self.first_name))
    }
}

/// How a name is compared in a search: lower case, accents removed (FIDE
/// spells names without them, so "Šarkė" finds "Sarke"), punctuation turned
/// into spaces and spaces collapsed. "Cmilyte, Viktorija" → "cmilyte viktorija".
pub fn search_key(text: &str) -> String {
    let mut key = String::with_capacity(text.len());
    let mut space = false;
    for c in text.chars().flat_map(char::to_lowercase) {
        let plain = c.is_ascii_alphanumeric();
        let accented = if plain { None } else { without_accent(c) };
        if !plain && accented.is_none() {
            space = true;
            continue;
        }
        if space && !key.is_empty() {
            key.push(' ');
        }
        space = false;
        match accented {
            Some(letters) => key.push_str(letters),
            None => key.push(c),
        }
    }
    key
}

/// A lower-case accented Latin letter without its accent; `None` for anything else.
fn without_accent(c: char) -> Option<&'static str> {
    let plain = match c {
        'ą' | 'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' => "a",
        'æ' => "ae",
        'č' | 'ç' | 'ć' => "c",
        'ď' | 'đ' => "d",
        'ę' | 'ė' | 'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ě' => "e",
        'ğ' | 'ģ' => "g",
        'į' | 'ì' | 'í' | 'î' | 'ï' | 'ī' | 'ı' => "i",
        'ķ' => "k",
        'ł' | 'ļ' | 'ľ' | 'ĺ' => "l",
        'ñ' | 'ń' | 'ņ' | 'ň' => "n",
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => "o",
        'œ' => "oe",
        'ř' | 'ŕ' => "r",
        'š' | 'ś' | 'ş' | 'ș' => "s",
        'ß' => "ss",
        'ť' | 'ţ' | 'ț' => "t",
        'ų' | 'ū' | 'ù' | 'ú' | 'û' | 'ü' | 'ů' | 'ű' => "u",
        'ý' | 'ÿ' => "y",
        'ž' | 'ź' | 'ż' => "z",
        _ => return None,
    };
    Some(plain)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PlayerDetails, PlayerInput};

    fn entry(fide_id: u32, standard: Option<u16>, rapid: Option<u16>) -> FideListPlayer {
        FideListPlayer {
            fide_id,
            surname: "Test".into(),
            first_name: "Jonas".into(),
            federation: "LTU".into(),
            sex: Some(Sex::Male),
            title: None,
            standard_rating: standard,
            rapid_rating: rapid,
            blitz_rating: None,
            birth_year: Some(2000),
            inactive: false,
        }
    }

    fn player(id: i64, fide_id: Option<u32>, standard: Option<u16>, rapid: Option<u16>) -> Player {
        Player {
            id: PlayerId(id),
            details: PlayerDetails::new(PlayerInput {
                surname: "Test".into(),
                first_name: "Jonas".into(),
                fide_id,
                standard_rating: standard,
                rapid_rating: rapid,
                blitz_rating: None,
                title: None,
                club: Some("Šachmatų klubas".into()),
                birth_year: Some(2000),
                sex: Some(Sex::Male),
            })
            .unwrap(),
        }
    }

    fn ratings(standard: Option<u16>, rapid: Option<u16>) -> Ratings {
        entry(1, standard, rapid).ratings()
    }

    #[test]
    fn compares_players_with_the_list_by_fide_id() {
        let players = [
            player(1, Some(100), Some(1800), None),       // changed
            player(2, Some(200), Some(1900), Some(1850)), // the same
            player(3, Some(300), Some(1700), None),       // not in the list
            player(4, None, Some(1600), None),            // no FIDE ID: left out
            player(5, Some(500), Some(2000), Some(1990)), // lost the rapid rating
        ];
        let list = [
            entry(100, Some(1812), Some(1750)),
            entry(200, Some(1900), Some(1850)),
            entry(500, Some(2000), None),
            entry(999, Some(2500), None),
        ];
        let result = rating_updates(&players, &list);
        assert_eq!(
            result.updates,
            [
                RatingUpdate {
                    player: PlayerId(1),
                    before: ratings(Some(1800), None),
                    after: ratings(Some(1812), Some(1750)),
                },
                RatingUpdate {
                    player: PlayerId(5),
                    before: ratings(Some(2000), Some(1990)),
                    after: ratings(Some(2000), None),
                },
            ]
        );
        assert_eq!(result.unchanged, 1);
        assert_eq!(result.not_in_list, [PlayerId(3)]);
    }

    #[test]
    fn new_ratings_keep_every_other_detail() {
        let p = player(1, Some(100), Some(1800), None);
        let updated = p
            .details
            .clone()
            .with_ratings(ratings(Some(1812), Some(1750)));
        assert_eq!(updated.ratings(), ratings(Some(1812), Some(1750)));
        assert_eq!(updated.club(), Some("Šachmatų klubas"));
        assert_eq!(updated.surname(), p.details.surname());
        assert_eq!(updated.fide_id(), p.details.fide_id());
    }

    #[test]
    fn search_keys_ignore_case_accents_and_punctuation() {
        assert_eq!(search_key("Cmilyte, Viktorija"), "cmilyte viktorija");
        assert_eq!(search_key("Šarkė  Rūta"), "sarke ruta");
        assert_eq!(search_key("ĄČĘĖĮŠŲŪŽ"), "aceeisuuz");
        assert_eq!(search_key("'t Hart, Johan"), "t hart johan");
        assert_eq!(search_key("Muller-Schmidt, Jörg"), "muller schmidt jorg");
        assert_eq!(search_key("  "), "");
        assert_eq!(search_key("12801259"), "12801259");
    }

    #[test]
    fn a_players_key_is_surname_then_first_name() {
        let player = FideListPlayer {
            fide_id: 12_801_259,
            surname: "Cmilyte".into(),
            first_name: "Viktorija".into(),
            federation: "LTU".into(),
            sex: Some(Sex::Female),
            title: Some(Title::GM),
            standard_rating: Some(2538),
            rapid_rating: None,
            blitz_rating: None,
            birth_year: Some(1983),
            inactive: true,
        };
        assert_eq!(player.search_key(), "cmilyte viktorija");
        // A search for the start of the key finds her.
        assert!(player.search_key().starts_with(&search_key("Čmilytė, V")));
    }
}
