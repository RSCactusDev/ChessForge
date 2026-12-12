//! Reference test: the FIDE Candidates 2026 (8 players, double round-robin, plain Berger
//! order) from `fixtures/candidates-2026/candidates-2026.txt`.

// Test code: unwrap is allowed here (see CLAUDE.md).
#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;

use chessforge_domain::{
    Color, DoubleRoundRobinOrder, GameResult, PairingSystem, Player, PlayerDetails, PlayerId,
    PlayerInput, Points, SeededPlayer, SeedingRequest, SettingsInput, StartNumber, TimeControl,
    Title, Tournament, TournamentId, TournamentPlayerId, TournamentSettings, TournamentStatus,
};
use chessforge_pairing::{Pairer, PairingRequest, RoundRobinPairer};

const FIXTURE: &str = include_str!("../../../fixtures/candidates-2026/candidates-2026.txt");

struct FixturePlayer {
    start_number: u16,
    surname: String,
    first_name: String,
    fide_id: u32,
    rating: u16,
}

struct Fixture {
    players: Vec<FixturePlayer>,
    /// Round → games as (white, black, result) in start numbers.
    rounds: BTreeMap<u16, Vec<(u16, u16, GameResult)>>,
}

fn parse() -> Fixture {
    let mut players = Vec::new();
    let mut rounds = BTreeMap::new();
    for line in FIXTURE.lines() {
        if let Some(rest) = line.strip_prefix("player ") {
            let f: Vec<&str> = rest.split('|').map(str::trim).collect();
            assert_eq!(f[1], "GM");
            let (surname, first_name) = f[2].split_once(", ").unwrap();
            players.push(FixturePlayer {
                start_number: f[0].parse().unwrap(),
                surname: surname.into(),
                first_name: first_name.into(),
                fide_id: f[3].parse().unwrap(),
                rating: f[5].parse().unwrap(),
            });
        } else if let Some(rest) = line.strip_prefix("round ") {
            let (number, games) = rest.split_once(':').unwrap();
            let games = games
                .split(',')
                .map(|g| {
                    let (pair, result) = g.trim().split_once(' ').unwrap();
                    let (w, b) = pair.split_once('-').unwrap();
                    let result = match result {
                        "1-0" => GameResult::WhiteWin,
                        "½-½" => GameResult::Draw,
                        "0-1" => GameResult::BlackWin,
                        other => panic!("unexpected result {other}"),
                    };
                    (w.parse().unwrap(), b.parse().unwrap(), result)
                })
                .collect();
            rounds.insert(number.parse().unwrap(), games);
        }
    }
    Fixture { players, rounds }
}

fn schedule(order: DoubleRoundRobinOrder) -> Vec<Vec<(u16, u16)>> {
    RoundRobinPairer::new(PairingSystem::DoubleRoundRobin, order).schedule(8)
}

fn fixture_pairings(fixture: &Fixture) -> Vec<Vec<(u16, u16)>> {
    fixture
        .rounds
        .values()
        .map(|games| games.iter().map(|&(w, b, _)| (w, b)).collect())
        .collect()
}

#[test]
fn fixture_is_complete() {
    let f = parse();
    assert_eq!(f.players.len(), 8);
    assert_eq!(f.rounds.len(), 14);
    assert!(f.rounds.values().all(|games| games.len() == 4));
}

#[test]
fn plain_berger_order_reproduces_every_round() {
    let f = parse();
    assert_eq!(
        schedule(DoubleRoundRobinOrder::PlainBerger),
        fixture_pairings(&f)
    );
}

#[test]
fn fide_recommended_order_differs_only_in_the_swapped_rounds() {
    let f = parse();
    let actual = fixture_pairings(&f);
    let recommended = schedule(DoubleRoundRobinOrder::FideRecommended);
    let differing: Vec<usize> = (0..14)
        .filter(|&i| recommended[i] != actual[i])
        .map(|i| i + 1)
        .collect();
    assert_eq!(differing, [6, 7, 13, 14]);
}

/// Plays the whole event through the domain with the real pairer and results.
#[test]
fn whole_event_plays_through_the_domain() {
    let f = parse();
    let settings = TournamentSettings::new(SettingsInput {
        name: "FIDE Candidates 2026".into(),
        place: Some("Paphos, Cyprus".into()),
        start_date: "2026-03-29".parse().unwrap(),
        end_date: "2026-04-15".parse().unwrap(),
        time_control: TimeControl::Standard,
        time_control_text: Some("120 min / 40 moves + 30 min, +30 s from move 41".into()),
        pairing_system: PairingSystem::DoubleRoundRobin,
        double_round_robin_order: DoubleRoundRobinOrder::PlainBerger,
        bye_points: Default::default(),
        tiebreaks: vec![],
    })
    .unwrap();
    let mut t = Tournament::new(TournamentId(2026), settings);

    let entry = |start_number: u16| TournamentPlayerId(i64::from(start_number));
    for p in &f.players {
        let player = Player {
            id: PlayerId(i64::from(p.fide_id)),
            details: PlayerDetails::new(PlayerInput {
                surname: p.surname.clone(),
                first_name: p.first_name.clone(),
                fide_id: Some(p.fide_id),
                standard_rating: Some(p.rating),
                title: Some(Title::GM),
                ..Default::default()
            })
            .unwrap(),
        };
        t.add_player(entry(p.start_number), &player).unwrap();
    }
    let numbers = f
        .players
        .iter()
        .map(|p| SeededPlayer {
            id: entry(p.start_number),
            start_number: StartNumber::new(p.start_number).unwrap(),
        })
        .collect();
    t.assign_start_numbers(SeedingRequest::Manual { numbers })
        .unwrap();
    t.start().unwrap();
    assert_eq!(t.round_count(), 14);

    let pairer = RoundRobinPairer::for_settings(t.settings());
    let seeded = t.seeded_players().unwrap();
    for (&number, games) in &f.rounds {
        let pairings = pairer
            .pair_round(&PairingRequest {
                round: number,
                players: &seeded,
            })
            .unwrap();
        let paired: Vec<(TournamentPlayerId, TournamentPlayerId)> =
            pairings.games.iter().map(|g| (g.white, g.black)).collect();
        let expected: Vec<_> = games
            .iter()
            .map(|&(w, b, _)| (entry(w), entry(b)))
            .collect();
        assert_eq!(paired, expected, "round {number}");

        t.add_round(pairings).unwrap();
        t.publish_round(number).unwrap();
        for (board, &(_, _, result)) in (1u16..).zip(games) {
            t.set_result(number, board, Some(result)).unwrap();
        }
        t.close_round(number).unwrap();
    }
    assert_eq!(t.status(), TournamentStatus::Finished);

    // Total points from the domain's results (standings proper come in Stage D).
    let mut totals: BTreeMap<i64, Points> = BTreeMap::new();
    for round in t.rounds() {
        for (board, game) in (1u16..).zip(round.games()) {
            let result = round.result(board).unwrap();
            *totals.entry(game.white.0).or_default() += result.points(Color::White);
            *totals.entry(game.black.0).or_default() += result.points(Color::Black);
        }
    }
    let half_points: Vec<(i64, u32)> = totals
        .into_iter()
        .map(|(id, p)| (id, p.half_points()))
        .collect();
    // Sindarov 10, Bluebaum 6, Praggnanandhaa 6, Caruana 7½, Nakamura 6½, Giri 8½,
    // Wei 7, Esipenko 4½ — totalled independently from the source spreadsheet.
    assert_eq!(
        half_points,
        [
            (1, 20),
            (2, 12),
            (3, 12),
            (4, 15),
            (5, 13),
            (6, 17),
            (7, 14),
            (8, 9)
        ]
    );
}
