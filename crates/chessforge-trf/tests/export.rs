//! TRF export from real tournaments, and round trips of the TRF fixtures.

// Test code: unwrap is allowed here (see CLAUDE.md).
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;

use chessforge_domain::{
    BoardPairing, ByePoints, DoubleRoundRobinOrder, GameResult, PairingSystem, Player,
    PlayerDetails, PlayerId, PlayerInput, RoundPairings, SeededPlayer, SeedingRequest,
    SettingsInput, Sex, StartNumber, Tiebreak, TimeControl, Title, Tournament, TournamentId,
    TournamentPlayerId, TournamentSettings, WithdrawalTreatment,
};
use chessforge_trf::{ExportError, TrfFile, TrfResult, export};

fn tid(n: u16) -> TournamentPlayerId {
    TournamentPlayerId(i64::from(n) * 10)
}

/// Rounds as (white, black, result) by start number, with the bye.
type Rounds = Vec<(Vec<(u16, u16, Option<GameResult>)>, Option<u16>)>;

fn settings(name: &str, system: PairingSystem) -> SettingsInput {
    SettingsInput {
        mixed_games: false,
        name: name.into(),
        place: None,
        start_date: "2026-03-29".parse().unwrap(),
        end_date: "2026-04-15".parse().unwrap(),
        time_control: TimeControl::Standard,
        time_control_text: Some("120 min / 40 moves + 30 min + 30 s".into()),
        pairing_system: system,
        double_round_robin_order: DoubleRoundRobinOrder::default(),
        bye_points: ByePoints::One,
        tiebreaks: vec![Tiebreak::DirectEncounter, Tiebreak::SonnebornBerger],
        swiss: Default::default(),
        rated_locally: true,
    }
}

fn draft(settings: SettingsInput, players: &[PlayerInput]) -> Tournament {
    let mut t = Tournament::new(TournamentId(1), TournamentSettings::new(settings).unwrap());
    for (n, input) in (1u16..).zip(players) {
        let details = PlayerDetails::new(input.clone()).unwrap();
        t.add_player(
            tid(n),
            &Player {
                id: PlayerId(i64::from(n)),
                details,
            },
        )
        .unwrap();
    }
    t
}

fn start(t: &mut Tournament) {
    let n = u16::try_from(t.players().len()).unwrap();
    let numbers = (1..=n)
        .map(|i| SeededPlayer {
            id: tid(i),
            start_number: StartNumber::new(i).unwrap(),
        })
        .collect();
    t.assign_start_numbers(SeedingRequest::Manual { numbers })
        .unwrap();
    t.start().unwrap();
}

/// Plays rounds `from..to` (0-based): pairs, publishes, enters results the
/// withdrawals haven't decided, and closes each round.
fn play(t: &mut Tournament, rounds: &Rounds, from: usize, to: usize) {
    for (i, (games, bye)) in rounds.iter().enumerate().take(to).skip(from) {
        let number = u16::try_from(i + 1).unwrap();
        t.add_round(RoundPairings {
            games: games
                .iter()
                .map(|&(w, b, _)| BoardPairing {
                    white: tid(w),
                    black: tid(b),
                })
                .collect(),
            bye: bye.map(tid),
        })
        .unwrap();
        t.publish_round(number).unwrap();
        for (board, &(_, _, result)) in (1u16..).zip(games) {
            let game = t.round(number).unwrap().game(board).unwrap().clone();
            if let (Some(result), false) = (result, t.set_by_withdrawal(number, &game)) {
                t.set_result(number, board, Some(result)).unwrap();
            }
        }
        t.close_round(number).unwrap();
    }
}

fn result(text: &str) -> GameResult {
    match text {
        "1-0" => GameResult::WhiteWin,
        "½-½" => GameResult::Draw,
        "0-1" => GameResult::BlackWin,
        other => panic!("unexpected result {other}"),
    }
}

fn fixture(path: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures")
            .join(path),
    )
    .unwrap()
}

/// The 2026 Candidates, all 14 rounds played and closed.
fn candidates() -> Tournament {
    candidates_with(14)
}

/// The 2026 Candidates with `closed` rounds played and closed, and the next one
/// paired but still open.
fn candidates_with(closed: usize) -> Tournament {
    let text = fixture("candidates-2026/candidates-2026.txt");
    let mut players = Vec::new();
    let mut rounds: Rounds = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("player ") {
            let f: Vec<&str> = rest.split(" | ").collect();
            let (surname, first_name) = f[2].split_once(", ").unwrap();
            players.push(PlayerInput {
                surname: surname.into(),
                first_name: first_name.into(),
                title: (f[1] == "GM").then_some(Title::GM),
                fide_id: Some(f[3].parse().unwrap()),
                standard_rating: Some(f[5].parse().unwrap()),
                sex: Some(Sex::Male),
                ..Default::default()
            });
        } else if let Some(rest) = line.strip_prefix("round ") {
            let (_, games) = rest.split_once(": ").unwrap();
            let games = games
                .split(", ")
                .map(|g| {
                    let (pair, r) = g.split_once(' ').unwrap();
                    let (w, b) = pair.split_once('-').unwrap();
                    (w.parse().unwrap(), b.parse().unwrap(), Some(result(r)))
                })
                .collect();
            rounds.push((games, None));
        }
    }
    let mut t = draft(
        SettingsInput {
            name: "FIDE Candidates Tournament 2026".into(),
            place: Some("Paphos".into()),
            double_round_robin_order: DoubleRoundRobinOrder::PlainBerger,
            ..settings("", PairingSystem::DoubleRoundRobin)
        },
        &players,
    );
    start(&mut t);
    play(&mut t, &rounds, 0, closed);
    if let Some((games, _)) = rounds.get(closed) {
        t.add_round(RoundPairings {
            games: games
                .iter()
                .map(|&(w, b, _)| BoardPairing {
                    white: tid(w),
                    black: tid(b),
                })
                .collect(),
            bye: None,
        })
        .unwrap();
    }
    t
}

/// A 5-player club event: byes, a withdrawal with games annulled (player 5,
/// from round 3) and one with the remaining games forfeited (player 4, from
/// round 4), Lithuanian names, an unrated player.
fn club_event() -> Tournament {
    let player = |s: &str, f: &str, rating, birth_year, sex| PlayerInput {
        surname: s.into(),
        first_name: f.into(),
        standard_rating: rating,
        birth_year,
        sex: Some(sex),
        ..Default::default()
    };
    let mut players = vec![
        player("Žemaitytė", "Ūla", Some(2105), Some(2004), Sex::Female),
        player("Čiurlionis", "Ąžuolas", Some(1987), None, Sex::Male),
        player("Šėmė", "Įeva", Some(1840), Some(1999), Sex::Female),
        player("Ėrikas", "Jonas", None, None, Sex::Male),
        player("Petraitis", "Petras", Some(1650), Some(1961), Sex::Male),
    ];
    players[0].title = Some(Title::WFM);
    players[0].fide_id = Some(12_345_678);
    let mut t = draft(
        SettingsInput {
            name: "Vilniaus žiemos taurė".into(),
            place: Some("Šiauliai".into()),
            start_date: "2026-12-05".parse().unwrap(),
            end_date: "2026-12-06".parse().unwrap(),
            time_control_text: Some("15 min + 10 s".into()),
            bye_points: ByePoints::Half,
            ..settings("", PairingSystem::SingleRoundRobin)
        },
        &players,
    );
    start(&mut t);
    use GameResult::*;
    let rounds: Rounds = vec![
        (vec![(2, 5, Some(Draw)), (3, 4, Some(WhiteWin))], Some(1)),
        (
            vec![(1, 5, Some(WhiteWin)), (4, 2, Some(BlackWin))],
            Some(3),
        ),
        (vec![(2, 1, Some(Draw)), (5, 3, None)], Some(4)),
        (vec![(1, 3, Some(Draw)), (4, 5, None)], Some(2)),
        (vec![(3, 2, Some(BlackWin)), (4, 1, None)], Some(5)),
    ];
    play(&mut t, &rounds, 0, 2);
    t.withdraw(tid(5), WithdrawalTreatment::Annul).unwrap();
    play(&mut t, &rounds, 2, 3);
    t.withdraw(tid(4), WithdrawalTreatment::ForfeitRemaining)
        .unwrap();
    play(&mut t, &rounds, 3, 5);
    // A correction after the event: round 1, board 2 was really a draw.
    t.correct_result(
        1,
        2,
        Draw,
        "Scoresheet checked",
        "2026-12-06T18:00:00Z".parse().unwrap(),
    )
    .unwrap();
    t
}

#[test]
fn candidates_export() {
    let trf = export(&candidates()).unwrap();
    insta::assert_snapshot!(trf.to_string().replace("\r\n", "\n"));
}

#[test]
fn club_event_export() {
    let trf = export(&club_event()).unwrap();
    insta::assert_snapshot!(trf.to_string().replace("\r\n", "\n"));
}

#[test]
fn club_event_codes() {
    let trf = export(&club_event()).unwrap();
    let p: Vec<_> = trf.players().collect();
    let codes = |n: usize| -> String {
        p[n].rounds
            .iter()
            .map(|r| r.result.map_or(' ', TrfResult::code))
            .collect()
    };
    // Rounds 1–5. Byes are U. Player 5 withdrew with games annulled from round
    // 3: not paired (Z) from then on, and neither are their opponents in those
    // rounds; their earlier games stay. Round 1, board 2 is the corrected draw.
    assert_eq!(codes(0), "U1==+");
    assert_eq!(codes(1), "=1=U1");
    assert_eq!(codes(2), "=UZ=0");
    // Player 4 withdrew from round 4 with the rest forfeited.
    assert_eq!(codes(3), "=0UZ-");
    assert_eq!(codes(4), "=0ZZZ");
    // Points are the sum of the codes, with the bye worth ½ here.
    let points: Vec<_> = p.iter().map(|p| p.points_tenths.unwrap()).collect();
    assert_eq!(points, [35, 35, 15, 10, 5]);
    // Annulled players have no rank.
    assert_eq!(p[4].rank, None);
}

#[test]
fn exports_only_closed_rounds() {
    let draft = draft(settings("Draft", PairingSystem::SingleRoundRobin), &[]);
    assert_eq!(export(&draft).unwrap_err(), ExportError::NotStarted);
    // Round 14 paired but not closed: not written.
    let open = candidates_with(13);
    assert_eq!(open.rounds().len(), 14);
    assert!(
        export(&open)
            .unwrap()
            .players()
            .all(|p| p.rounds.len() == 13)
    );
}

#[test]
fn export_reads_back_the_same() {
    for t in [candidates(), club_event()] {
        let trf = export(&t).unwrap();
        assert_eq!(TrfFile::parse(&trf.to_string()).unwrap(), trf);
    }
}

/// Every `.trf` fixture is read and written back byte for byte.
#[test]
fn trf_fixtures_round_trip() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/trf");
    let mut count = 0;
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "trf") {
            let text = fs::read_to_string(&path).unwrap();
            let trf = TrfFile::parse(&text).unwrap();
            assert_eq!(trf.to_string(), text, "{}", path.display());
            count += 1;
        }
    }
    assert!(count >= 2, "expected TRF fixtures");
}

/// The hand-made Swiss fixture is read field by field.
#[test]
fn reads_the_swiss_example() {
    let trf = TrfFile::parse(&fixture("trf/swiss-example.trf")).unwrap();
    assert_eq!(
        trf.tournament_value("012"),
        Some("Kauno atviras greitųjų šachmatų turnyras")
    );
    let p: Vec<_> = trf.players().collect();
    assert_eq!(p.len(), 5);
    assert_eq!(
        (p[1].title.as_str(), p[1].name.as_str()),
        ("WGM", "Šarkė, Rūta")
    );
    assert_eq!(p[3].federation, "LAT");
    assert_eq!(p[0].fide_id, Some(12_800_023));
    assert_eq!(p[4].rating, None);
    assert_eq!(p[2].points_tenths, Some(20));
    let codes = |n: usize| -> String {
        p[n].rounds
            .iter()
            .map(|r| r.result.map_or(' ', TrfResult::code))
            .collect()
    };
    assert_eq!(
        [codes(0), codes(1), codes(2), codes(3), codes(4)],
        ["1=+", "1H-", "U=D", "00F", "01D"]
    );
    assert_eq!(p[2].rounds[0].opponent, None);
    assert_eq!(p[0].rounds[2].opponent, Some(2));
    // Round dates and extension lines are kept as they are.
    let text = trf.to_string();
    assert!(text.contains("\r\nXXR 5\r\n"));
    assert!(text.lines().any(|l| l.starts_with("132 ")));
}

/// Requested ½-point byes are written as H, known absences as Z, and count in
/// the points column.
#[test]
fn absences_are_written_as_h_and_z() {
    use chessforge_domain::{Absence, AbsenceKind};
    let players: Vec<PlayerInput> = (1..=5)
        .map(|n| PlayerInput {
            surname: format!("Žaidėjas {n}"),
            first_name: "Jonas".into(),
            ..Default::default()
        })
        .collect();
    // Players are only left out in a Swiss: 3 rounds here.
    let mut t = draft(
        SettingsInput {
            swiss: chessforge_domain::SwissSettings {
                rounds: 3,
                ..Default::default()
            },
            ..settings("Absences", PairingSystem::SwissDutch)
        },
        &players,
    );
    start(&mut t);
    let pair = |games: &[(u16, u16)]| RoundPairings {
        games: games
            .iter()
            .map(|&(w, b)| BoardPairing {
                white: tid(w),
                black: tid(b),
            })
            .collect(),
        bye: None,
    };
    t.add_round_with_absences(
        pair(&[(1, 4), (2, 3)]),
        vec![Absence {
            player: tid(5),
            kind: AbsenceKind::HalfPointBye,
        }],
    )
    .unwrap();
    t.publish_round(1).unwrap();
    t.set_result(1, 1, Some(GameResult::WhiteWin)).unwrap();
    t.set_result(1, 2, Some(GameResult::Draw)).unwrap();
    t.close_round(1).unwrap();
    t.add_round_with_absences(
        pair(&[(5, 1), (3, 4)]),
        vec![Absence {
            player: tid(2),
            kind: AbsenceKind::ZeroPointBye,
        }],
    )
    .unwrap();
    t.publish_round(2).unwrap();
    t.set_result(2, 1, Some(GameResult::Draw)).unwrap();
    t.set_result(2, 2, Some(GameResult::BlackWin)).unwrap();
    t.close_round(2).unwrap();

    let trf = export(&t).unwrap();
    let p: Vec<_> = trf.players().collect();
    let codes = |n: usize| -> String {
        p[n].rounds
            .iter()
            .map(|r| r.result.map_or(' ', TrfResult::code))
            .collect()
    };
    assert_eq!(codes(4), "H=");
    assert_eq!(codes(1), "=Z");
    assert_eq!(p[4].rounds[0].opponent, None);
    // Player 5: ½ (bye) + ½ (draw); player 2: ½ (draw) + 0 (absent).
    assert_eq!(p[4].points_tenths, Some(10));
    assert_eq!(p[1].points_tenths, Some(5));
    // Read back unchanged.
    assert_eq!(TrfFile::parse(&trf.to_string()).unwrap(), trf);

    // The file bbpPairings pairs round 3 from: player 3 has withdrawn, player 4
    // asked for ½; both are marked in round 3's column, nobody else is.
    t.withdraw(tid(3), WithdrawalTreatment::ForfeitRemaining)
        .unwrap();
    let input = chessforge_trf::pairing_input(
        &t,
        3,
        &[Absence {
            player: tid(4),
            kind: AbsenceKind::HalfPointBye,
        }],
        chessforge_domain::Color::Black,
    )
    .unwrap();
    let p: Vec<_> = input.players().collect();
    let column = |n: usize| p[n].rounds.get(2).and_then(|r| r.result);
    assert_eq!(column(2), Some(TrfResult::ZeroPointBye));
    assert_eq!(column(3), Some(TrfResult::HalfPointBye));
    for n in [0, 1, 4] {
        assert_eq!(column(n), None);
    }
    // Player 4: 0 (loss) + 1 (win) + ½ (bye in round 3).
    assert_eq!(p[3].points_tenths, Some(15));
    let text = input.to_string();
    assert!(text.contains("\r\nXXR 3\r\nXXC black1\r\n"));
    // Pairing byes are worth 1 point, bbpPairings' default: no BBU line.
    assert!(!text.contains("BBU"));
    // Only the round after the last closed one can be paired.
    assert!(chessforge_trf::pairing_input(&t, 2, &[], chessforge_domain::Color::White).is_err());
}
