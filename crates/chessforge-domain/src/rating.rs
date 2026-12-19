//! Rating changes and performance ratings (an estimate: FIDE calculates the official
//! figures for the whole rating period).
//!
//! Follows the FIDE Rating Regulations (Handbook B.02, effective 1 March 2024, with the
//! amendment of 1 October 2025) and the FIDE Rapid and Blitz Rating Regulations
//! (effective 1 March 2024, with the amendment of 1 December 2024). Decisions where the
//! regulations leave a choice are in docs/spec.md §8.
//!
//! No floats: expected scores are in hundredths of a point, and rating changes in
//! hundredths of a rating point until the final rounding.

use serde::Serialize;

use crate::{
    Color, Points, Rating, Ratings, RoundStatus, TimeControl, Tournament, TournamentError,
    TournamentPlayer, TournamentPlayerId, TournamentStatus,
};

/// A K-factor (the multiplier for a rating change). FIDE uses 40, 20 and 10, and lower
/// values when the 700 cap applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(transparent)]
pub struct KFactor(u8);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("K-factor must be 1 to 40")]
pub struct InvalidKFactor;

impl KFactor {
    pub const MAX: u8 = 40;

    pub fn new(k: u8) -> Result<Self, InvalidKFactor> {
        if (1..=Self::MAX).contains(&k) {
            Ok(KFactor(k))
        } else {
            Err(InvalidKFactor)
        }
    }

    pub fn get(self) -> u8 {
        self.0
    }

    /// FIDE's 40, 20 and 10, for the crate's own calculations.
    pub(crate) const K40: KFactor = KFactor(40);
    pub(crate) const K20: KFactor = KFactor(20);
    pub(crate) const K10: KFactor = KFactor(10);

    /// B.02 8.3.3: if K × games in the rating period exceeds 700, K becomes the largest
    /// whole number such that K × games does not exceed 700.
    pub fn capped(self, games: u16) -> KFactor {
        match u8::try_from(700 / u32::from(games.max(1))) {
            Ok(cap) if cap < self.0 => KFactor(cap.max(1)),
            _ => self,
        }
    }
}

/// The K-factor the app suggests for a player (`None` if unrated), from what it knows.
///
/// B.02 8.3.3: 40 until the end of the year of the player's 18th birthday while rated
/// under 2300; 10 once the published rating has reached 2400; otherwise 20. The app
/// can't know whether a player has 30 rated games yet (K 40) or once reached 2400 and
/// dropped below (K 10), so the arbiter confirms K against the player's FIDE profile.
pub fn suggested_k_factor(
    rating: Option<Rating>,
    birth_year: Option<u16>,
    year: u16,
) -> Option<KFactor> {
    let rating = rating?.get();
    let junior = birth_year.is_some_and(|born| year <= born.saturating_add(18));
    Some(KFactor(if junior && rating < 2300 {
        40
    } else if rating >= 2400 {
        10
    } else {
        20
    }))
}

/// Upper bounds of the rating difference D and the expected score of the higher-rated
/// player in hundredths (B.02 table 8.1.2). Above 735 it is 100.
const PD_TABLE: [(u16, u8); 50] = [
    (3, 50),
    (10, 51),
    (17, 52),
    (25, 53),
    (32, 54),
    (39, 55),
    (46, 56),
    (53, 57),
    (61, 58),
    (68, 59),
    (76, 60),
    (83, 61),
    (91, 62),
    (98, 63),
    (106, 64),
    (113, 65),
    (121, 66),
    (129, 67),
    (137, 68),
    (145, 69),
    (153, 70),
    (162, 71),
    (170, 72),
    (179, 73),
    (188, 74),
    (197, 75),
    (206, 76),
    (215, 77),
    (225, 78),
    (235, 79),
    (245, 80),
    (256, 81),
    (267, 82),
    (278, 83),
    (290, 84),
    (302, 85),
    (315, 86),
    (328, 87),
    (344, 88),
    (357, 89),
    (374, 90),
    (391, 91),
    (411, 92),
    (432, 93),
    (456, 94),
    (484, 95),
    (517, 96),
    (559, 97),
    (619, 98),
    (735, 99),
];

/// dp for a percentage score p of 50 to 100 (B.02 table 8.1.1). Below 50, dp is
/// −dp(100 − p).
const DP_TABLE: [u16; 51] = [
    0, 7, 14, 21, 29, 36, 43, 50, 57, 65, 72, 80, 87, 95, 102, 110, 117, 125, 133, 141, 149, 158,
    166, 175, 184, 193, 202, 211, 220, 230, 240, 251, 262, 273, 284, 296, 309, 322, 336, 351, 366,
    383, 401, 422, 444, 470, 501, 538, 589, 677, 800,
];

/// Whether a game between these ratings is rated (rapid/blitz 7.3.1, from
/// 1 December 2024: not if the difference is 600 or more and one player is above 2600).
/// Checkers (local rating only) follows the standard rules.
pub fn is_rated_pairing(own: Rating, opponent: Rating, time_control: TimeControl) -> bool {
    let difference = own.get().abs_diff(opponent.get());
    matches!(time_control, TimeControl::Standard | TimeControl::Checkers)
        || difference < 600
        || (own.get() <= 2600 && opponent.get() <= 2600)
}

/// A player's expected score against an opponent, in hundredths of a point.
///
/// A difference over 400 counts as 400 (standard 8.3.1: only for players rated below
/// 2650; rapid and blitz 7.3.1: for everyone).
pub fn expected_score(own: Rating, opponent: Rating, time_control: TimeControl) -> u8 {
    let mut difference = own.get().abs_diff(opponent.get());
    let standard_rules = matches!(time_control, TimeControl::Standard | TimeControl::Checkers);
    if !standard_rules || own.get() < 2650 {
        difference = difference.min(400);
    }
    let higher = PD_TABLE
        .iter()
        .find(|&&(max, _)| difference <= max)
        .map_or(100, |&(_, pd)| pd);
    if own >= opponent {
        higher
    } else {
        100 - higher
    }
}

/// dp for a fractional score `p` in hundredths (0 to 100).
pub(crate) fn dp(p: u32) -> i32 {
    let entry = |p: u32| {
        usize::try_from(p.saturating_sub(50))
            .ok()
            .and_then(|i| DP_TABLE.get(i))
            .map_or(800, |&dp| i32::from(dp))
    };
    if p >= 50 { entry(p) } else { -entry(100 - p) }
}

/// Rounds hundredths to a whole number, 0.5 away from zero (B.02 8.3.4).
pub(crate) fn round_hundredths(hundredths: i32) -> i32 {
    let rounded = (hundredths.abs() + 50) / 100;
    if hundredths < 0 { -rounded } else { rounded }
}

/// One rated game in a player's rating calculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct RatedGame {
    pub round: u16,
    pub opponent: TournamentPlayerId,
    pub opponent_rating: Rating,
    pub score: Points,
    /// Expected score in hundredths of a point (0 for an unrated player).
    pub expected: u8,
    /// (score − expected) × K, in hundredths of a rating point: 430 is +4.30.
    /// `None` for an unrated player (no K).
    pub change: Option<i32>,
}

/// A player's rating calculation for the tournament.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct RatingReport {
    pub player: TournamentPlayerId,
    /// The rating used: the tournament's time control, or for rapid and blitz the
    /// standard rating if the player has none (rapid/blitz 7.2.1). `None` = unrated.
    pub rating: Option<Rating>,
    /// A rapid or blitz event uses the player's standard rating (they have none for
    /// the time control).
    pub uses_standard_rating: bool,
    /// The K used, after the 700 cap. `None` for unrated players.
    pub k_factor: Option<KFactor>,
    /// The K before the 700 cap: the confirmed one, else the suggestion.
    pub k_factor_before_cap: Option<KFactor>,
    /// The K the app suggests (see [`suggested_k_factor`]). `None` for unrated players.
    pub suggested_k_factor: Option<KFactor>,
    /// Whether the arbiter confirmed K (otherwise it is the app's suggestion).
    pub k_confirmed: bool,
    /// Played games against rated opponents, in round order.
    pub games: Vec<RatedGame>,
    /// Score in the rated games.
    pub score: Points,
    /// Sum of expected scores, in hundredths of a point.
    pub expected: u32,
    /// The rating change, rounded. `None` for unrated players.
    pub change: Option<i32>,
    /// Ra + dp (see [`Tournament::rating_reports`]). `None` without rated games.
    pub performance: Option<i32>,
}

/// The rating used in calculations for a time control: its own, or for rapid and
/// blitz the standard rating if the player has none (7.2.1).
pub fn calculation_rating(ratings: Ratings, time_control: TimeControl) -> Option<Rating> {
    ratings
        .for_time_control(time_control)
        .or(match time_control {
            TimeControl::Standard | TimeControl::Checkers => None,
            TimeControl::Rapid | TimeControl::Blitz => ratings.standard,
        })
}

impl Tournament {
    /// The rating used for a player in calculations: the tournament's time control,
    /// or for rapid and blitz the standard rating if the player has none (7.2.1).
    pub fn calculation_rating(&self, player: &TournamentPlayer) -> Option<Rating> {
        calculation_rating(player.ratings, self.settings.time_control())
    }

    /// The K the app suggests for a player (see [`suggested_k_factor`]), using the year
    /// the tournament ends.
    pub fn suggested_k_factor(&self, player: &TournamentPlayer) -> Option<KFactor> {
        suggested_k_factor(
            self.calculation_rating(player),
            player.birth_year,
            self.settings.end_date().year(),
        )
    }

    /// Records the K the arbiter confirmed (`None` to go back to the suggestion).
    pub fn set_k_factor(
        &mut self,
        player: TournamentPlayerId,
        k_factor: Option<KFactor>,
    ) -> Result<(), TournamentError> {
        let entry = self
            .players
            .iter_mut()
            .find(|p| p.id == player)
            .ok_or(TournamentError::PlayerNotInTournament)?;
        entry.k_factor = k_factor;
        Ok(())
    }

    /// Rating calculations after the last closed round, one per player in entry order.
    pub fn rating_reports(&self) -> Result<Vec<RatingReport>, TournamentError> {
        let last_closed = self
            .rounds
            .iter()
            .filter(|r| r.status == RoundStatus::Closed)
            .map(|r| r.number)
            .max()
            .unwrap_or(0);
        self.rating_reports_after(last_closed)
    }

    /// Rating calculations counting rounds 1 to `round`, which must be closed.
    ///
    /// Rated games are games played over the board (not forfeits or byes) between two
    /// rated players (B.02 5.1, 8.3.1). Played games of a player withdrawn with
    /// "Annul" are still rated: FIDE rates every game where both players made a move.
    ///
    /// Performance (as chess-results calculates it): Ra is the average rating of the
    /// rated opponents, rounded to a whole number; p is the score fraction rounded to
    /// hundredths; performance = Ra + dp(p). Both roundings: 0.5 up.
    pub fn rating_reports_after(&self, round: u16) -> Result<Vec<RatingReport>, TournamentError> {
        if self.status == TournamentStatus::Draft {
            return Err(TournamentError::NotStarted);
        }
        if round > 0 {
            let r = self.round(round).ok_or(TournamentError::RoundNotFound)?;
            if r.status != RoundStatus::Closed {
                return Err(TournamentError::RoundNotClosed);
            }
        }
        let time_control = self.settings.time_control();

        Ok(self
            .players
            .iter()
            .map(|player| {
                let rating = self.calculation_rating(player);
                let mut games = Vec::new();
                for r in self.rounds.iter().filter(|r| r.number <= round) {
                    let Some(board) = r.board_of(player.id) else {
                        continue;
                    };
                    let (Some(game), Some(result)) = (r.game(board), r.result(board)) else {
                        continue;
                    };
                    if !result.is_played() {
                        continue;
                    }
                    let (color, opponent) = if game.white == player.id {
                        (Color::White, game.black)
                    } else {
                        (Color::Black, game.white)
                    };
                    let Some(opponent_rating) = self
                        .player(opponent)
                        .and_then(|o| self.calculation_rating(o))
                    else {
                        continue; // unrated opponent: not rated (8.3.1)
                    };
                    if rating
                        .is_some_and(|own| !is_rated_pairing(own, opponent_rating, time_control))
                    {
                        continue;
                    }
                    games.push(RatedGame {
                        round: r.number,
                        opponent,
                        opponent_rating,
                        score: result.points(color),
                        expected: rating
                            .map_or(0, |own| expected_score(own, opponent_rating, time_control)),
                        change: None,
                    });
                }

                let count = u16::try_from(games.len()).unwrap_or(u16::MAX);
                let confirmed = player.k_factor;
                let suggested = self.suggested_k_factor(player);
                let before_cap = rating.and_then(|_| confirmed.or(suggested));
                let k_factor = before_cap.map(|k| k.capped(count));
                if let Some(k) = k_factor {
                    for g in &mut games {
                        let delta = i32::try_from(g.score.half_points() * 50).unwrap_or(0)
                            - i32::from(g.expected);
                        g.change = Some(delta * i32::from(k.get()));
                    }
                }
                let score: Points = games.iter().map(|g| g.score).sum();
                let expected = games.iter().map(|g| u32::from(g.expected)).sum();
                let change =
                    k_factor.map(|_| round_hundredths(games.iter().filter_map(|g| g.change).sum()));

                let n = u32::from(count);
                let performance = (n > 0).then(|| {
                    let total: u32 = games
                        .iter()
                        .map(|g| u32::from(g.opponent_rating.get()))
                        .sum();
                    let average = (2 * total + n) / (2 * n);
                    let p = (score.half_points() * 100 + n) / (2 * n);
                    i32::try_from(average).unwrap_or(0) + dp(p)
                });

                RatingReport {
                    player: player.id,
                    rating,
                    k_factor,
                    uses_standard_rating: rating.is_some()
                        && player.ratings.for_time_control(time_control).is_none(),
                    k_factor_before_cap: before_cap,
                    suggested_k_factor: suggested,
                    k_confirmed: rating.is_some() && confirmed.is_some(),
                    games,
                    score,
                    expected,
                    change,
                    performance,
                }
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::settings::tests::input as settings_input;
    use crate::{
        Game, GameResult, PlayerId, Ratings, Round, Seeding, SettingsInput, StartNumber,
        TournamentId, TournamentParts, TournamentSettings, Withdrawal, WithdrawalTreatment,
    };

    use GameResult::*;

    fn r(rating: u16) -> Rating {
        Rating::new(rating).unwrap()
    }
    fn k(k: u8) -> KFactor {
        KFactor::new(k).unwrap()
    }
    fn id(n: u16) -> TournamentPlayerId {
        TournamentPlayerId(i64::from(n))
    }

    #[test]
    fn expected_score_follows_the_fide_table() {
        let s = |a, b| expected_score(r(a), r(b), TimeControl::Standard);
        assert_eq!(s(2000, 2000), 50);
        assert_eq!(s(2003, 2000), 50);
        assert_eq!(s(2004, 2000), 51);
        assert_eq!(s(2000, 2004), 49);
        assert_eq!(s(2039, 2000), 55);
        assert_eq!(s(2040, 2000), 56);
        // Over 2650 the real difference is used: 735 → .99, 736 → 1.00.
        assert_eq!(s(2735, 2000), 99);
        assert_eq!(s(2736, 2000), 100);
    }

    #[test]
    fn four_hundred_point_rule() {
        let standard = |a, b| expected_score(r(a), r(b), TimeControl::Standard);
        let rapid = |a, b| expected_score(r(a), r(b), TimeControl::Rapid);
        // Standard, below 2650: 600 counts as 400.
        assert_eq!(standard(2600, 2000), 92);
        assert_eq!(standard(2000, 2600), 8);
        // Standard, 2650 and above: the real difference (500 → .96) for that player
        // only; the 2200 player still uses 400.
        assert_eq!(standard(2700, 2200), 96);
        assert_eq!(standard(2200, 2700), 8);
        assert_eq!(standard(2649, 2149), 92);
        // Rapid and blitz: 400 for everyone.
        assert_eq!(rapid(2700, 2200), 92);
        assert_eq!(expected_score(r(2700), r(2200), TimeControl::Blitz), 92);
    }

    #[test]
    fn rapid_and_blitz_skip_big_differences_above_2600() {
        let rated = |a, b, tc| is_rated_pairing(r(a), r(b), tc);
        assert!(!rated(2650, 2050, TimeControl::Rapid));
        assert!(!rated(2050, 2650, TimeControl::Blitz));
        assert!(rated(2650, 2051, TimeControl::Rapid)); // 599
        assert!(rated(2600, 1900, TimeControl::Rapid)); // not above 2600
        assert!(rated(2800, 1500, TimeControl::Standard));
    }

    #[test]
    fn dp_table() {
        assert_eq!(dp(50), 0);
        assert_eq!(dp(71), 158);
        assert_eq!(dp(43), -50);
        assert_eq!(dp(99), 677);
        assert_eq!(dp(100), 800);
        assert_eq!(dp(0), -800);
    }

    #[test]
    fn rounding_is_half_away_from_zero() {
        assert_eq!(round_hundredths(50), 1);
        assert_eq!(round_hundredths(-50), -1);
        assert_eq!(round_hundredths(49), 0);
        assert_eq!(round_hundredths(-49), 0);
        assert_eq!(round_hundredths(3060), 31);
        assert_eq!(round_hundredths(-150), -2);
    }

    #[test]
    fn k_factor_range_and_cap() {
        assert!(KFactor::new(0).is_err());
        assert!(KFactor::new(41).is_err());
        assert_eq!(k(40).capped(17), k(40)); // 680
        assert_eq!(k(40).capped(18), k(38)); // 684
        assert_eq!(k(40).capped(19), k(36)); // 684; 37 × 19 = 703
        assert_eq!(k(20).capped(19), k(20));
        assert_eq!(k(10).capped(100), k(7));
        assert_eq!(k(40).capped(0), k(40));
    }

    #[test]
    fn suggested_k_factors() {
        let s = |rating, born| suggested_k_factor(Some(r(rating)), born, 2026);
        // Until the end of the year of the 18th birthday, under 2300.
        assert_eq!(s(2299, Some(2008)), Some(k(40)));
        assert_eq!(s(2299, Some(2007)), Some(k(20)));
        assert_eq!(s(2300, Some(2010)), Some(k(20)));
        assert_eq!(s(2399, None), Some(k(20)));
        assert_eq!(s(2400, None), Some(k(10)));
        assert_eq!(suggested_k_factor(None, Some(2010), 2026), None);
    }

    proptest! {
        /// Below 2650 the two players' expected scores always add up to 1.
        #[test]
        fn expected_scores_add_up(a in 1000u16..2650, b in 1000u16..2650, rapid: bool) {
            let tc = if rapid { TimeControl::Rapid } else { TimeControl::Standard };
            prop_assert_eq!(
                u16::from(expected_score(r(a), r(b), tc)) + u16::from(expected_score(r(b), r(a), tc)),
                100
            );
        }
    }

    /// Players: 1 = 2039 (K 10 confirmed), 2 = 2000, 3 = unrated, 4 = 1800.
    fn tournament(
        time_control: TimeControl,
        rounds: Vec<Vec<(u16, u16, Option<GameResult>)>>,
        withdrawals: Vec<Withdrawal>,
    ) -> Tournament {
        let ratings = [Some(2039), Some(2000), None, Some(1800)];
        let players = (1u16..=4)
            .zip(ratings)
            .map(|(n, rating)| TournamentPlayer {
                id: id(n),
                player_id: PlayerId(i64::from(n)),
                surname: format!("Žaidėjas {n}"),
                first_name: "Jonas".into(),
                fide_id: None,
                ratings: Ratings {
                    standard: rating.map(r),
                    ..Ratings::default()
                },
                title: None,
                city: None,
                club: None,
                birth_year: None,
                sex: None,
                start_number: StartNumber::new(n),
                k_factor: (n == 1).then(|| k(10)),
            })
            .collect();
        let rounds = rounds
            .into_iter()
            .zip(1u16..)
            .map(|(games, number)| {
                let games = games
                    .into_iter()
                    .map(|(w, b, result)| Game {
                        kind: crate::GameKind::Chess,
                        white: id(w),
                        black: id(b),
                        result,
                    })
                    .collect();
                Round::from_parts(number, RoundStatus::Closed, games, None, vec![])
            })
            .collect();
        Tournament::from_parts(TournamentParts {
            id: TournamentId(1),
            settings: TournamentSettings::new(SettingsInput {
                time_control,
                ..settings_input()
            })
            .unwrap(),
            status: TournamentStatus::Started,
            players,
            seeding: Some(Seeding::Manual),
            rounds,
            withdrawals,
            first_color: None,
        })
        .unwrap()
    }

    fn rounds() -> Vec<Vec<(u16, u16, Option<GameResult>)>> {
        vec![
            vec![(1, 2, Some(Draw)), (3, 4, Some(WhiteWin))],
            vec![(1, 3, Some(WhiteWin)), (4, 2, Some(WhiteForfeitWin))],
            vec![(4, 1, Some(BlackWin)), (2, 3, Some(Draw))],
        ]
    }

    #[test]
    fn rating_changes_by_hand() {
        let t = tournament(TimeControl::Standard, rounds(), vec![]);
        let reports = t.rating_reports().unwrap();
        let [p1, p2, p3, p4] = &reports[..] else {
            panic!("four reports");
        };

        // 1 (2039, K 10): draw with 2000 (expected .55) −0.50; beat 1800 (expected .80)
        // +2.00; the unrated opponent doesn't count. +1.50 → +2.
        assert_eq!(p1.k_factor, Some(k(10)));
        assert!(p1.k_confirmed);
        let changes: Vec<_> = p1.games.iter().map(|g| (g.round, g.change)).collect();
        assert_eq!(changes, [(1, Some(-50)), (3, Some(200))]);
        assert_eq!(p1.change, Some(2));
        assert_eq!(p1.expected, 135);
        // Ra 1900, 75% → dp 193.
        assert_eq!(p1.performance, Some(2093));

        // 2 (2000, suggested K 20): draw with 2039 (expected .45) +0.10 × 20 = +1.
        // The forfeit win and the game against the unrated player don't count.
        assert!(!p2.k_confirmed);
        assert_eq!(p2.k_factor, Some(k(20)));
        assert_eq!(p2.games.len(), 1);
        assert_eq!(p2.change, Some(1));

        // 3, unrated: no change, but a performance from rated opponents:
        // Ra (1800 + 2039 + 2000) / 3 = 1946.33 → 1946, 50% → 1946.
        assert_eq!((p3.rating, p3.k_factor, p3.change), (None, None, None));
        assert_eq!(p3.games.len(), 3);
        assert_eq!(p3.performance, Some(1946));

        // 4 (1800, K 20): lost to 2039 (expected .20) −0.20 × 20 = −4.
        assert_eq!(p4.change, Some(-4));
    }

    #[test]
    fn played_games_of_an_annulled_player_are_still_rated() {
        let mut rounds = rounds();
        rounds[1][1].2 = None; // 4-2 not played: 2 withdrew
        rounds[2][1].2 = None; // 2-3 not played
        let t = tournament(
            TimeControl::Standard,
            rounds,
            vec![Withdrawal {
                player: id(2),
                treatment: WithdrawalTreatment::Annul,
                from_round: 2,
            }],
        );
        let reports = t.rating_reports().unwrap();
        assert_eq!(reports[0].games[0].opponent, id(2));
        assert_eq!(reports[1].change, Some(1));
    }

    #[test]
    fn rapid_uses_the_standard_rating_when_there_is_no_rapid_rating() {
        let t = tournament(TimeControl::Rapid, rounds(), vec![]);
        let player = t.player(id(2)).unwrap();
        assert_eq!(player.ratings.rapid, None);
        assert_eq!(t.calculation_rating(player), Some(r(2000)));
        assert_eq!(t.rating_reports().unwrap()[1].change, Some(1));
        assert!(t.rating_reports().unwrap()[1].uses_standard_rating);
        let standard = tournament(TimeControl::Standard, rounds(), vec![]);
        assert!(!standard.rating_reports().unwrap()[1].uses_standard_rating);
    }

    #[test]
    fn before_round_one_and_errors() {
        let t = tournament(TimeControl::Standard, vec![], vec![]);
        let reports = t.rating_reports().unwrap();
        assert!(
            reports
                .iter()
                .all(|r| r.games.is_empty() && r.performance.is_none())
        );
        assert_eq!(reports[0].change, Some(0));
        assert_eq!(
            t.rating_reports_after(1),
            Err(TournamentError::RoundNotFound)
        );
    }

    #[test]
    fn reports_show_the_suggested_k_and_k_before_the_cap() {
        let t = tournament(TimeControl::Standard, rounds(), vec![]);
        let reports = t.rating_reports().unwrap();
        // Player 1: K 10 confirmed, suggestion 20 (2039, no birth year).
        assert_eq!(reports[0].suggested_k_factor, Some(k(20)));
        assert_eq!(reports[0].k_factor_before_cap, Some(k(10)));
        assert_eq!(reports[0].k_factor, Some(k(10)));
        // Player 3 is unrated: no K at all.
        assert_eq!(reports[2].suggested_k_factor, None);
        assert_eq!(reports[2].k_factor_before_cap, None);
    }

    #[test]
    fn the_700_cap_shows_in_the_report() {
        // 20 players, single round-robin (19 games each), all draws; player 1 has K 40.
        let n = 20u16;
        let players = (1..=n)
            .map(|i| TournamentPlayer {
                id: id(i),
                player_id: PlayerId(i64::from(i)),
                surname: format!("Žaidėjas {i}"),
                first_name: "Jonas".into(),
                fide_id: None,
                ratings: Ratings {
                    standard: Some(r(2000)),
                    ..Ratings::default()
                },
                title: None,
                city: None,
                club: None,
                birth_year: None,
                sex: None,
                start_number: StartNumber::new(i),
                k_factor: (i == 1).then(|| k(40)),
            })
            .collect();
        // Circle method: slot 0 fixed, the others rotate.
        let rounds = (0..n - 1)
            .map(|round| {
                let at = |slot: u16| {
                    if slot == 0 {
                        1
                    } else {
                        (slot - 1 + round) % (n - 1) + 2
                    }
                };
                let games = (0..n / 2)
                    .map(|i| Game {
                        kind: crate::GameKind::Chess,
                        white: id(at(i)),
                        black: id(at(n - 1 - i)),
                        result: Some(Draw),
                    })
                    .collect();
                Round::from_parts(round + 1, RoundStatus::Closed, games, None, vec![])
            })
            .collect();
        let t = Tournament::from_parts(TournamentParts {
            id: TournamentId(1),
            settings: TournamentSettings::new(settings_input()).unwrap(),
            status: TournamentStatus::Finished,
            players,
            seeding: Some(Seeding::Manual),
            rounds,
            withdrawals: vec![],
            first_color: None,
        })
        .unwrap();
        let report = &t.rating_reports().unwrap()[0];
        assert_eq!(report.games.len(), 19);
        assert_eq!(report.k_factor_before_cap, Some(k(40)));
        assert_eq!(report.k_factor, Some(k(36))); // 700 / 19 = 36.8
    }

    #[test]
    fn arbiter_confirms_or_clears_k() {
        let mut t = tournament(TimeControl::Standard, rounds(), vec![]);
        t.set_k_factor(id(2), Some(k(40))).unwrap();
        assert_eq!(t.rating_reports().unwrap()[1].change, Some(2)); // 0.05 × 40
        t.set_k_factor(id(1), None).unwrap();
        assert!(!t.rating_reports().unwrap()[0].k_confirmed);
        assert_eq!(
            t.set_k_factor(id(9), None),
            Err(TournamentError::PlayerNotInTournament)
        );
    }
}
