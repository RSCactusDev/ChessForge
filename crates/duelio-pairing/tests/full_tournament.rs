//! Whole tournaments: the round-robin pairer and the domain's round rules together.

// Test code: unwrap is allowed here (see CLAUDE.md).
#![allow(clippy::unwrap_used)]

use duelio_domain::{
    DoubleRoundRobinOrder, GameResult, PairingSystem, Player, PlayerDetails, PlayerId, PlayerInput,
    RoundStatus, SeedingRequest, SettingsInput, TimeControl, Tournament, TournamentId,
    TournamentPlayerId, TournamentSettings, TournamentStatus, WithdrawalTreatment,
};
use duelio_pairing::{Pairer, PairingRequest, RoundRobinPairer};
use proptest::prelude::*;

fn tournament(
    count: u16,
    system: PairingSystem,
    order: DoubleRoundRobinOrder,
    seed: u32,
) -> Tournament {
    let settings = TournamentSettings::new(SettingsInput {
        mixed_games: false,
        chess960: None,
        name: "Testas".into(),
        place: None,
        start_date: "2026-12-05".parse().unwrap(),
        end_date: "2026-12-07".parse().unwrap(),
        time_control: TimeControl::Standard,
        time_control_text: None,
        pairing_system: system,
        double_round_robin_order: order,
        bye_points: Default::default(),
        tiebreaks: vec![],
        swiss: Default::default(),
        rated_locally: true,
    })
    .unwrap();
    let mut t = Tournament::new(TournamentId(1), settings);
    for n in 1..=i64::from(count) {
        let player = Player {
            id: PlayerId(n),
            details: PlayerDetails::new(PlayerInput {
                surname: format!("Žaidėjas{n}"),
                first_name: "Ąžuolas".into(),
                // 1400–2399: every player gets the same suggested K (20).
                standard_rating: Some(1400 + u16::try_from(n * 137 % 1000).unwrap()),
                ..Default::default()
            })
            .unwrap(),
        };
        t.add_player(TournamentPlayerId(n * 100), &player).unwrap();
    }
    t.assign_start_numbers(SeedingRequest::Random { seed })
        .unwrap();
    t.start().unwrap();
    t
}

/// Plays every round: pair with the pairer, publish, enter results, close.
/// `results` and `withdrawals` drive the choices.
fn play(
    t: &mut Tournament,
    pairer: &RoundRobinPairer,
    results: &[GameResult],
    withdrawals: &[(u16, usize, WithdrawalTreatment)],
) {
    let players = t.seeded_players().unwrap();
    let mut pick = results.iter().cycle();
    while let Some(round) = t.next_round_number() {
        let pairings = pairer
            .pair_round(&PairingRequest {
                round,
                players: &players,
                trf: None,
            })
            .unwrap();
        t.add_round(pairings).unwrap();
        t.publish_round(round).unwrap();

        for &(at_round, index, treatment) in withdrawals {
            let player = players[index % players.len()].id;
            if at_round == round && t.withdrawal_of(player).is_none() {
                t.withdraw(player, treatment).unwrap();
            }
        }

        let r = t.round(round).unwrap().clone();
        for (board, game) in (1u16..).zip(r.games()) {
            if game.result.is_none() && !t.set_by_withdrawal(round, game) {
                t.set_result(round, board, pick.next().copied()).unwrap();
            }
        }
        t.close_round(round).unwrap();
    }
}

fn any_result() -> impl Strategy<Value = GameResult> {
    proptest::sample::select(GameResult::ALL.to_vec())
}

fn any_treatment() -> impl Strategy<Value = WithdrawalTreatment> {
    prop_oneof![
        Just(WithdrawalTreatment::Annul),
        Just(WithdrawalTreatment::ForfeitRemaining)
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// Every Berger round passes the domain's rules, and the tournament finishes
    /// with every round closed — with any results and withdrawals.
    #[test]
    fn whole_tournament_runs_to_the_end(
        count in 2u16..=16,
        is_double: bool,
        plain_order: bool,
        seed: u32,
        results in prop::collection::vec(any_result(), 1..20),
        withdrawals in prop::collection::vec((1u16..=30, 0usize..16, any_treatment()), 0..3),
    ) {
        let system = if is_double {
            PairingSystem::DoubleRoundRobin
        } else {
            PairingSystem::SingleRoundRobin
        };
        let order = if plain_order {
            DoubleRoundRobinOrder::PlainBerger
        } else {
            DoubleRoundRobinOrder::FideRecommended
        };
        let mut t = tournament(count, system, order, seed);
        let pairer = RoundRobinPairer::for_settings(t.settings());

        play(&mut t, &pairer, &results, &withdrawals);

        prop_assert_eq!(t.status(), TournamentStatus::Finished);
        prop_assert_eq!(t.rounds().len(), usize::from(t.round_count()));
        prop_assert!(t.rounds().iter().all(|r| r.status() == RoundStatus::Closed));

        // Standings rank everyone not annulled; annulled players are listed apart.
        let standings = t.standings().unwrap();
        prop_assert_eq!(standings.ranked.len() + standings.annulled.len(), usize::from(count));

        // Same K for everyone and ratings under 2400: what one player gains in a game,
        // the opponent loses, so the per-game changes add up to zero.
        let reports = t.rating_reports().unwrap();
        let total: i32 = reports
            .iter()
            .flat_map(|r| &r.games)
            .map(|g| g.change.unwrap())
            .sum();
        prop_assert_eq!(total, 0);

        // Forfeit-withdrawn players lose every game from their withdrawal on,
        // except games that aren't played because the opponent's games are annulled.
        for w in t.withdrawals() {
            if w.treatment != WithdrawalTreatment::ForfeitRemaining {
                continue;
            }
            for r in t.rounds().iter().filter(|r| r.number() >= w.from_round) {
                if let Some(board) = r.board_of(w.player) {
                    let game = r.game(board).unwrap();
                    if t.annulled_unplayed(r.number(), game) {
                        prop_assert_eq!(r.result(board), None);
                        continue;
                    }
                    let lost = match r.result(board).unwrap() {
                        GameResult::DoubleForfeit => true,
                        GameResult::WhiteForfeitWin => game.black == w.player,
                        GameResult::BlackForfeitWin => game.white == w.player,
                        _ => false,
                    };
                    prop_assert!(lost, "round {} board {}", r.number(), board);
                }
            }
        }
    }
}
