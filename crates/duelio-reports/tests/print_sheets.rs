//! Printout data, checked as plain-text renderings (insta snapshots).
//!
//! The 2026 Candidates (fixtures/candidates-2026) is the reference event: its
//! pairings and final table can be compared with chess-results by eye.

// Test code: unwrap is allowed here (see CLAUDE.md).
#![allow(clippy::unwrap_used)]

use std::fs;

use duelio_domain::{
    BoardPairing, ByePoints, CategoryFilter, GameResult, PairingSystem, Player, PlayerDetails,
    PlayerId, PlayerInput, Points, RoundPairings, SeededPlayer, SeedingRequest, SettingsInput, Sex,
    StartNumber, Tiebreak, TiebreakValue, TimeControl, Title, Tournament, TournamentId,
    TournamentPlayerId, TournamentSettings, WithdrawalTreatment,
};
use duelio_reports::{CrosstableSheet, PairingsSheet, PrintPlayer, StandingsSheet};

// ---- Building tournaments ----

fn tid(n: u16) -> TournamentPlayerId {
    TournamentPlayerId(i64::from(n) * 10)
}

struct Entry {
    surname: String,
    first_name: String,
    title: Option<Title>,
    rating: Option<u16>,
}

/// Rounds as (white, black, result) by start number, with the bye.
type Rounds = Vec<(Vec<(u16, u16, Option<GameResult>)>, Option<u16>)>;

fn started(settings: SettingsInput, entries: &[Entry]) -> Tournament {
    let mut t = Tournament::new(TournamentId(1), TournamentSettings::new(settings).unwrap());
    for (n, e) in (1u16..).zip(entries) {
        let details = PlayerDetails::new(PlayerInput {
            surname: e.surname.clone(),
            first_name: e.first_name.clone(),
            title: e.title,
            standard_rating: e.rating,
            ..Default::default()
        })
        .unwrap();
        t.add_player(
            tid(n),
            &Player {
                id: PlayerId(i64::from(n)),
                details,
            },
        )
        .unwrap();
    }
    let n = u16::try_from(entries.len()).unwrap();
    let numbers = (1..=n)
        .map(|i| SeededPlayer {
            id: tid(i),
            start_number: StartNumber::new(i).unwrap(),
        })
        .collect();
    t.assign_start_numbers(SeedingRequest::Manual { numbers })
        .unwrap();
    t.start().unwrap();
    t
}

/// Pairs, publishes and fills in each round; closes all but `open` last ones.
fn play(t: &mut Tournament, rounds: &Rounds, open: usize) {
    for (i, (games, bye)) in rounds.iter().enumerate() {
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
            if result.is_some()
                && t.round(number)
                    .unwrap()
                    .game(board)
                    .unwrap()
                    .result
                    .is_none()
            {
                t.set_result(number, board, result).unwrap();
            }
        }
        if i + open < rounds.len() {
            t.close_round(number).unwrap();
        }
    }
}

fn settings(name: &str, system: PairingSystem) -> SettingsInput {
    SettingsInput {
        mixed_games: false,
        chess960: None,
        name: name.into(),
        place: None,
        start_date: "2026-03-29".parse().unwrap(),
        end_date: "2026-04-15".parse().unwrap(),
        time_control: TimeControl::Standard,
        time_control_text: Some("120 min / 40 moves + 30 min + 30 s".into()),
        pairing_system: system,
        double_round_robin_order: Default::default(),
        bye_points: ByePoints::One,
        tiebreaks: vec![
            Tiebreak::DirectEncounter,
            Tiebreak::SonnebornBerger,
            Tiebreak::Wins,
            Tiebreak::Koya,
        ],
        swiss: Default::default(),
        rated_locally: true,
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

/// The 2026 Candidates, all 14 rounds played and closed.
fn candidates() -> Tournament {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/candidates-2026/candidates-2026.txt"
    ))
    .unwrap();
    let mut entries = Vec::new();
    let mut rounds: Rounds = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("player ") {
            let f: Vec<&str> = rest.split(" | ").collect();
            let (surname, first_name) = f[2].split_once(", ").unwrap();
            entries.push(Entry {
                surname: surname.into(),
                first_name: first_name.into(),
                title: (f[1] == "GM").then_some(Title::GM),
                rating: Some(f[5].parse().unwrap()),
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
    let mut t = started(
        SettingsInput {
            name: "FIDE Candidates Tournament 2026".into(),
            place: Some("Paphos".into()),
            double_round_robin_order: duelio_domain::DoubleRoundRobinOrder::PlainBerger,
            ..settings("", PairingSystem::DoubleRoundRobin)
        },
        &entries,
    );
    play(&mut t, &rounds, 0);
    t
}

// ---- Rendering as text ----

fn half(p: Points) -> String {
    let h = p.half_points();
    match (h / 2, h % 2) {
        (0, 1) => "½".into(),
        (w, 1) => format!("{w}½"),
        (w, _) => w.to_string(),
    }
}

fn value(v: Option<TiebreakValue>) -> String {
    match v {
        None => "-".into(),
        Some(TiebreakValue::Points(p)) => half(p),
        Some(TiebreakValue::QuarterPoints(q)) => {
            let fraction = ["", "¼", "½", "¾"][usize::try_from(q % 4).unwrap()];
            if q / 4 == 0 && !fraction.is_empty() {
                fraction.into()
            } else {
                format!("{}{fraction}", q / 4)
            }
        }
        Some(TiebreakValue::Count(c)) => c.to_string(),
    }
}

fn name(p: &PrintPlayer) -> String {
    let title = p.title.map(|t| format!("{t:?} ")).unwrap_or_default();
    let rating = p
        .rating
        .map(|r| format!(" ({})", r.get()))
        .unwrap_or_default();
    format!(
        "{:>2} {title}{}, {}{rating}",
        p.start_number.unwrap_or(0),
        p.surname,
        p.first_name
    )
}

fn place(from: u16, to: u16) -> String {
    if from == to {
        from.to_string()
    } else {
        format!("{from}-{to}")
    }
}

fn render_pairings(s: &PairingsSheet) -> String {
    let h = &s.header;
    let mut out = format!(
        "{} | {} | {} to {} | {}\nRound {} of {} ({:?})\n",
        h.name,
        h.place.as_deref().unwrap_or("-"),
        h.start_date,
        h.end_date,
        h.time_control_text.as_deref().unwrap_or("-"),
        s.round,
        s.round_count,
        s.status
    );
    for b in &s.boards {
        let pts = |p: Option<Points>| p.map_or("-".into(), half);
        let result = if b.not_played {
            "not played".into()
        } else {
            b.result.map_or("".into(), |r| r.notation().to_string())
        };
        out.push_str(&format!(
            "{:>2}. {:<36} [{}]  {:^10}  [{}] {}\n",
            b.board,
            name(&b.white),
            pts(b.white_points),
            result,
            pts(b.black_points),
            name(&b.black)
        ));
    }
    if let Some(bye) = &s.bye {
        out.push_str(&format!(
            "Bye: {} [{}] +{}\n",
            name(&bye.player),
            bye.points_before.map_or("-".into(), half),
            half(bye.bye_points)
        ));
    }
    out
}

fn render_standings(s: &StandingsSheet) -> String {
    let mut out = format!("After round {} of {}\n", s.after_round, s.round_count);
    out.push_str(&format!(
        "Pl   Player                               Pts   {:?}\n",
        s.tiebreaks
    ));
    for l in &s.lines {
        let tbs: Vec<String> = l.tiebreaks.iter().map(|&v| value(v)).collect();
        out.push_str(&format!(
            "{:<4} {:<36} {:<5} {}  Δ{}{}\n",
            place(l.place, l.place_to),
            name(&l.player),
            half(l.points),
            tbs.join(" "),
            l.rating_change.map_or("-".into(), |c| format!("{c:+}")),
            if l.withdrawn { "  (withdrawn)" } else { "" }
        ));
    }
    for p in &s.annulled {
        out.push_str(&format!("Annulled: {}\n", name(p)));
    }
    out
}

fn render_crosstable(s: &CrosstableSheet) -> String {
    let mut out = format!(
        "After round {} of {}, {} game(s) per pair\n",
        s.after_round, s.round_count, s.games_per_pair
    );
    for (r, l) in s.lines.iter().enumerate() {
        let cells: Vec<String> = l
            .cells
            .iter()
            .enumerate()
            .map(|(c, slots)| {
                if c == r {
                    return "x".repeat(slots.len());
                }
                slots
                    .iter()
                    .map(|g| match g {
                        None => ".".into(),
                        Some(g) if g.forfeit => {
                            (if g.points.half_points() > 0 { "+" } else { "-" }).into()
                        }
                        Some(g) => half(g.points),
                    })
                    .collect::<Vec<String>>()
                    .join("")
            })
            .collect();
        let tbs: Vec<String> = l.tiebreaks.iter().map(|&v| value(v)).collect();
        out.push_str(&format!(
            "{:<4} {:<32} {} | {:<5} {}{}\n",
            place(l.place, l.place_to),
            name(&l.player),
            cells.join(" "),
            half(l.points),
            tbs.join(" "),
            if l.byes.is_empty() {
                String::new()
            } else {
                format!("  bye {:?}", l.byes)
            }
        ));
    }
    for p in &s.annulled {
        out.push_str(&format!("Annulled: {}\n", name(p)));
    }
    out
}

// ---- Candidates 2026 ----

#[test]
fn candidates_round_1_pairings() {
    let t = candidates();
    insta::assert_snapshot!(render_pairings(&duelio_reports::pairings(&t, 1).unwrap()));
}

#[test]
fn candidates_round_14_pairings_show_scores_before_the_round() {
    let t = candidates();
    insta::assert_snapshot!(render_pairings(&duelio_reports::pairings(&t, 14).unwrap()));
}

#[test]
fn candidates_final_standings() {
    let t = candidates();
    insta::assert_snapshot!(render_standings(
        &duelio_reports::standings(&t, None, None).unwrap()
    ));
}

#[test]
fn candidates_final_crosstable() {
    let t = candidates();
    insta::assert_snapshot!(render_crosstable(
        &duelio_reports::crosstable(&t, None).unwrap()
    ));
}

#[test]
fn candidates_crosstable_after_round_9_fills_only_the_first_cycle_and_one_more_round() {
    let t = candidates();
    let sheet = duelio_reports::crosstable(&t, Some(9)).unwrap();
    assert_eq!(sheet.after_round, 9);
    // 7 first-cycle games + 2 second-cycle games (rounds 8 and 9) per player.
    for line in &sheet.lines {
        let games = line.cells.iter().flatten().flatten().count();
        assert_eq!(games, 9, "{}", line.player.surname);
        let second = line.cells.iter().filter(|c| c[1].is_some()).count();
        assert_eq!(second, 2, "{}", line.player.surname);
    }
}

#[test]
fn slips_cover_every_board_to_be_played() {
    let t = candidates();
    let slips = duelio_reports::result_slips(&t, 3).unwrap();
    assert_eq!(slips.slips.len(), 4);
    assert_eq!(slips.slips[0].white.surname, "Bluebaum");
    assert_eq!(slips.slips[0].black.surname, "Esipenko");
}

// ---- A small club event: byes, withdrawals, Lithuanian names ----

/// 5 players (one unrated), single round-robin, Berger table for 5; player 5
/// withdraws with games annulled after round 2, player 4 with forfeits after round 3.
fn club_event() -> Tournament {
    let names = [
        ("Žemaitytė", "Ūla", Some(Title::WFM), Some(2105)),
        ("Čiurlionis", "Ąžuolas", None, Some(1987)),
        ("Šėmė", "Įeva", None, Some(1840)),
        ("Ėrikas", "Jonas", None, None),
        ("Petraitis", "Petras", None, Some(1650)),
    ];
    let entries: Vec<Entry> = names
        .iter()
        .map(|&(s, f, title, rating)| Entry {
            surname: s.into(),
            first_name: f.into(),
            title,
            rating,
        })
        .collect();
    let mut t = started(
        SettingsInput {
            name: "Vilniaus žiemos taurė – ąčęėįšųūž".into(),
            place: Some("Šiauliai".into()),
            start_date: "2026-12-05".parse().unwrap(),
            end_date: "2026-12-06".parse().unwrap(),
            time_control_text: Some("15 min + 10 s".into()),
            ..settings("", PairingSystem::SingleRoundRobin)
        },
        &entries,
    );
    use GameResult::*;
    // Berger table for 5 players (6 with the dummy: meeting 6 is a bye).
    let rounds: Rounds = vec![
        (vec![(2, 5, Some(Draw)), (3, 4, Some(WhiteWin))], Some(1)),
        (
            vec![(1, 5, Some(WhiteWin)), (4, 2, Some(BlackWin))],
            Some(3),
        ),
        (vec![(2, 1, Some(Draw)), (5, 3, None)], Some(4)),
        (vec![(1, 3, Some(Draw)), (4, 5, None)], Some(2)),
        (vec![(3, 2, None), (4, 1, None)], Some(5)),
    ];
    play(&mut t, &rounds[..2].to_vec(), 0);
    t.withdraw(tid(5), WithdrawalTreatment::Annul).unwrap();
    play_more(&mut t, &rounds, 2, 3);
    t.withdraw(tid(4), WithdrawalTreatment::ForfeitRemaining)
        .unwrap();
    play_more(&mut t, &rounds, 3, 5);
    t
}

/// Plays rounds `from..to` (0-based) of `rounds`; the tournament's last round stays open.
fn play_more(t: &mut Tournament, rounds: &Rounds, from: usize, to: usize) {
    for i in from..to {
        let (games, bye) = &rounds[i];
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
        if i + 1 < rounds.len() {
            t.close_round(number).unwrap();
        }
    }
}

#[test]
fn club_event_printouts() {
    let t = club_event();
    let mut text = String::new();
    for round in [1, 3, 5] {
        text.push_str(&render_pairings(
            &duelio_reports::pairings(&t, round).unwrap(),
        ));
        text.push('\n');
    }
    text.push_str(&render_standings(
        &duelio_reports::standings(&t, None, None).unwrap(),
    ));
    text.push('\n');
    text.push_str(&render_crosstable(
        &duelio_reports::crosstable(&t, None).unwrap(),
    ));
    insta::assert_snapshot!(text);
}

#[test]
fn club_event_slips_skip_games_decided_by_withdrawal() {
    let t = club_event();
    // Round 5: 3-2 is to be played; 4-1 is forfeited by the withdrawn player 4.
    let slips = duelio_reports::result_slips(&t, 5).unwrap();
    let boards: Vec<(String, String)> = slips
        .slips
        .iter()
        .map(|s| (s.white.surname.clone(), s.black.surname.clone()))
        .collect();
    assert_eq!(boards, [("Šėmė".to_string(), "Čiurlionis".to_string())]);
    assert_eq!(slips.header.name, "Vilniaus žiemos taurė – ąčęėįšųūž");
}

#[test]
fn errors_for_missing_or_open_rounds() {
    let t = club_event();
    assert!(duelio_reports::pairings(&t, 9).is_err());
    assert!(duelio_reports::standings(&t, Some(5), None).is_err()); // round 5 is open
    assert!(duelio_reports::crosstable(&t, Some(9)).is_err());
}

/// A correction made after a double round-robin has finished shows in the
/// crosstable and the standings (the same two corrections as entered by hand in
/// the app: round 2 Giri–Caruana ½-½ → 1-0, round 8 Giri–Praggnanandhaa 1-0 → ½-½).
#[test]
fn corrections_after_a_finished_double_round_robin_show_in_the_crosstable() {
    let mut t = candidates();
    assert_eq!(t.status(), duelio_domain::TournamentStatus::Finished);
    let at: duelio_domain::UtcTimestamp = "2026-12-12T15:00:00Z".parse().unwrap();
    t.correct_result(2, 2, GameResult::WhiteWin, "Slip", at.clone())
        .unwrap();
    t.correct_result(8, 3, GameResult::Draw, "Slip", at)
        .unwrap();

    let sheet = duelio_reports::crosstable(&t, None).unwrap();
    let line = |surname: &str| {
        sheet
            .lines
            .iter()
            .position(|l| l.player.surname == surname)
            .unwrap()
    };
    let (giri, caruana, pragg) = (line("Giri"), line("Caruana"), line("Praggnanandhaa"));
    let cell = |row: usize, column: usize| -> Vec<(u16, u32)> {
        sheet.lines[row].cells[column]
            .iter()
            .map(|g| g.map(|g| (g.round, g.points.half_points())).unwrap())
            .collect()
    };
    // First cycle in slot 1, second cycle in slot 2, from both sides.
    assert_eq!(cell(giri, caruana), [(2, 2), (9, 2)]);
    assert_eq!(cell(caruana, giri), [(2, 0), (9, 0)]);
    assert_eq!(cell(giri, pragg), [(1, 0), (8, 1)]);
    assert_eq!(cell(pragg, giri), [(1, 2), (8, 1)]);
    // Giri: +½ and −½. Caruana loses ½ (7½ → 7), Praggnanandhaa gains ½ (6 → 6½).
    assert_eq!(sheet.lines[giri].points.half_points(), 17);
    assert_eq!(sheet.lines[caruana].points.half_points(), 14);
    assert_eq!(sheet.lines[pragg].points.half_points(), 13);
    // An earlier view counts only the corrections in the rounds it covers.
    let after_7 = duelio_reports::crosstable(&t, Some(7)).unwrap();
    let giri_7 = after_7
        .lines
        .iter()
        .find(|l| l.player.surname == "Giri")
        .unwrap();
    let caruana_7 = after_7
        .lines
        .iter()
        .position(|l| l.player.surname == "Caruana")
        .unwrap();
    assert_eq!(
        giri_7.cells[caruana_7][0].map(|g| g.points.half_points()),
        Some(2)
    );
    assert_eq!(giri_7.cells[caruana_7][1], None);
}

fn render_player_list(s: &duelio_reports::PlayerListSheet) -> String {
    let mut out = format!("{} — players\n", s.header.name);
    for l in &s.lines {
        let fide = l
            .fide_id
            .map(|id| format!(" FIDE {id}"))
            .unwrap_or_default();
        let year = l.birth_year.map(|y| format!(" b. {y}")).unwrap_or_default();
        let city = l
            .player
            .city
            .as_deref()
            .map(|c| format!(" [{c}]"))
            .unwrap_or_default();
        let withdrawn = match &l.withdrawn {
            Some(w) if w.annulled => format!(" — withdrawn from round {}, annulled", w.from_round),
            Some(w) => format!(" — withdrawn from round {}, forfeits", w.from_round),
            None => String::new(),
        };
        out.push_str(&format!(
            "{}{fide}{year}{city}{withdrawn}\n",
            name(&l.player)
        ));
    }
    out
}

#[test]
fn club_event_player_list_marks_withdrawals() {
    insta::assert_snapshot!(render_player_list(&duelio_reports::player_list(
        &club_event()
    )));
}

fn render_colors(s: &duelio_reports::ColorsSheet) -> String {
    use duelio_domain::RoundColor;
    let mut out = format!("{} — colors, {} rounds\n", s.header.name, s.rounds);
    for l in &s.lines {
        let cells: String = l
            .cells
            .iter()
            .map(|c| {
                let symbol = match c.color {
                    RoundColor::White => "W",
                    RoundColor::Black => "B",
                    RoundColor::Bye => "+",
                    RoundColor::HalfPointBye => "½",
                    RoundColor::ZeroPointBye => "0",
                    RoundColor::None => "-",
                };
                let forfeit = if c.forfeit { "f" } else { "" };
                let run = if c.in_long_run { "!" } else { "" };
                format!("{symbol}{forfeit}{run} ")
            })
            .collect();
        out.push_str(&format!(
            "{:<32} {cells} W{} B{}\n",
            name(&l.player),
            l.whites,
            l.blacks
        ));
    }
    out
}

#[test]
fn club_event_colors() {
    insta::assert_snapshot!(render_colors(
        &duelio_reports::colors(&club_event()).unwrap()
    ));
}

#[test]
fn all_pairings_cover_published_and_closed_rounds() {
    let t = club_event();
    let rounds = |up_to| -> Vec<u16> {
        duelio_reports::all_pairings(&t, up_to)
            .unwrap()
            .iter()
            .map(|s| s.round)
            .collect()
    };
    // Rounds 1-4 are closed and round 5 is published.
    assert_eq!(rounds(None), [1, 2, 3, 4, 5]);
    assert_eq!(rounds(Some(3)), [1, 2, 3]);
    let sheets = duelio_reports::all_pairings(&t, None).unwrap();
    assert_eq!(
        sheets[0],
        duelio_reports::pairings(&t, 1).unwrap(),
        "each round is the same as its own printout"
    );
}

#[test]
fn checkers_printouts_show_no_titles() {
    let entries: Vec<Entry> = [("Žemaitytė", Some(Title::WFM)), ("Čiurlionis", None)]
        .iter()
        .map(|&(s, title)| Entry {
            surname: s.into(),
            first_name: "Ona".into(),
            title,
            rating: Some(1800),
        })
        .collect();
    let title_of = |time_control| {
        let t = started(
            SettingsInput {
                time_control,
                ..settings("Šaškės", PairingSystem::SingleRoundRobin)
            },
            &entries,
        );
        duelio_reports::player_list(&t).lines[0].player.title
    };
    assert_eq!(title_of(TimeControl::Standard), Some(Title::WFM));
    assert_eq!(title_of(TimeControl::Checkers), None);
}

/// A chess + checkers round-robin: printouts mark the checkers boards and show the
/// chess rating with the local checkers rating beside it.
#[test]
fn chess_and_checkers_printouts_mark_the_checkers_games() {
    let entries: Vec<Entry> = ["Žemaitytė", "Čiurlionis", "Šėmė", "Ėrikas"]
        .iter()
        .zip([2100, 1900, 1700, 1500])
        .map(|(surname, rating)| Entry {
            surname: (*surname).into(),
            first_name: "Ona".into(),
            title: None,
            rating: Some(rating),
        })
        .collect();
    let mut t = started(
        SettingsInput {
            mixed_games: true,
            chess960: None,
            pairing_system: PairingSystem::SingleRoundRobin,
            ..settings("Šachmatai ir šaškės", PairingSystem::SingleRoundRobin)
        },
        &entries,
    );
    // Round 1: board 2 plays checkers.
    t.add_round(RoundPairings {
        games: vec![
            BoardPairing {
                white: tid(1),
                black: tid(4),
            },
            BoardPairing {
                white: tid(2),
                black: tid(3),
            },
        ],
        bye: None,
    })
    .unwrap();
    t.set_game_kind(1, 2, duelio_domain::GameKind::Checkers)
        .unwrap();
    t.publish_round(1).unwrap();
    t.set_result(1, 1, Some(GameResult::WhiteWin)).unwrap();
    t.set_result(1, 2, Some(GameResult::Draw)).unwrap();
    t.close_round(1).unwrap();
    // Local checkers ratings before the tournament, as storage gives them.
    t.set_local_ratings(
        (1..=4)
            .map(|n| (tid(n), duelio_domain::Rating::new(1200 + n * 10).unwrap()))
            .collect(),
    );

    let pairings = duelio_reports::pairings(&t, 1).unwrap();
    assert!(pairings.header.mixed_games);
    let marks: Vec<bool> = pairings.boards.iter().map(|b| b.checkers).collect();
    assert_eq!(marks, [false, true]);
    assert_eq!(pairings.boards[1].white.rating.map(|r| r.get()), Some(1900));
    assert_eq!(
        pairings.boards[1].white.checkers_rating.map(|r| r.get()),
        Some(1220)
    );
    let slips = duelio_reports::result_slips(&t, 1).unwrap();
    let slip_marks: Vec<bool> = slips.slips.iter().map(|s| s.checkers).collect();
    assert_eq!(slip_marks, [false, true]);

    let cross = duelio_reports::crosstable(&t, None).unwrap();
    let checkers_games: usize = cross
        .lines
        .iter()
        .flat_map(|l| l.cells.iter().flatten().flatten())
        .filter(|g| g.checkers)
        .count();
    assert_eq!(checkers_games, 2); // board 2, from both players' rows
    let colors = duelio_reports::colors(&t).unwrap();
    let marked: usize = colors
        .lines
        .iter()
        .flat_map(|l| l.cells.iter())
        .filter(|c| c.checkers)
        .count();
    assert_eq!(marked, 2);
}

/// Chess960: the pairings and slips show the round's starting position.
#[test]
fn chess960_printouts_show_the_starting_position() {
    let entries: Vec<Entry> = ["Žemaitytė", "Čiurlionis"]
        .iter()
        .map(|surname| Entry {
            surname: (*surname).into(),
            first_name: "Ona".into(),
            title: None,
            rating: Some(1800),
        })
        .collect();
    let mut t = started(
        SettingsInput {
            chess960: Some(duelio_domain::Chess960Settings::default()),
            ..settings("Fišerio šachmatai", PairingSystem::DoubleRoundRobin)
        },
        &entries,
    );
    t.add_round(RoundPairings {
        games: vec![BoardPairing {
            white: tid(1),
            black: tid(2),
        }],
        bye: None,
    })
    .unwrap();
    let position = duelio_domain::StartPosition::new(518).unwrap();
    t.use_drawn_position(1, position).unwrap();
    t.publish_round(1).unwrap();

    let pairings = duelio_reports::pairings(&t, 1).unwrap();
    assert!(pairings.header.chess960);
    assert_eq!(pairings.start_position, Some(position.board()));
    let slips = duelio_reports::result_slips(&t, 1).unwrap();
    assert_eq!(slips.start_position, Some(position.board()));
}

#[test]
fn category_standings_list_only_its_players_with_both_places() {
    let mut t = club_event();
    // Two women, not next to each other in the standings.
    let ranked = t.standings().unwrap().ranked;
    for s in [&ranked[1], &ranked[3]] {
        let entry = t.players().iter().find(|p| p.id == s.player).unwrap();
        let details = PlayerDetails::new(PlayerInput {
            surname: entry.surname.clone(),
            first_name: entry.first_name.clone(),
            sex: Some(Sex::Female),
            ..Default::default()
        })
        .unwrap();
        let id = entry.player_id;
        t.correct_entry(&Player { id, details }).unwrap();
    }
    let all = duelio_reports::standings(&t, None, None).unwrap();
    assert!(all.lines.iter().all(|l| l.overall.is_none()));
    let women = CategoryFilter {
        sex: Some(Sex::Female),
        ..Default::default()
    };
    let sheet = duelio_reports::standings(&t, None, Some(women.clone())).unwrap();
    assert_eq!(sheet.category, Some(women));
    assert!(sheet.annulled.is_empty());
    let places: Vec<u16> = sheet.lines.iter().map(|l| l.place).collect();
    assert_eq!(places, [1, 2]);
    for line in &sheet.lines {
        let full = all
            .lines
            .iter()
            .find(|l| l.player.id == line.player.id)
            .unwrap();
        let overall = line.overall.unwrap();
        assert_eq!(
            (overall.place, overall.place_to),
            (full.place, full.place_to)
        );
        assert_eq!(
            (line.points, &line.tiebreaks),
            (full.points, &full.tiebreaks)
        );
    }
}
