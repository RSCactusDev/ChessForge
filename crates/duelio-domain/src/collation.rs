//! Lithuanian name sorting that matches the frontend's `Intl.Collator('lt')`.
//!
//! Like ICU's Lithuanian collation:
//! - č, š, ž are separate letters, sorted right after c, s, z;
//! - ą, ę, ė, į, ų, ū and y are variants of a, e, i, u (y of i): they only decide
//!   the order when the words are otherwise equal (i < į < y, e < ę < ė, u < ų < ū);
//! - common foreign letters with accents (ä, ö, ü, é, ł, …) are variants of their base letter;
//! - case only matters last, lower case first;
//! - spaces and punctuation sort before digits, digits before letters.
//!
//! Characters outside Latin (e.g. Cyrillic) sort after all Latin letters by code point.

use std::cmp::Ordering;

/// Compares two strings in Lithuanian alphabetical order.
pub fn compare_lt(a: &str, b: &str) -> Ordering {
    let (ka, kb) = (keys(a), keys(b));
    let level = |f: fn(&Key) -> u32| {
        ka.iter()
            .map(f)
            .collect::<Vec<_>>()
            .cmp(&kb.iter().map(f).collect::<Vec<_>>())
    };
    level(|k| k.primary)
        .then_with(|| level(|k| k.secondary))
        .then_with(|| level(|k| k.tertiary))
}

#[derive(Debug, Clone, Copy)]
struct Key {
    primary: u32,
    secondary: u32,
    tertiary: u32,
}

const LETTERS: u32 = 1_000_000;
const OTHER: u32 = 2_000_000;

fn keys(s: &str) -> Vec<Key> {
    s.chars().flat_map(key).collect()
}

fn key(c: char) -> Vec<Key> {
    let lower = c.to_lowercase().next().unwrap_or(c);
    let tertiary = u32::from(c != lower);

    if c.is_whitespace() {
        return vec![Key {
            primary: 1,
            secondary: 0,
            tertiary,
        }];
    }
    if !c.is_alphanumeric() {
        return vec![Key {
            primary: 10 + c as u32,
            secondary: 0,
            tertiary,
        }];
    }
    if let Some(digit) = c.to_digit(10) {
        return vec![Key {
            primary: 500_000 + digit,
            secondary: 0,
            tertiary,
        }];
    }
    // ß expands to "ss", as in ICU.
    if lower == 'ß' {
        let s = latin('s', 0, 0);
        return vec![Key { secondary: 1, ..s }, Key { secondary: 1, ..s }];
    }
    match base_letter(lower) {
        Some((base, variant)) => vec![latin(base, variant, tertiary)],
        None => vec![Key {
            primary: OTHER + lower as u32,
            secondary: 0,
            tertiary,
        }],
    }
}

/// Key for a Latin letter: primary from the base letter (with č, š, ž as their own
/// letters right after c, s, z), secondary from the variant.
fn latin(base: char, variant: u32, tertiary: u32) -> Key {
    let (letter, separate) = match base {
        'č' => ('c', 1),
        'š' => ('s', 1),
        'ž' => ('z', 1),
        other => (other, 0),
    };
    Key {
        primary: LETTERS + (letter as u32 - 'a' as u32) * 2 + separate,
        secondary: variant,
        tertiary,
    }
}

/// Lower-case letter → (base letter, variant rank). Variant 0 = the plain letter.
fn base_letter(c: char) -> Option<(char, u32)> {
    let mapped = match c {
        'a'..='z' if c != 'y' => (c, 0),
        // Lithuanian: y is a variant of i, after į.
        'y' => ('i', 2),
        'ą' => ('a', 1),
        'ę' => ('e', 1),
        'ė' => ('e', 2),
        'į' => ('i', 1),
        'ų' => ('u', 1),
        'ū' => ('u', 2),
        'č' | 'š' | 'ž' => (c, 0),
        // Common foreign letters: variants of their base letter.
        'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ā' | 'ă' => ('a', 3),
        'ć' | 'ç' => ('c', 3),
        'ď' | 'đ' => ('d', 3),
        'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ě' => ('e', 3),
        'ģ' | 'ğ' => ('g', 3),
        'í' | 'ì' | 'î' | 'ï' | 'ī' | 'ı' => ('i', 3),
        'ķ' => ('k', 3),
        'ļ' | 'ł' | 'ľ' => ('l', 3),
        'ń' | 'ñ' | 'ņ' | 'ň' => ('n', 3),
        'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ō' | 'ő' => ('o', 3),
        'ř' => ('r', 3),
        'ś' | 'ş' => ('s', 3),
        'ť' => ('t', 3),
        'ú' | 'ù' | 'û' | 'ü' | 'ů' | 'ű' => ('u', 3),
        'ý' | 'ÿ' => ('i', 3),
        'ź' | 'ż' => ('z', 3),
        _ => return None,
    };
    Some(mapped)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Expected order produced by `[...].sort(new Intl.Collator("lt").compare)` in Node
    /// (ICU), so Rust and the frontend sort names the same way.
    const INTL_LT_ORDER: &[&str] = &[
        "Abromaitis",
        "Azuolas",
        "Ąžuolas",
        "Cepas",
        "Čepas",
        "Dagys",
        "Egle",
        "Eglė",
        "Ęglė",
        "Ėglė",
        "Ila",
        "Įla",
        "Yla",
        "Įvairus",
        "Ivanauskas",
        "Yvanauskas",
        "Ivanov",
        "Jonas",
        "Mueller",
        "Müller",
        "Oberg",
        "Öberg",
        "Pakalnis",
        "Quinn",
        "Sabonis",
        "Simkus",
        "Šaulys",
        "Šimkus",
        "Tamošiūnas",
        "Usas",
        "Ųsas",
        "Ūsas",
        "Vabalas",
        "van Dijk",
        "Van Dijk",
        "Wolf",
        "Xu",
        "Zubrus",
        "zukas",
        "Zukas",
        "Žemaitis",
        "Žukas",
    ];

    #[test]
    fn matches_intl_collator_lt() {
        let mut names = INTL_LT_ORDER.to_vec();
        names.reverse();
        names.sort_by(|a, b| compare_lt(a, b));
        assert_eq!(names, INTL_LT_ORDER);
    }

    #[test]
    fn equal_strings_are_equal() {
        assert_eq!(compare_lt("Žukas", "Žukas"), Ordering::Equal);
    }

    #[test]
    fn separate_letters_come_after_the_whole_base_letter() {
        // "Šaulys" sorts after every s-word, even "Szymański".
        assert_eq!(compare_lt("Szymański", "Šaulys"), Ordering::Less);
        assert_eq!(compare_lt("Cz", "Ča"), Ordering::Less);
    }

    #[test]
    fn shorter_prefix_first() {
        assert_eq!(compare_lt("Jonas", "Jonaitis"), Ordering::Greater);
        assert_eq!(compare_lt("Jon", "Jonas"), Ordering::Less);
    }
}
