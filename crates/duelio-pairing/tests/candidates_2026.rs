//! Reference test: the FIDE Candidates 2026 (8 players, double round-robin, plain Berger
//! order) from `fixtures/candidates-2026/candidates-2026.txt`.

// Test code: unwrap is allowed here (see CLAUDE.md).
#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;

use duelio_domain::{
    Color, DoubleRoundRobinOrder, GameResult, PairingSystem, Player, PlayerDetails, PlayerId,
    PlayerInput, Points, RoundColor, SeededPlayer, SeedingRequest, SettingsInput, StartNumber,
    Tiebreak, TiebreakOrder, TiebreakValue, TimeControl, Title, Tournament, TournamentId,
    TournamentPlayerId, TournamentSettings, TournamentStatus,
};
use duelio_pairing::{Pairer, PairingRequest, RoundRobinPairer};

const FIXTURE: &str = include_str!("../../../fixtures/candidates-2026/candidates-2026.txt");

struct FixturePlayer {
    start_number: u16,
    surname: String,
    first_name: String,
    fide_id: u32,
    rating: u16,
}

/// A line of the chess-results final ranking.
struct FixtureRanking {
    /// TB4: performance rating.
    performance: i32,
    start_number: u16,
    half_points: u32,
    /// TB1: Sonneborn-Berger, in quarter-points.
    sonneborn_berger: u32,
    /// TB2: number of wins.
    wins: u32,
}

struct Fixture {
    players: Vec<FixturePlayer>,
    /// (player, round, opponent, change in hundredths of a rating point).
    rating_changes: Vec<(u16, u16, u16, i32)>,
    /// Best first.
    ranking: Vec<FixtureRanking>,
    /// Round → games as (white, black, result) in start numbers.
    rounds: BTreeMap<u16, Vec<(u16, u16, GameResult)>>,
}

fn parse() -> Fixture {
    let mut players = Vec::new();
    let mut ranking = Vec::new();
    let mut rating_changes = Vec::new();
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
        } else if let Some(rest) = line.strip_prefix("ranking ") {
            let f: Vec<&str> = rest.split('|').map(str::trim).collect();
            ranking.push(FixtureRanking {
                start_number: f[1].parse().unwrap(),
                half_points: quarters(f[2]) / 2,
                sonneborn_berger: quarters(f[3]),
                wins: f[4].parse().unwrap(),
                performance: f[6].parse().unwrap(),
            });
        } else if let Some(rest) = line.strip_prefix("rating-change ") {
            let f: Vec<&str> = rest.split('|').map(str::trim).collect();
            let change: String = f[3].chars().filter(|&c| c != '.').collect();
            rating_changes.push((
                f[0].parse().unwrap(),
                f[1].parse().unwrap(),
                f[2].parse().unwrap(),
                change.parse().unwrap(),
            ));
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
    Fixture {
        players,
        rating_changes,
        ranking,
        rounds,
    }
}

/// "64.75" → 259 quarter-points (no floats).
fn quarters(decimal: &str) -> u32 {
    let (whole, fraction) = decimal.split_once('.').unwrap_or((decimal, "0"));
    let fraction = match fraction {
        "0" => 0,
        "25" => 1,
        "5" => 2,
        "75" => 3,
        other => panic!("unexpected fraction {other}"),
    };
    whole.parse::<u32>().unwrap() * 4 + fraction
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
fn play_event(f: &Fixture) -> Tournament {
    let settings = TournamentSettings::new(SettingsInput {
        mixed_games: false,
        chess960: None,
        name: "FIDE Candidates 2026".into(),
        place: Some("Paphos, Cyprus".into()),
        start_date: "2026-03-29".parse().unwrap(),
        end_date: "2026-04-15".parse().unwrap(),
        time_control: TimeControl::Standard,
        time_control_text: Some("120 min / 40 moves + 30 min, +30 s from move 41".into()),
        pairing_system: PairingSystem::DoubleRoundRobin,
        double_round_robin_order: DoubleRoundRobinOrder::PlainBerger,
        bye_points: Default::default(),
        tiebreaks: TiebreakOrder::round_robin_default().as_slice().to_vec(),
        swiss: Default::default(),
        rated_locally: true,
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
                trf: None,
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
    t
}

#[test]
fn whole_event_plays_through_the_domain() {
    let t = play_event(&parse());

    // Total points straight from the results, independent of the standings code.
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

/// Our standings against the chess-results final ranking: order, points,
/// Sonneborn-Berger (TB1) and wins (TB2) for every player.
#[test]
fn final_ranking_matches_chess_results() {
    let f = parse();
    let standings = play_event(&f).standings().unwrap();
    assert_eq!(standings.after_round, 14);
    assert!(standings.annulled.is_empty());
    assert_eq!(standings.ranked.len(), f.ranking.len());

    for (ours, theirs) in standings.ranked.iter().zip(&f.ranking) {
        let n = theirs.start_number;
        assert_eq!(ours.player, TournamentPlayerId(i64::from(n)), "rank of {n}");
        assert!(!ours.is_shared(), "{n}");
        assert_eq!(
            ours.points.half_points(),
            theirs.half_points,
            "points of {n}"
        );
        let value = |tiebreak| {
            ours.tiebreaks
                .iter()
                .find(|t| t.tiebreak == tiebreak)
                .and_then(|t| t.value)
        };
        assert_eq!(
            value(Tiebreak::SonnebornBerger),
            Some(TiebreakValue::QuarterPoints(theirs.sonneborn_berger)),
            "SB of {n}"
        );
        assert_eq!(
            value(Tiebreak::Wins),
            Some(TiebreakValue::Count(theirs.wins)),
            "wins of {n}"
        );
    }

    // Koya isn't in the export: values from an independent calculation (threshold 7
    // of 14; Wei, on exactly 7, counts). In ranking order.
    let koya: Vec<u32> = standings
        .ranked
        .iter()
        .map(|r| match r.tiebreaks[3].value {
            Some(TiebreakValue::Points(p)) => p.half_points(),
            other => panic!("unexpected Koya value {other:?}"),
        })
        .collect();
    assert_eq!(koya, [8, 7, 5, 4, 7, 6, 6, 3]);

    // Bluebaum (2) and Praggnanandhaa (3), both on 6, drew both games: direct
    // encounter can't separate them (average ½ each), SB does (42 vs 40).
    let de = |n: i64| {
        standings
            .ranked
            .iter()
            .find(|r| r.player.0 == n)
            .and_then(|r| r.tiebreaks[0].value)
    };
    assert_eq!(de(2), Some(TiebreakValue::QuarterPoints(2)));
    assert_eq!(de(3), Some(TiebreakValue::QuarterPoints(2)));
    assert_eq!(de(1), None);
}

#[test]
fn final_standings_snapshot() {
    let f = parse();
    let t = play_event(&f);
    let standings = t.standings().unwrap();
    let mut text = String::from("Pl  No  Name                    Pts    DE     SB   WIN  KS\n");
    for r in &standings.ranked {
        let player = t.player(r.player).unwrap();
        let show = |v: Option<TiebreakValue>| match v {
            None => "-".to_string(),
            Some(TiebreakValue::Points(p)) => half(p.half_points()),
            Some(TiebreakValue::QuarterPoints(q)) => quarter(q),
            Some(TiebreakValue::Count(c)) => c.to_string(),
        };
        let place = if r.is_shared() {
            format!("{}-{}", r.place, r.place_to)
        } else {
            r.place.to_string()
        };
        let values: Vec<String> = r.tiebreaks.iter().map(|t| show(t.value)).collect();
        text.push_str(&format!(
            "{place:<3} {:<3} {:<23} {:<5} {:>3} {:>6} {:>4} {:>3}\n",
            player.start_number.unwrap().get(),
            format!("{}, {}", player.surname, player.first_name),
            half(r.points.half_points()),
            values[0],
            values[1],
            values[2],
            values[3],
        ));
    }
    insta::assert_snapshot!(text);
}

/// Scores as shown in the app: `3½`, `½`, `64¾`.
fn quarter(quarters: u32) -> String {
    let fraction = ["", "¼", "½", "¾"][usize::try_from(quarters % 4).unwrap()];
    match (quarters / 4, fraction) {
        (0, f) if !f.is_empty() => f.to_string(),
        (whole, f) => format!("{whole}{f}"),
    }
}

fn half(half_points: u32) -> String {
    quarter(half_points * 2)
}

/// Rating changes against the chess-results player page (Sindarov, every game) and
/// performance ratings against the final ranking's TB4 (every player).
#[test]
fn rating_changes_and_performance_match_chess_results() {
    let f = parse();
    let t = play_event(&f);
    let reports = t.rating_reports().unwrap();
    let report = |n: u16| {
        reports
            .iter()
            .find(|r| r.player == TournamentPlayerId(i64::from(n)))
            .unwrap()
    };

    let sindarov = report(1);
    assert_eq!(sindarov.k_factor.map(|k| k.get()), Some(10));
    let ours: Vec<(u16, u16, u16, i32)> = sindarov
        .games
        .iter()
        .map(|g| {
            let opponent = u16::try_from(g.opponent.0).unwrap();
            (1, g.round, opponent, g.change.unwrap())
        })
        .collect();
    assert_eq!(ours, f.rating_changes);
    assert_eq!(sindarov.change, Some(31));

    for ranking in &f.ranking {
        assert_eq!(
            report(ranking.start_number).performance,
            Some(ranking.performance),
            "performance of {}",
            ranking.start_number
        );
    }
}

#[test]
fn color_history_shows_the_triples_of_the_plain_berger_order() {
    let t = play_event(&parse());
    let h = t.color_history();
    let mut text = String::new();
    for row in &h.rows {
        let player = t.player(row.player).unwrap();
        let letters: String = row
            .cells
            .iter()
            .map(|c| match (c.color, c.in_long_run) {
                (RoundColor::White, false) => 'W',
                (RoundColor::Black, false) => 'B',
                (RoundColor::White, true) => 'w',
                (RoundColor::Black, true) => 'b',
                _ => '.',
            })
            .collect();
        text.push_str(&format!(
            "{:>2} {:<15} {} {} | {}W {}B longest {}\n",
            player.start_number.unwrap().get(),
            player.surname,
            &letters[..7],
            &letters[7..],
            row.whites,
            row.blacks,
            row.longest_run
        ));
    }
    insta::assert_snapshot!(text);
}
