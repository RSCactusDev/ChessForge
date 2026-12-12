use chessforge_domain::{
    BoardPairing, DoubleRoundRobinOrder, PairingSystem, RoundPairings, SeededPlayer,
    TournamentSettings, is_start_number_permutation,
};

use crate::{Pairer, PairingError, PairingRequest, berger_table};

/// Round-robin pairing from FIDE Berger tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoundRobinPairer {
    system: PairingSystem,
    double_order: DoubleRoundRobinOrder,
}

impl RoundRobinPairer {
    pub fn new(system: PairingSystem, double_order: DoubleRoundRobinOrder) -> Self {
        RoundRobinPairer {
            system,
            double_order,
        }
    }

    /// The pairer for a tournament's settings.
    pub fn for_settings(settings: &TournamentSettings) -> Self {
        Self::new(
            settings.pairing_system(),
            settings.double_round_robin_order(),
        )
    }

    /// All rounds as `(white, black)` start numbers. Numbers above `players`
    /// (the extra number with an odd count) mean a bye.
    ///
    /// Double round-robin: the second cycle repeats the first cycle's rounds in the same
    /// order with colors reversed (FIDE doesn't specify the second cycle's order; this
    /// one was confirmed by the club's arbiter, see docs/spec.md §5.2). With
    /// [`DoubleRoundRobinOrder::FideRecommended`] the last two rounds of the first cycle
    /// are swapped first, "to avoid three consecutive games with the same colour".
    pub fn schedule(&self, players: u16) -> Vec<Vec<(u16, u16)>> {
        let mut first = berger_table(players);
        if self.system != PairingSystem::DoubleRoundRobin {
            return first;
        }
        let rounds = first.len();
        if self.double_order == DoubleRoundRobinOrder::FideRecommended && rounds >= 2 {
            first.swap(rounds - 2, rounds - 1);
        }
        let second: Vec<Vec<(u16, u16)>> = first
            .iter()
            .map(|round| round.iter().map(|&(w, b)| (b, w)).collect())
            .collect();
        first.extend(second);
        first
    }
}

impl Pairer for RoundRobinPairer {
    fn round_count(&self, player_count: usize) -> u16 {
        self.system.round_count(player_count)
    }

    fn pair_round(&self, request: &PairingRequest<'_>) -> Result<RoundPairings, PairingError> {
        let players = request.players;
        if players.len() < 2 {
            return Err(PairingError::TooFewPlayers);
        }
        if !is_start_number_permutation(players.iter().map(|p| p.start_number)) {
            return Err(PairingError::InvalidStartNumbers);
        }
        let count = u16::try_from(players.len()).map_err(|_| PairingError::InvalidStartNumbers)?;
        let rounds = self.round_count(players.len());
        let round = request
            .round
            .checked_sub(1)
            .map(usize::from)
            .and_then(|index| self.schedule(count).into_iter().nth(index))
            .ok_or(PairingError::RoundOutOfRange {
                round: request.round,
                rounds,
            })?;

        let by_number = |number: u16| -> Option<&SeededPlayer> {
            players.iter().find(|p| p.start_number.get() == number)
        };
        let mut pairings = RoundPairings {
            games: Vec::with_capacity(round.len()),
            bye: None,
        };
        for (white, black) in round {
            match (by_number(white), by_number(black)) {
                (Some(w), Some(b)) => pairings.games.push(BoardPairing {
                    white: w.id,
                    black: b.id,
                }),
                (Some(p), None) | (None, Some(p)) => pairings.bye = Some(p.id),
                // Can't happen: at most one number in a round is the extra one.
                (None, None) => return Err(PairingError::InvalidStartNumbers),
            }
        }
        Ok(pairings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chessforge_domain::{StartNumber, TournamentPlayerId};
    use proptest::prelude::*;
    use std::collections::HashMap;

    fn single() -> RoundRobinPairer {
        RoundRobinPairer::new(
            PairingSystem::SingleRoundRobin,
            DoubleRoundRobinOrder::default(),
        )
    }
    fn double() -> RoundRobinPairer {
        RoundRobinPairer::new(
            PairingSystem::DoubleRoundRobin,
            DoubleRoundRobinOrder::FideRecommended,
        )
    }
    fn double_plain() -> RoundRobinPairer {
        RoundRobinPairer::new(
            PairingSystem::DoubleRoundRobin,
            DoubleRoundRobinOrder::PlainBerger,
        )
    }

    /// Players whose ID is 100 + start number, listed in a scrambled order.
    fn seeded(count: u16) -> Vec<SeededPlayer> {
        let mut players: Vec<SeededPlayer> = (1..=count)
            .map(|n| SeededPlayer {
                id: TournamentPlayerId(100 + i64::from(n)),
                start_number: StartNumber::new(n).unwrap(),
            })
            .collect();
        players.reverse();
        players
    }

    fn pair(pairer: RoundRobinPairer, players: &[SeededPlayer], round: u16) -> RoundPairings {
        pairer
            .pair_round(&PairingRequest {
                round,
                players,
                trf: None,
            })
            .unwrap()
    }

    #[test]
    fn round_counts() {
        assert_eq!(single().round_count(0), 0);
        assert_eq!(single().round_count(1), 0);
        assert_eq!(single().round_count(2), 1);
        assert_eq!(single().round_count(5), 5);
        assert_eq!(single().round_count(6), 5);
        assert_eq!(double().round_count(5), 10);
        assert_eq!(double().round_count(6), 10);
    }

    #[test]
    fn maps_start_numbers_to_players() {
        // Round 2 for 6 players: 6-4, 5-3, 1-2.
        let pairings = pair(single(), &seeded(6), 2);
        let ids: Vec<(i64, i64)> = pairings
            .games
            .iter()
            .map(|g| (g.white.0, g.black.0))
            .collect();
        assert_eq!(ids, [(106, 104), (105, 103), (101, 102)]);
        assert_eq!(pairings.bye, None);
    }

    #[test]
    fn odd_count_gives_the_highest_numbers_opponent_a_bye() {
        // Round 2 for 5 players uses the 6-player table: 6-4 means 4 has the bye.
        let pairings = pair(single(), &seeded(5), 2);
        assert_eq!(pairings.bye, Some(TournamentPlayerId(104)));
        assert_eq!(pairings.games.len(), 2);
    }

    #[test]
    fn rejects_bad_requests() {
        let err = |players: &[SeededPlayer], round| {
            single()
                .pair_round(&PairingRequest {
                    round,
                    players,
                    trf: None,
                })
                .unwrap_err()
        };
        assert_eq!(err(&seeded(1), 1), PairingError::TooFewPlayers);
        assert_eq!(
            err(&seeded(4), 0),
            PairingError::RoundOutOfRange {
                round: 0,
                rounds: 3
            }
        );
        assert_eq!(
            err(&seeded(4), 4),
            PairingError::RoundOutOfRange {
                round: 4,
                rounds: 3
            }
        );

        let mut gap = seeded(4);
        gap[0].start_number = StartNumber::new(9).unwrap();
        assert_eq!(err(&gap, 1), PairingError::InvalidStartNumbers);
    }

    #[test]
    fn double_round_robin_swaps_last_two_rounds_of_first_cycle() {
        let first_cycle = berger_table(6);
        let schedule = double().schedule(6);
        assert_eq!(schedule.len(), 10);
        assert_eq!(schedule[..3], first_cycle[..3]);
        assert_eq!(schedule[3], first_cycle[4]);
        assert_eq!(schedule[4], first_cycle[3]);
        // Second cycle: same order, colors reversed.
        for r in 0..5 {
            let reversed: Vec<_> = schedule[r].iter().map(|&(w, b)| (b, w)).collect();
            assert_eq!(schedule[r + 5], reversed);
        }
    }

    #[test]
    fn plain_double_round_robin_repeats_the_table_with_colors_reversed() {
        let first_cycle = berger_table(6);
        let schedule = double_plain().schedule(6);
        assert_eq!(schedule.len(), 10);
        assert_eq!(schedule[..5], first_cycle[..]);
        for r in 0..5 {
            let reversed: Vec<_> = first_cycle[r].iter().map(|&(w, b)| (b, w)).collect();
            assert_eq!(schedule[r + 5], reversed);
        }
    }

    #[test]
    fn order_setting_only_matters_for_double_round_robin() {
        let plain_single = RoundRobinPairer::new(
            PairingSystem::SingleRoundRobin,
            DoubleRoundRobinOrder::PlainBerger,
        );
        assert_eq!(plain_single.schedule(8), single().schedule(8));
        assert_eq!(plain_single.schedule(8), berger_table(8));
    }

    #[test]
    fn schedule_snapshot_five_players_double() {
        let text: String = double()
            .schedule(5)
            .iter()
            .enumerate()
            .map(|(i, round)| {
                let games: Vec<String> = round
                    .iter()
                    .map(|&(w, b)| match (w, b) {
                        (6, p) | (p, 6) => format!("{p} bye"),
                        _ => format!("{w}-{b}"),
                    })
                    .collect();
                format!("Rd {:>2}: {}\n", i + 1, games.join(", "))
            })
            .collect();
        insta::assert_snapshot!(text);
    }

    /// Longest run of games with the same color for any player (byes skipped).
    fn longest_color_run(schedule: &[Vec<(u16, u16)>], players: u16) -> usize {
        (1..=players)
            .map(|p| {
                let colors: Vec<bool> = schedule
                    .iter()
                    .filter_map(|round| {
                        round.iter().find_map(|&(w, b)| match () {
                            _ if w == p && b <= players => Some(true),
                            _ if b == p && w <= players => Some(false),
                            _ => None,
                        })
                    })
                    .collect();
                let mut longest = 0;
                let mut run = 0;
                for (i, c) in colors.iter().enumerate() {
                    run = if i > 0 && colors[i - 1] == *c {
                        run + 1
                    } else {
                        1
                    };
                    longest = longest.max(run);
                }
                longest
            })
            .max()
            .unwrap_or(0)
    }

    #[test]
    fn double_round_robin_avoids_three_same_colors_in_a_row() {
        // Holds from 5 players up; with 3–4 players three in a row still happens.
        for players in 5..=30 {
            assert!(
                longest_color_run(&double().schedule(players), players) <= 2,
                "{players} players"
            );
        }
        assert_eq!(longest_color_run(&double().schedule(4), 4), 3);
    }

    #[test]
    fn plain_double_round_robin_gives_three_in_a_row() {
        // Why the FIDE recommendation exists. (With an odd count the byes
        // break up the runs, so this only shows with an even count.)
        for players in (4..=16).step_by(2) {
            assert_eq!(
                longest_color_run(&double_plain().schedule(players), players),
                3,
                "{players} players"
            );
        }
    }

    proptest! {
        /// Rules that must never break, for any field size and either system.
        #[test]
        fn round_robin_invariants(count in 2u16..=40, is_double: bool, plain: bool) {
            let pairer = match (is_double, plain) {
                (false, _) => single(),
                (true, false) => double(),
                (true, true) => double_plain(),
            };
            let players = seeded(count);
            let rounds = pairer.round_count(players.len());
            let cycles: u16 = if is_double { 2 } else { 1 };

            let mut meetings: HashMap<(i64, i64), (u32, u32)> = HashMap::new();
            let mut byes: HashMap<i64, u16> = HashMap::new();
            let mut whites: HashMap<i64, i32> = HashMap::new();

            for round in 1..=rounds {
                let pairings = pair(pairer, &players, round);

                // Each player exactly once per round (in a game or as the bye).
                let mut seen: Vec<i64> = pairings
                    .games
                    .iter()
                    .flat_map(|g| [g.white.0, g.black.0])
                    .chain(pairings.bye.map(|b| b.0))
                    .collect();
                seen.sort_unstable();
                let mut all: Vec<i64> = players.iter().map(|p| p.id.0).collect();
                all.sort_unstable();
                prop_assert_eq!(seen, all);

                // A bye only with an odd count.
                prop_assert_eq!(pairings.bye.is_some(), count % 2 == 1);
                if let Some(bye) = pairings.bye {
                    *byes.entry(bye.0).or_default() += 1;
                }

                for g in &pairings.games {
                    let key = (g.white.0.min(g.black.0), g.white.0.max(g.black.0));
                    let entry = meetings.entry(key).or_default();
                    if g.white.0 < g.black.0 { entry.0 += 1 } else { entry.1 += 1 }
                    *whites.entry(g.white.0).or_default() += 1;
                    *whites.entry(g.black.0).or_default() -= 1;
                }
            }

            // Every pair meets once per cycle; in double, once with each color.
            let n = u32::from(count);
            prop_assert_eq!(meetings.len() as u32, n * (n - 1) / 2);
            for (_, (a_white, b_white)) in meetings {
                if is_double {
                    prop_assert_eq!((a_white, b_white), (1, 1));
                } else {
                    prop_assert_eq!(a_white + b_white, 1);
                }
            }

            // With an odd count, each player sits out exactly once per cycle.
            if count % 2 == 1 {
                prop_assert_eq!(byes.len(), usize::from(count));
                prop_assert!(byes.values().all(|&b| b == cycles));
            }

            // Colors are balanced: whites and blacks differ by at most 1 in a single
            // round-robin, and are equal in a double.
            for (_, balance) in whites {
                if is_double {
                    prop_assert_eq!(balance, 0);
                } else {
                    prop_assert!(balance.abs() <= 1);
                }
            }
        }
    }
}
