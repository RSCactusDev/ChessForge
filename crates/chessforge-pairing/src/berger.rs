//! FIDE Berger tables (Handbook C.05, Annex 1).

/// The Berger table for `players` players: one entry per round, each a list of
/// `(white, black)` start-number pairs in board order.
///
/// With an odd number of players the table for `players + 1` is used, and the
/// highest number counts as the bye ("Where there is an odd number of players,
/// the highest number counts as a bye.").
///
/// Construction (checked against every table printed by FIDE in
/// `fixtures/berger/fide-c05-annex1.txt`):
/// - with `n` the even table size, round 1 is `1-n, 2-(n-1), …, n/2-(n/2+1)`;
/// - each following round keeps the board positions and colors of the previous one,
///   adds `n/2` (mod `n-1`, within `1..n-1`) to every number except `n`,
///   and swaps the colors of the game with `n`.
pub fn berger_table(players: u16) -> Vec<Vec<(u16, u16)>> {
    if players < 2 {
        return Vec::new();
    }
    let n = players + players % 2;
    let half = n / 2;
    let shift = |x: u16| {
        if x == n {
            n
        } else {
            (x - 1 + half) % (n - 1) + 1
        }
    };

    let mut round: Vec<(u16, u16)> = (1..=half).map(|i| (i, n + 1 - i)).collect();
    let mut table = Vec::with_capacity(usize::from(n - 1));
    for _ in 1..n {
        let next = round
            .iter()
            .map(|&(white, black)| {
                let (w, b) = (shift(white), shift(black));
                if white == n || black == n {
                    (b, w)
                } else {
                    (w, b)
                }
            })
            .collect();
        table.push(std::mem::replace(&mut round, next));
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    const FIDE_TABLES: &str = include_str!("../../../fixtures/berger/fide-c05-annex1.txt");

    /// Parses the fixture: `players N` headers followed by `R: w-b, w-b, …` lines.
    fn parse_fide_tables() -> BTreeMap<u16, Vec<Vec<(u16, u16)>>> {
        let mut tables = BTreeMap::new();
        let mut current = None;
        for line in FIDE_TABLES.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(n) = line.strip_prefix("players ") {
                let n: u16 = n.parse().unwrap();
                tables.insert(n, Vec::new());
                current = Some(n);
                continue;
            }
            let (_, games) = line.split_once(':').unwrap();
            let round = games
                .split(',')
                .map(|game| {
                    let (w, b) = game.trim().split_once('-').unwrap();
                    (w.parse().unwrap(), b.parse().unwrap())
                })
                .collect();
            tables.get_mut(&current.unwrap()).unwrap().push(round);
        }
        tables
    }

    #[test]
    fn fixture_has_all_fide_tables() {
        let tables = parse_fide_tables();
        assert_eq!(
            tables.keys().copied().collect::<Vec<_>>(),
            [4, 6, 8, 10, 12, 14, 16]
        );
        for (n, table) in &tables {
            assert_eq!(table.len(), usize::from(n - 1), "rounds for {n}");
        }
    }

    #[test]
    fn matches_every_fide_table() {
        for (n, expected) in parse_fide_tables() {
            assert_eq!(berger_table(n), expected, "{n} players");
            // An odd count uses the table of the next even number.
            assert_eq!(berger_table(n - 1), expected, "{} players", n - 1);
        }
    }

    #[test]
    fn two_players() {
        assert_eq!(berger_table(2), [[(1, 2)]]);
    }

    #[test]
    fn fewer_than_two_players_have_no_table() {
        assert!(berger_table(0).is_empty());
        assert!(berger_table(1).is_empty());
    }
}
