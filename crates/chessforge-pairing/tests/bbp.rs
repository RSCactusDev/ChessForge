//! `BbpPairer` running the real bbpPairings build from `apps/desktop/binaries/`
//! (made by `scripts/build-bbppairings.sh`).

// Test code: unwrap is allowed here (see CLAUDE.md).
#![allow(clippy::unwrap_used)]

use std::collections::HashSet;
use std::path::PathBuf;

use chessforge_domain::{RoundPairings, SeededPlayer, StartNumber, TournamentPlayerId};
use chessforge_pairing::{BbpPairer, Pairer, PairingError, PairingRequest, parse_bbp_output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn program() -> PathBuf {
    let triple = if cfg!(target_arch = "aarch64") {
        "aarch64-apple-darwin"
    } else {
        "x86_64-apple-darwin"
    };
    let path = root().join(format!("apps/desktop/binaries/bbpPairings-{triple}"));
    assert!(
        path.exists(),
        "{} is missing: run scripts/build-bbppairings.sh",
        path.display()
    );
    path
}

fn players(n: u16) -> Vec<SeededPlayer> {
    (1..=n)
        .map(|i| SeededPlayer {
            id: TournamentPlayerId(i64::from(i) * 10),
            start_number: StartNumber::new(i).unwrap(),
        })
        .collect()
}

fn fixture(name: &str) -> String {
    std::fs::read_to_string(root().join("fixtures").join(name)).unwrap()
}

fn pair(file: &str, round: u16, rounds: u16, n: u16) -> Result<RoundPairings, PairingError> {
    let trf = fixture(file);
    BbpPairer::new(program(), rounds).pair_round(&PairingRequest {
        round,
        players: &players(n),
        trf: Some(&trf),
    })
}

/// Upstream's Dutch 2025 reference cases give the expected pairings.
#[test]
fn matches_the_dutch_2025_reference_cases() {
    for (case, round, rounds, n) in [("dutch_2025_C5", 3, 5, 6), ("dutch_2025_C9", 2, 3, 5)] {
        let expected = parse_bbp_output(
            &fixture(&format!("bbppairings/{case}.expected")),
            &players(n),
        )
        .unwrap();
        let got = pair(&format!("bbppairings/{case}.trf"), round, rounds, n).unwrap();
        assert_eq!(got, expected, "{case}");
    }
}

/// The hand-made Swiss fixture (accented names, every bye code) pairs round 4:
/// everyone once, no rematch, and the bye to a player who hasn't had one.
#[test]
fn pairs_the_swiss_example() {
    let p = pair("trf/swiss-example.trf", 4, 5, 5).unwrap();
    let id = |n: i64| TournamentPlayerId(n * 10);
    let pairs: Vec<(i64, i64)> = p
        .games
        .iter()
        .map(|g| (g.white.0 / 10, g.black.0 / 10))
        .collect();
    assert_eq!(pairs, [(1, 5), (3, 4)]);
    assert_eq!(p.bye, Some(id(2)));

    let played: HashSet<(i64, i64)> = [(1, 4), (2, 5), (1, 3), (4, 5), (1, 2), (3, 5)]
        .into_iter()
        .flat_map(|(a, b)| [(a, b), (b, a)])
        .collect();
    assert!(pairs.iter().all(|pair| !played.contains(pair)), "rematch");
    let mut seen: Vec<i64> = pairs.iter().flat_map(|&(a, b)| [a, b]).collect();
    seen.extend(p.bye.map(|b| b.0 / 10));
    seen.sort_unstable();
    assert_eq!(seen, [1, 2, 3, 4, 5]);
}

#[test]
fn reports_why_it_couldnt_pair() {
    // A file bbpPairings refuses: a player line with an impossible opponent.
    let bad = "012 Bad\n001    1      A, B                                                               0.0    1  0009 w 1\n001    2      C, D                                                               0.0    2\nXXR 3\n";
    let refused = BbpPairer::new(program(), 3).pair_round(&PairingRequest {
        round: 2,
        players: &players(2),
        trf: Some(bad),
    });
    assert_eq!(refused.unwrap_err(), PairingError::InvalidTournamentFile);

    // Two players who already met can't be paired again: no valid pairing.
    let met = "012 Met\n001    1      A, B                                                               1.0    1     2 w 1\n001    2      C, D                                                               0.0    2     1 b 0\nXXR 3\n";
    let none = BbpPairer::new(program(), 3).pair_round(&PairingRequest {
        round: 2,
        players: &players(2),
        trf: Some(met),
    });
    assert_eq!(none.unwrap_err(), PairingError::NoValidPairing);
}
