//! Marathons: a series of tournaments (stages) with one combined standings
//! table (spec §7a).
//!
//! - Each stage counts once it has a closed round, with its standings after the
//!   last closed round, so a running stage updates the marathon live.
//! - A stage gives each ranked player either their game points, or place
//!   points from the marathon's table. A place shared after every tiebreak of
//!   the stage gets the average of those places' points, to the nearest half.
//! - Every stage counts; a missed stage adds nothing.
//! - Ties: better best single stage, then lower sum of places (a missed stage
//!   counts as one below that stage's last place); then the place is shared.
//! - Players are matched across stages by the shared player database.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{PlayerId, Points, Standings, Tournament, TournamentError, TournamentId, compare_lt};

/// ID of a marathon. Assigned by storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(transparent)]
pub struct MarathonId(
    // Exported to TypeScript as `number`: SQLite row IDs stay far below 2^53.
    #[cfg_attr(feature = "specta", specta(type = u32))] pub i64,
);

/// How a stage adds to a player's marathon total.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum MarathonScoring {
    /// The game points scored in the stage.
    Points,
    /// Points for the final place, from the marathon's table.
    PlacePoints,
}

/// Marathon settings as entered in a form.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct MarathonInput {
    pub name: String,
    pub scoring: MarathonScoring,
    /// Points for 1st, 2nd, 3rd … place; lower places get 0.
    pub place_points: Vec<u16>,
}

/// Validated marathon settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct MarathonSettings {
    name: String,
    scoring: MarathonScoring,
    place_points: Vec<u16>,
}

/// A marathon and its stages, in the order they were added.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Marathon {
    pub id: MarathonId,
    pub settings: MarathonSettings,
    pub stages: Vec<TournamentId>,
}

/// Why marathon settings were rejected. Sent to the frontend as a code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, thiserror::Error)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum MarathonError {
    #[error("marathon name is empty")]
    MarathonNameEmpty,
    #[error("marathon name is too long")]
    MarathonNameTooLong,
    #[error("the place-points table is too long or has too many points")]
    InvalidPlacePoints,
    #[error("place points need a table with at least one place")]
    PlacePointsMissing,
}

impl MarathonSettings {
    /// Longest name, in characters.
    pub const MAX_NAME_LEN: usize = 200;
    /// Most places in the table.
    pub const MAX_PLACES: usize = 500;
    /// Most points for one place.
    pub const MAX_PLACE_POINTS: u16 = 1000;

    /// The default table: 25, 20, 16, 13, 11, 10, then one less per place
    /// down to 1 for 15th.
    pub fn default_place_points() -> Vec<u16> {
        vec![25, 20, 16, 13, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1]
    }

    pub fn new(input: MarathonInput) -> Result<Self, MarathonError> {
        let name = input.name.trim();
        if name.is_empty() {
            return Err(MarathonError::MarathonNameEmpty);
        }
        if name.chars().count() > Self::MAX_NAME_LEN {
            return Err(MarathonError::MarathonNameTooLong);
        }
        if input.place_points.len() > Self::MAX_PLACES
            || input
                .place_points
                .iter()
                .any(|&p| p > Self::MAX_PLACE_POINTS)
        {
            return Err(MarathonError::InvalidPlacePoints);
        }
        if input.scoring == MarathonScoring::PlacePoints && input.place_points.is_empty() {
            return Err(MarathonError::PlacePointsMissing);
        }
        Ok(MarathonSettings {
            name: name.to_owned(),
            scoring: input.scoring,
            place_points: input.place_points,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn scoring(&self) -> MarathonScoring {
        self.scoring
    }

    pub fn place_points(&self) -> &[u16] {
        &self.place_points
    }

    /// Points for sharing places `place..=place_to`: their average, rounded to
    /// the nearest half (halves up).
    fn points_for_places(&self, place: u16, place_to: u16) -> Points {
        let of = |p: u16| {
            u32::from(
                self.place_points
                    .get(usize::from(p).saturating_sub(1))
                    .copied()
                    .unwrap_or(0),
            )
        };
        let places = u32::from(place_to.saturating_sub(place)) + 1;
        let sum: u32 = (place..=place_to).map(of).sum();
        // Half-points = round(2 · sum / places).
        Points::from_half_points((4 * sum + places) / (2 * places))
    }
}

/// One stage as the marathon counts it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct MarathonStage {
    pub tournament: TournamentId,
    pub name: String,
    /// Counted: it has at least one closed round.
    pub counted: bool,
    /// The last round counted (0 if none) and how many rounds it has.
    pub after_round: u16,
    pub round_count: u16,
}

/// A player's result in one stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct StageResult {
    /// Game points in the stage.
    pub points: Points,
    pub place: u16,
    pub place_to: u16,
    /// What the stage adds to the marathon total.
    pub score: Points,
}

/// One player's line in the marathon standings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct MarathonRow {
    pub player: PlayerId,
    /// The name as entered in the player's latest stage.
    pub surname: String,
    pub first_name: String,
    pub place: u16,
    pub place_to: u16,
    pub total: Points,
    /// One per stage (same order as [`MarathonStandings::stages`]); `None` if
    /// the player didn't play it or it isn't counted yet.
    pub stages: Vec<Option<StageResult>>,
    /// Tiebreak 1: the best single stage score.
    pub best: Points,
    /// Tiebreak 2: the sum of places in counted stages (a missed one counts as
    /// one below that stage's last place).
    pub place_sum: u32,
}

/// The marathon standings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct MarathonStandings {
    pub stages: Vec<MarathonStage>,
    /// Best first.
    pub rows: Vec<MarathonRow>,
}

/// The combined standings of `stages` (the marathon's tournaments, in order).
pub fn marathon_standings(
    settings: &MarathonSettings,
    stages: &[Tournament],
) -> Result<MarathonStandings, TournamentError> {
    struct Builder {
        surname: String,
        first_name: String,
        stages: Vec<Option<StageResult>>,
    }

    let mut players: HashMap<PlayerId, Builder> = HashMap::new();
    let mut order: Vec<PlayerId> = Vec::new();
    let mut summary = Vec::with_capacity(stages.len());
    // Per counted stage, the place a player who missed it gets.
    let mut missed_place: Vec<Option<u32>> = Vec::with_capacity(stages.len());

    for (index, tournament) in stages.iter().enumerate() {
        let standings: Option<Standings> = match tournament.standings() {
            Ok(s) if s.after_round > 0 => Some(s),
            Ok(_) | Err(TournamentError::NotStarted) => None,
            Err(err) => return Err(err),
        };
        summary.push(MarathonStage {
            tournament: tournament.id(),
            name: tournament.settings().name().to_owned(),
            counted: standings.is_some(),
            after_round: standings.as_ref().map_or(0, |s| s.after_round),
            round_count: tournament.round_count(),
        });
        let Some(standings) = standings else {
            missed_place.push(None);
            continue;
        };
        missed_place.push(Some(
            u32::try_from(standings.ranked.len())
                .unwrap_or(u32::MAX)
                .saturating_add(1),
        ));
        for standing in &standings.ranked {
            let Some(entry) = tournament.player(standing.player) else {
                return Err(TournamentError::PlayerNotInTournament);
            };
            let score = match settings.scoring {
                MarathonScoring::Points => standing.points,
                MarathonScoring::PlacePoints => {
                    settings.points_for_places(standing.place, standing.place_to)
                }
            };
            let builder = players.entry(entry.player_id).or_insert_with(|| {
                order.push(entry.player_id);
                Builder {
                    surname: String::new(),
                    first_name: String::new(),
                    stages: vec![None; stages.len()],
                }
            });
            // The latest stage's spelling wins.
            builder.surname.clone_from(&entry.surname);
            builder.first_name.clone_from(&entry.first_name);
            builder.stages[index] = Some(StageResult {
                points: standing.points,
                place: standing.place,
                place_to: standing.place_to,
                score,
            });
        }
    }

    let mut rows: Vec<MarathonRow> = order
        .into_iter()
        .filter_map(|id| players.remove(&id).map(|b| (id, b)))
        .map(|(player, b)| {
            let total = b.stages.iter().flatten().map(|r| r.score).sum();
            let best = b
                .stages
                .iter()
                .flatten()
                .map(|r| r.score)
                .max()
                .unwrap_or(Points::ZERO);
            let place_sum = b
                .stages
                .iter()
                .zip(&missed_place)
                .filter_map(|(result, missed)| {
                    let missed = (*missed)?;
                    Some(result.map_or(missed, |r| u32::from(r.place)))
                })
                .sum();
            MarathonRow {
                player,
                surname: b.surname,
                first_name: b.first_name,
                place: 0,
                place_to: 0,
                total,
                stages: b.stages,
                best,
                place_sum,
            }
        })
        .collect();

    let key = |r: &MarathonRow| {
        (
            std::cmp::Reverse(r.total),
            std::cmp::Reverse(r.best),
            r.place_sum,
        )
    };
    rows.sort_by(|a, b| {
        key(a)
            .cmp(&key(b))
            .then_with(|| compare_lt(&a.surname, &b.surname))
            .then_with(|| compare_lt(&a.first_name, &b.first_name))
    });
    let mut start = 0;
    while start < rows.len() {
        let end = (start..rows.len())
            .find(|&i| key(&rows[i]) != key(&rows[start]))
            .unwrap_or(rows.len());
        let place = u16::try_from(start + 1).unwrap_or(u16::MAX);
        let place_to = u16::try_from(end).unwrap_or(u16::MAX);
        for row in &mut rows[start..end] {
            row.place = place;
            row.place_to = place_to;
        }
        start = end;
    }
    Ok(MarathonStandings {
        stages: summary,
        rows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GameResult::{self, BlackWin, Draw, WhiteWin};
    use crate::{
        BoardPairing, PairingSystem, Player, PlayerDetails, PlayerInput, RoundPairings,
        SeededPlayer, SeedingRequest, SettingsInput, StartNumber, SwissSettings,
        TournamentPlayerId, TournamentSettings,
    };

    fn settings(scoring: MarathonScoring, place_points: Vec<u16>) -> MarathonSettings {
        MarathonSettings::new(MarathonInput {
            name: "Žiemos maratonas".into(),
            scoring,
            place_points,
        })
        .unwrap()
    }

    /// A one-round Swiss stage of shared players `players` (start numbers in that
    /// order), without tiebreaks so equal scores share a place. Games are
    /// (white, black, result) by start number. `play` false: still a draft.
    fn stage(id: i64, players: &[i64], games: &[(u16, u16, GameResult)], play: bool) -> Tournament {
        let settings = TournamentSettings::new(SettingsInput {
            name: format!("Etapas {id}"),
            pairing_system: PairingSystem::SwissDutch,
            swiss: SwissSettings {
                rounds: 1,
                ..Default::default()
            },
            tiebreaks: Vec::new(),
            bye_points: crate::ByePoints::One,
            ..crate::settings::tests::input()
        })
        .unwrap();
        let mut t = Tournament::new(TournamentId(id), settings);
        let entry = |n: u16| TournamentPlayerId(id * 100 + i64::from(n));
        for (n, &player) in (1u16..).zip(players) {
            let player = Player {
                id: PlayerId(player),
                details: PlayerDetails::new(PlayerInput {
                    surname: format!("Žaidėjas {player}"),
                    first_name: "Ona".into(),
                    ..Default::default()
                })
                .unwrap(),
            };
            t.add_player(entry(n), &player).unwrap();
        }
        if !play {
            return t;
        }
        let numbers = (1u16..=u16::try_from(players.len()).unwrap())
            .map(|n| SeededPlayer {
                id: entry(n),
                start_number: StartNumber::new(n).unwrap(),
            })
            .collect();
        t.assign_start_numbers(SeedingRequest::Manual { numbers })
            .unwrap();
        t.start().unwrap();
        let paired: Vec<u16> = games.iter().flat_map(|&(w, b, _)| [w, b]).collect();
        let bye = (1u16..=u16::try_from(players.len()).unwrap()).find(|n| !paired.contains(n));
        t.add_round(RoundPairings {
            games: games
                .iter()
                .map(|&(w, b, _)| BoardPairing {
                    white: entry(w),
                    black: entry(b),
                })
                .collect(),
            bye: bye.map(entry),
        })
        .unwrap();
        t.publish_round(1).unwrap();
        for (board, &(_, _, result)) in (1u16..).zip(games) {
            t.set_result(1, board, Some(result)).unwrap();
        }
        t.close_round(1).unwrap();
        t
    }

    fn half(h: u32) -> Points {
        Points::from_half_points(h)
    }

    /// (player, place, place_to, total in half-points, best, place sum).
    fn table(s: &MarathonStandings) -> Vec<(i64, u16, u16, u32, u32, u32)> {
        s.rows
            .iter()
            .map(|r| {
                (
                    r.player.0,
                    r.place,
                    r.place_to,
                    r.total.half_points(),
                    r.best.half_points(),
                    r.place_sum,
                )
            })
            .collect()
    }

    /// Stage A: players 1–4; 1 beats 2, 3 draws 4 → 1st: 1; 2nd–3rd: 3 and 4; 4th: 2.
    /// Stage B: players 1, 2, 5; 2 beats 5, 1 has the bye (1 point)
    /// → 1st–2nd: 1 and 2; 3rd: 5. Stage C hasn't started: not counted.
    fn stages() -> Vec<Tournament> {
        vec![
            stage(1, &[1, 2, 3, 4], &[(1, 2, WhiteWin), (3, 4, Draw)], true),
            stage(2, &[1, 2, 5], &[(2, 3, WhiteWin)], true),
            stage(3, &[1, 6], &[], false),
        ]
    }

    #[test]
    fn sums_game_points_over_the_counted_stages() {
        let mut tournaments = stages();
        // Stage B gives its bye 1 point.
        let b = &mut tournaments[1];
        assert_eq!(b.standings().unwrap().ranked[0].points, Points::ONE);

        let s = marathon_standings(&settings(MarathonScoring::Points, Vec::new()), &tournaments)
            .unwrap();
        assert_eq!(
            s.stages.iter().map(|st| st.counted).collect::<Vec<_>>(),
            [true, true, false]
        );
        // Place sums: a missed stage B counts as 4th (3 ranked + 1).
        // 1: 1 + 1; 2: 4 + 1; 3: 2 + 4; 4: 2 + 4; 5: missed A (5th of 4 + 1) + 3.
        assert_eq!(
            table(&s),
            [
                (1, 1, 1, 4, 2, 2),
                (2, 2, 2, 2, 2, 5),
                (3, 3, 4, 1, 1, 6),
                (4, 3, 4, 1, 1, 6),
                (5, 5, 5, 0, 0, 8),
            ]
        );
        let one = &s.rows[0];
        assert_eq!(one.stages.len(), 3);
        assert_eq!(
            one.stages[1],
            Some(StageResult {
                points: Points::ONE,
                place: 1,
                place_to: 2,
                score: Points::ONE,
            })
        );
        assert_eq!(one.stages[2], None);
        // Player 6 is only in the stage that hasn't started.
        assert!(s.rows.iter().all(|r| r.player != PlayerId(6)));
    }

    #[test]
    fn place_points_average_a_shared_place() {
        let s = marathon_standings(
            &settings(MarathonScoring::PlacePoints, vec![25, 20, 16, 13]),
            &stages(),
        )
        .unwrap();
        // A: 1 → 25; 3 and 4 share 2nd–3rd → (20 + 16) / 2 = 18; 2 → 13.
        // B: 1 and 2 share 1st–2nd → 22½; 5 → 16.
        assert_eq!(
            table(&s),
            [
                (1, 1, 1, 95, 50, 2),
                (2, 2, 2, 71, 45, 5),
                (3, 3, 4, 36, 36, 6),
                (4, 3, 4, 36, 36, 6),
                (5, 5, 5, 32, 32, 8),
            ]
        );
    }

    #[test]
    fn shared_places_round_to_the_nearest_half_and_places_past_the_table_get_nothing() {
        let s = settings(MarathonScoring::PlacePoints, vec![10, 6, 5]);
        assert_eq!(s.points_for_places(1, 1), Points::from_whole(10));
        assert_eq!(s.points_for_places(1, 2), half(16));
        // (10 + 6 + 5) / 3 = 7 → 7; (6 + 5 + 0) / 3 = 3.67 → 3½.
        assert_eq!(s.points_for_places(1, 3), Points::from_whole(7));
        assert_eq!(s.points_for_places(2, 4), half(7));
        assert_eq!(s.points_for_places(4, 9), Points::ZERO);
    }

    #[test]
    fn ties_go_to_the_better_best_stage_then_the_lower_place_sum() {
        // A: 1 beats 2, 3 draws 4. B: 1 loses to 4, 3 draws 2.
        let tournaments = [
            stage(1, &[1, 2, 3, 4], &[(1, 2, WhiteWin), (3, 4, Draw)], true),
            stage(2, &[1, 4, 3, 2], &[(1, 2, BlackWin), (3, 4, Draw)], true),
        ];
        let s = marathon_standings(&settings(MarathonScoring::Points, Vec::new()), &tournaments)
            .unwrap();
        // 4: ½ + 1; 1: 1 + 0 (best 1); 3: ½ + ½ (best ½) → 1 ahead of 3 on best
        // stage although 3 has the lower place sum (2 + 2 against 1 + 4).
        assert_eq!(
            table(&s),
            [
                (4, 1, 1, 3, 2, 3),
                (1, 2, 2, 2, 2, 5),
                (3, 3, 3, 2, 1, 4),
                (2, 4, 4, 1, 1, 6)
            ]
        );

        // Equal total and best: the place sum decides, a missed stage counting
        // one below its last place. A: 1 and 3 both win (shared 1st–2nd);
        // B: 1 loses to 2, 3 and 4 are absent (3rd of 2 + 1).
        let tournaments = [
            stage(
                1,
                &[1, 2, 3, 4],
                &[(1, 2, WhiteWin), (3, 4, WhiteWin)],
                true,
            ),
            stage(2, &[1, 2], &[(1, 2, BlackWin)], true),
        ];
        let s = marathon_standings(&settings(MarathonScoring::Points, Vec::new()), &tournaments)
            .unwrap();
        // 2 also ends on 1 point (best 1), with places 3 + 1: 2 and 3 share 2nd–3rd.
        assert_eq!(
            table(&s),
            [
                (1, 1, 1, 2, 2, 1 + 2),
                (2, 2, 3, 2, 2, 3 + 1),
                (3, 2, 3, 2, 2, 1 + 3),
                (4, 4, 4, 0, 0, 3 + 3)
            ]
        );
    }

    #[test]
    fn checks_the_settings() {
        let input = |name: &str, scoring, place_points: Vec<u16>| MarathonInput {
            name: name.into(),
            scoring,
            place_points,
        };
        let points = MarathonScoring::Points;
        let place = MarathonScoring::PlacePoints;
        assert_eq!(
            MarathonSettings::new(input("  ", points, vec![])),
            Err(MarathonError::MarathonNameEmpty)
        );
        assert_eq!(
            MarathonSettings::new(input(&"ž".repeat(201), points, vec![])),
            Err(MarathonError::MarathonNameTooLong)
        );
        assert_eq!(
            MarathonSettings::new(input("M", place, vec![])),
            Err(MarathonError::PlacePointsMissing)
        );
        assert_eq!(
            MarathonSettings::new(input("M", place, vec![1001])),
            Err(MarathonError::InvalidPlacePoints)
        );
        let ok = MarathonSettings::new(input(
            " Maratonas ",
            place,
            MarathonSettings::default_place_points(),
        ))
        .unwrap();
        assert_eq!(ok.name(), "Maratonas");
        assert_eq!(ok.place_points().len(), 15);
        assert_eq!(ok.place_points()[..6], [25, 20, 16, 13, 11, 10]);
    }
}
