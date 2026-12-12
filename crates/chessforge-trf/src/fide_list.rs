//! FIDE's monthly rating list in TXT form (`players_list_foa.txt` from
//! ratings.fide.com/download): one player per fixed-width line.
//!
//! The header line names the columns, and every line puts its values at the
//! columns' positions:
//!
//! ```text
//! ID Number      Name                       Fed Sex Tit  WTit OTit  FOA SRtng SGm SK RRtng … B-day Flag
//! 12801259       Cmilyte, Viktorija         LTU F   GM   WGM             2538  0   10 2438  … 1983  wi
//! ```
//!
//! The positions are read from the header, not fixed here. A long arbiter title
//! (OTit) can push the rest of its line to the right; such a line is longer than
//! the header by exactly that much, so the columns after OTit are read from
//! their distance to the line's end.

use chessforge_domain::{FideListPlayer, PlayerDetails, Sex, Title};

/// Why the file isn't a FIDE rating list.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FideListError {
    /// The first line doesn't name the expected columns.
    #[error("not a FIDE rating list: column {0:?} missing from the header")]
    MissingColumn(&'static str),
}

/// Why one line couldn't be read (the import skips it and counts it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum FideLineError {
    #[error("line is shorter than the header")]
    TooShort,
    #[error("FIDE ID is not a number")]
    InvalidId,
    #[error("name is empty")]
    EmptyName,
}

/// The columns this app reads, in header order.
const COLUMNS: [&str; 12] = [
    "ID Number",
    "Name",
    "Fed",
    "Sex",
    "Tit",
    "WTit",
    "OTit",
    "SRtng",
    "RRtng",
    "BRtng",
    "B-day",
    "Flag",
];
const ID: usize = 0;
const NAME: usize = 1;
const FED: usize = 2;
const SEX: usize = 3;
const TIT: usize = 4;
const WTIT: usize = 5;
const OTIT: usize = 6;
const SRTNG: usize = 7;
const RRTNG: usize = 8;
const BRTNG: usize = 9;
const BDAY: usize = 10;
const FLAG: usize = 11;

/// Where each column starts and ends, read from the header line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FideListLayout {
    /// (start, end) per column of [`COLUMNS`], in characters.
    spans: [(usize, usize); 12],
    width: usize,
}

impl FideListLayout {
    /// Reads the column positions from the file's first line.
    pub fn from_header(header: &str) -> Result<Self, FideListError> {
        let header = header.trim_end_matches(['\r', '\n']);
        // Every header word, with where it starts: a column ends where the next
        // one starts.
        let words = header_words(header);
        let mut spans = [(0, 0); 12];
        for (i, name) in COLUMNS.iter().enumerate() {
            let at = words
                .iter()
                .position(|(_, word)| word == name)
                .ok_or(FideListError::MissingColumn(name))?;
            let start = words[at].0;
            let end = words.get(at + 1).map_or(usize::MAX, |(next, _)| *next);
            spans[i] = (start, end);
        }
        Ok(FideListLayout {
            spans,
            width: header.chars().count(),
        })
    }

    /// Reads one player's line.
    pub fn parse(&self, line: &str) -> Result<FideListPlayer, FideLineError> {
        let line: Vec<char> = line.trim_end_matches(['\r', '\n']).chars().collect();
        // Columns after OTit move right when OTit overflows.
        let shift = line.len().saturating_sub(self.width);
        let field = |column: usize| -> String {
            let (start, end) = self.spans[column];
            let (start, end) = if column > OTIT {
                (start + shift, end.saturating_add(shift))
            } else if column == OTIT {
                (start, end.saturating_add(shift))
            } else {
                (start, end)
            };
            let end = end.min(line.len());
            line.get(start..end)
                .map(|chars| chars.iter().collect::<String>().trim().to_owned())
                .unwrap_or_default()
        };
        if line.len() <= self.spans[BDAY].0 {
            return Err(FideLineError::TooShort);
        }

        let fide_id = field(ID).parse().map_err(|_| FideLineError::InvalidId)?;
        let (surname, first_name) = split_name(&field(NAME));
        if surname.is_empty() {
            return Err(FideLineError::EmptyName);
        }
        let flag = field(FLAG);
        Ok(FideListPlayer {
            fide_id,
            surname,
            first_name,
            federation: field(FED),
            sex: match field(SEX).as_str() {
                "M" => Some(Sex::Male),
                "F" => Some(Sex::Female),
                _ => None,
            },
            title: title(&field(TIT)).or_else(|| title(&field(WTIT))),
            standard_rating: rating(&field(SRTNG)),
            rapid_rating: rating(&field(RRTNG)),
            blitz_rating: rating(&field(BRTNG)),
            birth_year: field(BDAY)
                .parse()
                .ok()
                .filter(|year| PlayerDetails::BIRTH_YEARS.contains(year)),
            inactive: flag.contains('i'),
        })
    }
}

/// The header's column names with where each starts. Names are separated by
/// single spaces, so they're matched against the known names ("ID Number" and
/// "B-day" included) rather than split on spaces.
fn header_words(header: &str) -> Vec<(usize, String)> {
    let chars: Vec<char> = header.chars().collect();
    let mut words = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == ' ' {
            i += 1;
            continue;
        }
        let rest: String = chars[i..].iter().collect();
        let len = COLUMNS
            .iter()
            .filter(|name| name.contains(' ') && rest.starts_with(*name))
            .map(|name| name.chars().count())
            .next()
            .unwrap_or_else(|| chars[i..].iter().take_while(|c| **c != ' ').count());
        words.push((i, chars[i..i + len].iter().collect()));
        i += len;
    }
    words
}

/// "Surname, First name" → ("Surname", "First name"). Without a comma the whole
/// name is the surname.
fn split_name(name: &str) -> (String, String) {
    let tidy = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    match name.split_once(',') {
        Some((surname, first)) => (tidy(surname), tidy(first)),
        None => (tidy(name), String::new()),
    }
}

/// A FIDE rating; 0 or empty means none.
fn rating(text: &str) -> Option<u16> {
    text.parse().ok().filter(|r| (1..=3500).contains(r))
}

fn title(text: &str) -> Option<Title> {
    Some(match text {
        "GM" => Title::GM,
        "IM" => Title::IM,
        "FM" => Title::FM,
        "CM" => Title::CM,
        "WGM" => Title::WGM,
        "WIM" => Title::WIM,
        "WFM" => Title::WFM,
        "WCM" => Title::WCM,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    // The real header, and made-up players in the same layout.
    const HEADER: &str = "ID Number      Name                                                         Fed Sex Tit  WTit OTit           FOA SRtng SGm SK RRtng RGm Rk BRtng BGm BK B-day Flag\r";

    /// A line from its first seven columns (ID to OTit) and the rest.
    fn line(columns: [&str; 7], rest: &str) -> String {
        let [id, name, fed, sex, tit, wtit, otit] = columns;
        format!("{id:<15}{name:<61}{fed:<4}{sex:<4}{tit:<5}{wtit:<5}{otit:<15}{rest}")
    }

    fn layout() -> FideListLayout {
        FideListLayout::from_header(HEADER).unwrap()
    }

    #[test]
    fn reads_the_column_positions_from_the_header() {
        let l = layout();
        assert_eq!(l.spans[ID], (0, 15));
        assert_eq!(l.spans[NAME], (15, 76));
        assert_eq!(l.spans[SRTNG], (113, 119));
        assert_eq!(l.spans[BDAY], (152, 158));
        assert_eq!(l.width, 162);
        assert_eq!(
            FideListLayout::from_header("ID Number Name Fed"),
            Err(FideListError::MissingColumn("Sex"))
        );
    }

    #[test]
    fn reads_a_titled_player() {
        let text = line(
            ["99000001", "Testaite, Ruta", "LTU", "F", "GM", "WGM", ""],
            "    2538  0   10 2438  0   10 2401  3   20 1983  wi  ",
        );
        assert_eq!(text.len(), 162);
        assert_eq!(
            layout().parse(&text).unwrap(),
            FideListPlayer {
                fide_id: 99_000_001,
                surname: "Testaite".into(),
                first_name: "Ruta".into(),
                federation: "LTU".into(),
                sex: Some(Sex::Female),
                title: Some(Title::GM),
                standard_rating: Some(2538),
                rapid_rating: Some(2438),
                blitz_rating: Some(2401),
                birth_year: Some(1983),
                inactive: true,
            }
        );
    }

    #[test]
    fn reads_an_unrated_player_without_comma_or_birth_year() {
        let text = line(
            ["99000002", "A Test  Kumar", "IND", "M", "", "", ""],
            "    0     0   0  0     0   0  0     0   0  0         ",
        );
        let p = layout().parse(&text).unwrap();
        assert_eq!(
            (p.surname.as_str(), p.first_name.as_str()),
            ("A Test Kumar", "")
        );
        assert_eq!(
            (p.title, p.standard_rating, p.rapid_rating, p.blitz_rating),
            (None, None, None, None)
        );
        assert_eq!((p.birth_year, p.inactive), (None, false));
        // The women's title is used when there's no open title.
        let text = line(
            ["99000003", "Test, Ona", "LAT", "F", "", "WFM", ""],
            "    1900  0   20 0     0   0  0     0   0  2001  w   ",
        );
        assert_eq!(layout().parse(&text).unwrap().title, Some(Title::WFM));
    }

    #[test]
    fn follows_a_line_pushed_right_by_a_long_arbiter_title() {
        // OTit "SI,FI,LSI,SLI,NA" is one character wider than its column.
        let text = format!(
            "{:<15}{:<61}{:<4}{:<4}{:<5}{:<5}{}{}",
            "99000004",
            "Test, Jonas",
            "PUR",
            "M",
            "",
            "",
            "SI,FI,LSI,SLI,NA",
            "AFM 1954  3   20 1956  0   20 1927  0   20 1982      "
        );
        assert_eq!(text.len(), 163);
        let p = layout().parse(&text).unwrap();
        assert_eq!(
            (
                p.standard_rating,
                p.rapid_rating,
                p.blitz_rating,
                p.birth_year
            ),
            (Some(1954), Some(1956), Some(1927), Some(1982))
        );
    }

    #[test]
    fn refuses_broken_lines() {
        assert_eq!(
            layout().parse("12345   Short"),
            Err(FideLineError::TooShort)
        );
        let text = line(
            ["ABC", "Test, Jonas", "LTU", "M", "", "", ""],
            "    0     0   0  0     0   0  0     0   0  2000      ",
        );
        assert_eq!(layout().parse(&text), Err(FideLineError::InvalidId));
        let text = line(
            ["99000005", "", "LTU", "M", "", "", ""],
            "    0     0   0  0     0   0  0     0   0  2000      ",
        );
        assert_eq!(layout().parse(&text), Err(FideLineError::EmptyName));
    }
}
