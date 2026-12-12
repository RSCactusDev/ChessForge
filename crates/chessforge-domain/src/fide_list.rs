//! A player from FIDE's monthly rating list, and how names are matched when
//! searching it. Reading the list file is in `chessforge-trf`; storing it in
//! `chessforge-storage`.

use serde::Serialize;

use crate::{Sex, Title, UtcTimestamp};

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

impl FideListPlayer {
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
