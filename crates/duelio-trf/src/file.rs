//! The TRF file itself: lines in order, player lines parsed field by field,
//! everything else kept as written.

use std::fmt;

/// A whole TRF file, line by line in the original order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TrfFile {
    pub lines: Vec<TrfLine>,
}

/// One line of a TRF file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrfLine {
    /// Tournament section with free text from column 5: `012` name, `022` city,
    /// `032` federation, `042` start date, `052` end date, `062` players,
    /// `072` rated players, `082` teams, `092` type, `102` chief arbiter,
    /// `112` deputy, `122` time control.
    Tournament { code: String, value: String },
    /// `001`: a player and their rounds.
    Player(TrfPlayer),
    /// Anything else, kept verbatim: `132` round dates, `013` teams, extension
    /// lines such as `XXR` or `BBW`, blank lines.
    Other(String),
}

/// Tournament-section codes whose value is free text from column 5.
const TOURNAMENT_CODES: [&str; 12] = [
    "012", "022", "032", "042", "052", "062", "072", "082", "092", "102", "112", "122",
];

/// A `001` player line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrfPlayer {
    /// Columns 5–8.
    pub start_number: u16,
    /// Column 10: `m` or `w`.
    pub sex: Option<char>,
    /// Columns 11–13, e.g. `GM`, `WFM`.
    pub title: String,
    /// Columns 15–47: "Lastname, Firstname".
    pub name: String,
    /// Columns 49–52.
    pub rating: Option<u16>,
    /// Columns 54–56.
    pub federation: String,
    /// Columns 58–68.
    pub fide_id: Option<u64>,
    /// Columns 70–79: `YYYY/MM/DD`.
    pub birth_date: String,
    /// Columns 81–84, in tenths of a point ("11.5" = 115), so any scoring
    /// system fits (e.g. 3/1/0).
    pub points_tenths: Option<u32>,
    /// Columns 86–89.
    pub rank: Option<u16>,
    /// From column 92, ten columns per round.
    pub rounds: Vec<TrfRound>,
}

/// One round of a player: columns 92–95 opponent, 97 color, 99 result (round 1;
/// each next round 10 columns further).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrfRound {
    /// The scheduled opponent's start number; `None` = `0000` (bye or not paired).
    pub opponent: Option<u16>,
    /// `w` / `b`; `None` = `-` (bye or not paired).
    pub color: Option<TrfColor>,
    /// `None` = blank (equivalent to `Z`).
    pub result: Option<TrfResult>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrfColor {
    White,
    Black,
}

/// Result codes from the player's point of view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrfResult {
    /// `-` forfeit loss (game not played).
    ForfeitLoss,
    /// `+` forfeit win (game not played).
    ForfeitWin,
    /// `W` win, game lasted less than one move (not rated).
    WinUnrated,
    /// `D` draw, less than one move (not rated).
    DrawUnrated,
    /// `L` loss, less than one move (not rated).
    LossUnrated,
    /// `1` win.
    Win,
    /// `=` draw.
    Draw,
    /// `0` loss.
    Loss,
    /// `H` half-point bye.
    HalfPointBye,
    /// `F` full-point bye.
    FullPointBye,
    /// `U` pairing-allocated bye (player left unpaired by the system).
    PairingAllocatedBye,
    /// `Z` zero-point bye (known absence).
    ZeroPointBye,
}

impl TrfResult {
    const CODES: [(TrfResult, char); 12] = [
        (TrfResult::ForfeitLoss, '-'),
        (TrfResult::ForfeitWin, '+'),
        (TrfResult::WinUnrated, 'W'),
        (TrfResult::DrawUnrated, 'D'),
        (TrfResult::LossUnrated, 'L'),
        (TrfResult::Win, '1'),
        (TrfResult::Draw, '='),
        (TrfResult::Loss, '0'),
        (TrfResult::HalfPointBye, 'H'),
        (TrfResult::FullPointBye, 'F'),
        (TrfResult::PairingAllocatedBye, 'U'),
        (TrfResult::ZeroPointBye, 'Z'),
    ];

    pub fn code(self) -> char {
        Self::CODES
            .iter()
            .find(|(r, _)| *r == self)
            .map_or(' ', |&(_, c)| c)
    }

    /// Letter codes are case-insensitive.
    pub fn from_code(c: char) -> Option<Self> {
        let c = c.to_ascii_uppercase();
        Self::CODES
            .iter()
            .find(|&&(_, code)| code == c)
            .map(|&(r, _)| r)
    }
}

/// Why a TRF file couldn't be read. `line` is 1-based.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TrfError {
    #[error("line {line}: start number must be 1 to 9999")]
    InvalidStartNumber { line: usize },
    #[error("line {line}: start number {start_number} appears twice")]
    DuplicateStartNumber { line: usize, start_number: u16 },
    #[error("line {line}: invalid {field}")]
    InvalidField { line: usize, field: &'static str },
    #[error("line {line}: round {round} is invalid")]
    InvalidRound { line: usize, round: usize },
}

// ---- Columns ----

const ROUND_START: usize = 92;
const ROUND_WIDTH: usize = 10;

/// The text in 1-based columns `from..=to` of a line (as characters), trimmed.
fn field(chars: &[char], from: usize, to: usize) -> String {
    let start = (from - 1).min(chars.len());
    let end = to.min(chars.len());
    chars[start..end]
        .iter()
        .collect::<String>()
        .trim()
        .to_owned()
}

/// A line being written, column by column.
struct Columns(Vec<char>);

impl Columns {
    fn put(&mut self, from: usize, text: &str) {
        for (i, c) in text.chars().enumerate() {
            let at = from - 1 + i;
            if self.0.len() <= at {
                self.0.resize(at + 1, ' ');
            }
            self.0[at] = c;
        }
    }

    /// Right-aligned in columns `from..=to`.
    fn right(&mut self, from: usize, to: usize, text: &str) {
        let width = to - from + 1;
        let len = text.chars().count().min(width);
        let text: String = text.chars().take(width).collect();
        self.put(to + 1 - len, &text);
    }

    /// Left-aligned in columns `from..=to`, cut to fit.
    fn left(&mut self, from: usize, to: usize, text: &str) {
        let text: String = text.chars().take(to - from + 1).collect();
        self.put(from, &text);
    }

    fn finish(self) -> String {
        self.0.into_iter().collect::<String>().trim_end().to_owned()
    }
}

fn format_tenths(tenths: u32) -> String {
    format!("{}.{}", tenths / 10, tenths % 10)
}

fn parse_tenths(text: &str) -> Option<u32> {
    match text.split_once('.') {
        Some((whole, fraction)) if fraction.len() == 1 => {
            Some(whole.parse::<u32>().ok()? * 10 + fraction.parse::<u32>().ok()?)
        }
        Some(_) => None,
        None => Some(text.parse::<u32>().ok()? * 10),
    }
}

// ---- Writing ----

impl TrfPlayer {
    fn to_line(&self) -> String {
        let mut c = Columns(Vec::new());
        c.put(1, "001");
        c.right(5, 8, &self.start_number.to_string());
        if let Some(sex) = self.sex {
            c.put(10, &sex.to_string());
        }
        c.right(11, 13, &self.title);
        c.left(15, 47, &self.name);
        if let Some(rating) = self.rating {
            c.right(49, 52, &rating.to_string());
        }
        c.left(54, 56, &self.federation);
        if let Some(id) = self.fide_id {
            c.right(58, 68, &id.to_string());
        }
        c.left(70, 79, &self.birth_date);
        if let Some(points) = self.points_tenths {
            c.right(81, 84, &format_tenths(points));
        }
        if let Some(rank) = self.rank {
            c.right(86, 89, &rank.to_string());
        }
        for (i, round) in self.rounds.iter().enumerate() {
            let at = ROUND_START + i * ROUND_WIDTH;
            c.right(at, at + 3, &format!("{:04}", round.opponent.unwrap_or(0)));
            let color = match round.color {
                Some(TrfColor::White) => "w",
                Some(TrfColor::Black) => "b",
                None => "-",
            };
            c.put(at + 5, color);
            c.put(
                at + 7,
                &round.result.map_or(' ', TrfResult::code).to_string(),
            );
        }
        c.finish()
    }
}

impl fmt::Display for TrfFile {
    /// The file text, each line ending with CR LF.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for line in &self.lines {
            match line {
                TrfLine::Tournament { code, value } => write!(f, "{code} {value}")?,
                TrfLine::Player(p) => f.write_str(&p.to_line())?,
                TrfLine::Other(text) => f.write_str(text)?,
            }
            f.write_str("\r\n")?;
        }
        Ok(())
    }
}

// ---- Reading ----

impl TrfFile {
    /// Reads a TRF file. Lines may end with LF or CR LF.
    pub fn parse(text: &str) -> Result<TrfFile, TrfError> {
        let mut lines = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let body = text.strip_suffix('\n').unwrap_or(text);
        for (i, raw) in body.split('\n').enumerate() {
            let line = i + 1;
            let raw = raw.strip_suffix('\r').unwrap_or(raw);
            let code: String = raw.chars().take(3).collect();
            let parsed = if code == "001" {
                let player = parse_player(raw, line)?;
                if !seen.insert(player.start_number) {
                    return Err(TrfError::DuplicateStartNumber {
                        line,
                        start_number: player.start_number,
                    });
                }
                TrfLine::Player(player)
            } else if TOURNAMENT_CODES.contains(&code.as_str())
                && raw.chars().nth(3).is_none_or(|c| c == ' ')
            {
                TrfLine::Tournament {
                    code,
                    value: raw.chars().skip(4).collect(),
                }
            } else {
                TrfLine::Other(raw.to_owned())
            };
            lines.push(parsed);
        }
        Ok(TrfFile { lines })
    }

    /// The player lines.
    pub fn players(&self) -> impl Iterator<Item = &TrfPlayer> {
        self.lines.iter().filter_map(|l| match l {
            TrfLine::Player(p) => Some(p),
            _ => None,
        })
    }

    /// The value of a tournament-section line, e.g. `"012"` for the name.
    pub fn tournament_value(&self, code: &str) -> Option<&str> {
        self.lines.iter().find_map(|l| match l {
            TrfLine::Tournament { code: c, value } if c == code => Some(value.as_str()),
            _ => None,
        })
    }
}

fn parse_player(raw: &str, line: usize) -> Result<TrfPlayer, TrfError> {
    let chars: Vec<char> = raw.chars().collect();
    let invalid = |field: &'static str| TrfError::InvalidField { line, field };
    let number = |from, to, name: &'static str| -> Result<Option<u64>, TrfError> {
        let text = field(&chars, from, to);
        if text.is_empty() {
            Ok(None)
        } else {
            text.parse().map(Some).map_err(|_| invalid(name))
        }
    };
    let start_number = number(5, 8, "start number")?
        .and_then(|n| u16::try_from(n).ok())
        .filter(|n| (1..=9999).contains(n))
        .ok_or(TrfError::InvalidStartNumber { line })?;
    let sex = match field(&chars, 10, 10).as_str() {
        "" => None,
        s @ ("m" | "w" | "M" | "W") => s.chars().next().map(|c| c.to_ascii_lowercase()),
        _ => return Err(invalid("sex")),
    };
    let rating = number(49, 52, "rating")?
        .map(|r| u16::try_from(r).map_err(|_| invalid("rating")))
        .transpose()?;
    let points = field(&chars, 81, 84);
    let points_tenths = if points.is_empty() {
        None
    } else {
        Some(parse_tenths(&points).ok_or(invalid("points"))?)
    };
    let rank = number(86, 89, "rank")?
        .map(|r| u16::try_from(r).map_err(|_| invalid("rank")))
        .transpose()?;

    let mut rounds = Vec::new();
    let mut at = ROUND_START;
    while at <= chars.len() {
        let round = rounds.len() + 1;
        let bad = TrfError::InvalidRound { line, round };
        let opponent = field(&chars, at, at + 3);
        let opponent = match opponent.as_str() {
            "" => None,
            text => match text.parse::<u16>().map_err(|_| bad.clone())? {
                0 => None,
                n => Some(n),
            },
        };
        let color = match field(&chars, at + 5, at + 5).as_str() {
            "w" | "W" => Some(TrfColor::White),
            "b" | "B" => Some(TrfColor::Black),
            "" | "-" => None,
            _ => return Err(bad),
        };
        let result = match field(&chars, at + 7, at + 7).chars().next() {
            None => None,
            Some(c) => Some(TrfResult::from_code(c).ok_or(bad)?),
        };
        rounds.push(TrfRound {
            opponent,
            color,
            result,
        });
        at += ROUND_WIDTH;
    }

    Ok(TrfPlayer {
        start_number,
        sex,
        title: field(&chars, 11, 13),
        name: field(&chars, 15, 47),
        rating,
        federation: field(&chars, 54, 56),
        fide_id: number(58, 68, "FIDE ID")?,
        birth_date: field(&chars, 70, 79),
        points_tenths,
        rank,
        rounds,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line with `text` placed at 1-based columns.
    fn line(parts: &[(usize, &str)]) -> String {
        let mut c = Columns(Vec::new());
        for &(at, text) in parts {
            c.put(at, text);
        }
        c.finish()
    }

    fn carlsen() -> String {
        line(&[
            (1, "001"),
            (8, "1"),
            (10, "m"),
            (12, "GM"),
            (15, "Carlsen, Magnus"),
            (49, "2863"),
            (54, "NOR"),
            (62, "1503014"),
            (70, "1990/11/30"),
            (82, "9.5"),
            (89, "1"),
            (92, "0006 b 1"),
            (102, "0002 w ="),
            (112, "0000 - U"),
            (122, "0000 - H"),
            (132, "0004 b +"),
        ])
    }

    #[test]
    fn reads_every_field_from_its_columns() {
        let carlsen = carlsen();
        let f = TrfFile::parse(&carlsen).unwrap();
        let p = f.players().next().unwrap();
        assert_eq!(p.start_number, 1);
        assert_eq!(p.sex, Some('m'));
        assert_eq!(p.title, "GM");
        assert_eq!(p.name, "Carlsen, Magnus");
        assert_eq!(p.rating, Some(2863));
        assert_eq!(p.federation, "NOR");
        assert_eq!(p.fide_id, Some(1_503_014));
        assert_eq!(p.birth_date, "1990/11/30");
        assert_eq!(p.points_tenths, Some(95));
        assert_eq!(p.rank, Some(1));
        let r = |opponent, color, result| TrfRound {
            opponent,
            color,
            result: Some(result),
        };
        assert_eq!(
            p.rounds,
            [
                r(Some(6), Some(TrfColor::Black), TrfResult::Win),
                r(Some(2), Some(TrfColor::White), TrfResult::Draw),
                r(None, None, TrfResult::PairingAllocatedBye),
                r(None, None, TrfResult::HalfPointBye),
                r(Some(4), Some(TrfColor::Black), TrfResult::ForfeitWin),
            ]
        );
        // Written back exactly (plus the line end).
        assert_eq!(f.to_string(), format!("{carlsen}\r\n"));
    }

    #[test]
    fn columns_count_characters_not_bytes() {
        let p = TrfPlayer {
            start_number: 12,
            sex: Some('w'),
            title: "WFM".into(),
            name: "Žemaitytė, Ūla".into(),
            rating: Some(2105),
            federation: "LTU".into(),
            fide_id: Some(12_345_678),
            birth_date: "2004/00/00".into(),
            points_tenths: Some(25),
            rank: Some(3),
            rounds: vec![TrfRound {
                opponent: Some(7),
                color: Some(TrfColor::White),
                result: Some(TrfResult::Loss),
            }],
        };
        let line = p.to_line();
        let chars: Vec<char> = line.chars().collect();
        assert_eq!(field(&chars, 15, 47), "Žemaitytė, Ūla");
        assert_eq!(field(&chars, 49, 52), "2105");
        assert_eq!(field(&chars, 92, 95), "0007");
        assert_eq!(chars[96], 'w');
        assert_eq!(chars[98], '0');
        let back = TrfFile::parse(&line).unwrap();
        assert_eq!(back.players().next(), Some(&p));
    }

    #[test]
    fn blanks_lower_case_and_lf_are_accepted() {
        // Round 1 left blank (four blanks, blank color, blank result).
        let doe = line(&[
            (1, "001"),
            (8, "3"),
            (15, "Doe, Jane"),
            (82, "1.0"),
            (102, "   5 w 1"),
        ]);
        let f = TrfFile::parse(&format!("012 Test\n{doe}\n")).unwrap();
        let p = f.players().next().unwrap();
        assert_eq!(p.sex, None);
        assert_eq!(p.rating, None);
        assert_eq!(p.points_tenths, Some(10));
        assert_eq!(
            p.rounds[0],
            TrfRound {
                opponent: None,
                color: None,
                result: None
            }
        );
        assert_eq!(p.rounds[1].opponent, Some(5));
        assert_eq!(f.tournament_value("012"), Some("Test"));
        let lower = TrfFile::parse(&line(&[(1, "001"), (8, "1"), (92, "0000 - h")])).unwrap();
        assert_eq!(
            lower.players().next().unwrap().rounds[0].result,
            Some(TrfResult::HalfPointBye)
        );
    }

    #[test]
    fn other_lines_are_kept_verbatim() {
        let text = "012 Open\r\n132                                                                                        26/03/01  26/03/02\r\nXXR 9\r\nBBW  1.0\r\n";
        let f = TrfFile::parse(text).unwrap();
        assert_eq!(f.lines.len(), 4);
        assert!(matches!(&f.lines[2], TrfLine::Other(t) if t == "XXR 9"));
        assert_eq!(f.to_string(), text);
    }

    #[test]
    fn rejects_bad_lines() {
        assert_eq!(
            TrfFile::parse("001    0 Nobody").unwrap_err(),
            TrfError::InvalidStartNumber { line: 1 }
        );
        assert_eq!(
            TrfFile::parse("001    1\n001    1").unwrap_err(),
            TrfError::DuplicateStartNumber {
                line: 2,
                start_number: 1
            }
        );
        let bad_result = line(&[(1, "001"), (8, "1"), (92, "0002 w ?")]);
        assert_eq!(
            TrfFile::parse(&bad_result).unwrap_err(),
            TrfError::InvalidRound { line: 1, round: 1 }
        );
        let bad_points = line(&[(1, "001"), (8, "1"), (82, "x.5")]);
        assert_eq!(
            TrfFile::parse(&bad_points).unwrap_err(),
            TrfError::InvalidField {
                line: 1,
                field: "points"
            }
        );
    }

    #[test]
    fn points_keep_tenths() {
        assert_eq!(parse_tenths("11.5"), Some(115));
        assert_eq!(parse_tenths("17.0"), Some(170));
        assert_eq!(parse_tenths("3"), Some(30));
        assert_eq!(parse_tenths("1.25"), None);
        assert_eq!(format_tenths(5), "0.5");
        assert_eq!(format_tenths(170), "17.0");
    }
}
