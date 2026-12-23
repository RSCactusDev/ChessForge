use serde::{Deserialize, Serialize};

use crate::player::{Rating, Ratings};
use crate::{ByePoints, Chess960Settings, Date};

/// Time-control category. Selects which FIDE rating the tournament uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum TimeControl {
    #[default]
    Standard,
    Rapid,
    Blitz,
    /// Checkers (draughts): players' chess standard rating is used, FIDE doesn't
    /// rate it, and it has its own local club rating.
    Checkers,
}

impl Ratings {
    /// The rating for a time control, or `None` if unrated in it.
    pub fn for_time_control(self, time_control: TimeControl) -> Option<Rating> {
        match time_control {
            TimeControl::Standard => self.standard,
            TimeControl::Rapid => self.rapid,
            TimeControl::Blitz => self.blitz,
            // Checkers uses the chess standard rating (the arbiter's choice, 2026-12-19).
            TimeControl::Checkers => self.standard,
        }
    }
}

/// How pairings are made. Swiss will be added here later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum PairingSystem {
    /// Everyone plays everyone once.
    #[default]
    SingleRoundRobin,
    /// Everyone plays everyone twice, once with each color.
    DoubleRoundRobin,
    /// FIDE Dutch Swiss system (C.04.3), paired by bbpPairings.
    SwissDutch,
}

impl PairingSystem {
    /// How many times each pair of players meets.
    pub fn cycles(self) -> u16 {
        match self {
            PairingSystem::SingleRoundRobin | PairingSystem::SwissDutch => 1,
            PairingSystem::DoubleRoundRobin => 2,
        }
    }

    pub fn is_swiss(self) -> bool {
        self == PairingSystem::SwissDutch
    }

    /// Total round-robin rounds for `players` players. With an odd count, one player
    /// sits out each round, so the count is the same as for one player more. (A Swiss
    /// tournament's rounds are a setting: [`TournamentSettings::round_count`].)
    pub fn round_count(self, players: usize) -> u16 {
        let players = u16::try_from(players).unwrap_or(u16::MAX - 1);
        if players < 2 {
            return 0;
        }
        (players + players % 2 - 1) * self.cycles()
    }
}

/// Who has White on board 1 in round 1 of a Swiss tournament (the top seed's
/// color; FIDE C.04.3 decides it by lot).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum FirstColor {
    /// Drawn by lot when round 1 is paired.
    #[default]
    Lot,
    White,
    Black,
}

/// Swiss settings. Ignored for round-robin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct SwissSettings {
    /// Number of rounds, 1 to [`SwissSettings::MAX_ROUNDS`].
    pub rounds: u16,
    pub first_color: FirstColor,
    /// Most ½-point byes a player may ask for.
    pub max_half_byes: u16,
    /// No ½-point byes in the last this many rounds.
    pub no_half_byes_last: u16,
}

impl SwissSettings {
    /// The TRF format has room for 99 rounds.
    pub const MAX_ROUNDS: u16 = 99;

    /// The most rounds that comfortably suit `players`: half of them. A rule of
    /// thumb, not a FIDE rule: with more rounds, the last ones often have no
    /// pairing without a rematch (spec §5).
    pub fn recommended_max_rounds(players: usize) -> u16 {
        u16::try_from(players / 2).unwrap_or(u16::MAX)
    }

    /// Whether to warn that these rounds are too many for `players` (2 or more;
    /// fewer can't be judged yet). Only a warning: the arbiter may go ahead.
    pub fn too_many_rounds_for(&self, players: usize) -> bool {
        players >= 2 && self.rounds > Self::recommended_max_rounds(players)
    }
}

impl Default for SwissSettings {
    fn default() -> Self {
        SwissSettings {
            rounds: 7,
            first_color: FirstColor::Lot,
            max_half_byes: 1,
            no_half_byes_last: 2,
        }
    }
}

/// Round order in a double round-robin. Ignored for single round-robin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum DoubleRoundRobinOrder {
    /// FIDE's recommendation (C.05 Annex 1): the last two rounds of the first cycle
    /// are swapped "to avoid three consecutive games with the same colour".
    #[default]
    FideRecommended,
    /// The Berger table as printed, twice. Used by many events (e.g. the 2026
    /// Candidates), but some players get three same colors in a row.
    PlainBerger,
}

/// A tiebreak (FIDE Tiebreak Regulations, Handbook C.07, version of 1 March 2026).
/// Calculated in [`crate::Standings`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum Tiebreak {
    /// DE (Art. 6): points scored against the other tied players.
    DirectEncounter,
    /// SB (9.1): for each game, the opponent's score times the points scored against them.
    SonnebornBerger,
    /// WIN (7.1): rounds won with or without playing (forfeit wins and 1-point byes count).
    Wins,
    /// WON (7.2): games won over the board.
    GamesWon,
    /// KS (9.2): points scored against players with at least 50% of the maximum score.
    Koya,
    /// BH (8.1): the sum of the opponents' scores, with unplayed rounds per Art. 16.
    /// Swiss only (not for round-robin, note to Art. 8).
    Buchholz,
    /// BH-C1 (14.1): Buchholz without the least significant value; a voluntary
    /// unplayed round's is cut first (16.5). Swiss only.
    BuchholzCut1,
}

impl Tiebreak {
    /// Buchholz tiebreaks: FIDE C.07 Art. 8 rules them out for round-robin.
    pub fn is_swiss_only(self) -> bool {
        matches!(self, Tiebreak::Buchholz | Tiebreak::BuchholzCut1)
    }
}

/// Tiebreaks in the order they're applied. No tiebreak appears twice; may be empty.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(transparent)]
pub struct TiebreakOrder(Vec<Tiebreak>);

impl TiebreakOrder {
    /// Default order for round-robin.
    /// Confirmed by the club's arbiter (spec §7).
    pub fn round_robin_default() -> Self {
        TiebreakOrder(vec![
            Tiebreak::DirectEncounter,
            Tiebreak::SonnebornBerger,
            Tiebreak::Wins,
            Tiebreak::Koya,
        ])
    }

    /// Default order for Swiss: BH-C1, BH, SB, WIN.
    pub fn swiss_default() -> Self {
        TiebreakOrder(vec![
            Tiebreak::BuchholzCut1,
            Tiebreak::Buchholz,
            Tiebreak::SonnebornBerger,
            Tiebreak::Wins,
        ])
    }

    pub fn new(tiebreaks: Vec<Tiebreak>) -> Result<Self, SettingsError> {
        for (i, tiebreak) in tiebreaks.iter().enumerate() {
            if tiebreaks[..i].contains(tiebreak) {
                return Err(SettingsError::DuplicateTiebreak);
            }
        }
        Ok(TiebreakOrder(tiebreaks))
    }

    pub fn as_slice(&self) -> &[Tiebreak] {
        &self.0
    }
}

/// Unvalidated tournament settings, as entered in a form.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct SettingsInput {
    pub name: String,
    pub place: Option<String>,
    pub start_date: Date,
    pub end_date: Date,
    pub time_control: TimeControl,
    /// Free text for printouts, e.g. "90 min + 30 s/move".
    pub time_control_text: Option<String>,
    pub pairing_system: PairingSystem,
    /// Only used for double round-robin. Defaults to the FIDE recommendation.
    #[serde(default)]
    pub double_round_robin_order: DoubleRoundRobinOrder,
    pub bye_points: ByePoints,
    pub tiebreaks: Vec<Tiebreak>,
    /// Missing in older input: the defaults.
    #[serde(default)]
    pub swiss: SwissSettings,
    /// Counts for the club's local ratings once finished (spec §8a). Missing: yes.
    #[serde(default = "yes")]
    pub rated_locally: bool,
    /// Chess + checkers: each board plays chess (in `time_control`) or checkers.
    #[serde(default)]
    pub mixed_games: bool,
    /// Chess960 in the chess `time_control`; `None`: another game.
    #[serde(default)]
    pub chess960: Option<Chess960Settings>,
}

fn yes() -> bool {
    true
}

/// Validated tournament settings. Only constructed through [`TournamentSettings::new`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct TournamentSettings {
    name: String,
    place: Option<String>,
    start_date: Date,
    end_date: Date,
    time_control: TimeControl,
    time_control_text: Option<String>,
    pairing_system: PairingSystem,
    double_round_robin_order: DoubleRoundRobinOrder,
    bye_points: ByePoints,
    tiebreaks: TiebreakOrder,
    swiss: SwissSettings,
    rated_locally: bool,
    mixed_games: bool,
    chess960: Option<Chess960Settings>,
}

impl TournamentSettings {
    /// Longest accepted text field, in characters.
    pub const MAX_TEXT_LEN: usize = 200;

    pub fn new(input: SettingsInput) -> Result<Self, SettingsError> {
        let name = input.name.trim();
        if name.is_empty() {
            return Err(SettingsError::NameEmpty);
        }
        if input.end_date < input.start_date {
            return Err(SettingsError::EndBeforeStart);
        }
        if input.pairing_system.is_swiss()
            && !(1..=SwissSettings::MAX_ROUNDS).contains(&input.swiss.rounds)
        {
            return Err(SettingsError::InvalidRoundCount);
        }
        if !input.pairing_system.is_swiss() && input.tiebreaks.iter().any(|t| t.is_swiss_only()) {
            return Err(SettingsError::BuchholzOnlyInSwiss);
        }
        // The chess games of a chess + checkers tournament need a chess time control.
        if input.mixed_games && input.time_control == TimeControl::Checkers {
            return Err(SettingsError::MixedGamesNeedChessTimeControl);
        }
        // Chess960 is one game of its own: not checkers, nor mixed with it.
        if input.chess960.is_some()
            && (input.mixed_games || input.time_control == TimeControl::Checkers)
        {
            return Err(SettingsError::Chess960NotWithCheckers);
        }
        Ok(TournamentSettings {
            name: bounded(name)?,
            place: optional_text(input.place)?,
            start_date: input.start_date,
            end_date: input.end_date,
            time_control: input.time_control,
            time_control_text: optional_text(input.time_control_text)?,
            pairing_system: input.pairing_system,
            double_round_robin_order: input.double_round_robin_order,
            bye_points: input.bye_points,
            tiebreaks: TiebreakOrder::new(input.tiebreaks)?,
            swiss: input.swiss,
            rated_locally: input.rated_locally,
            mixed_games: input.mixed_games,
            chess960: input.chess960,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn place(&self) -> Option<&str> {
        self.place.as_deref()
    }
    pub fn start_date(&self) -> Date {
        self.start_date
    }
    pub fn end_date(&self) -> Date {
        self.end_date
    }
    pub fn time_control(&self) -> TimeControl {
        self.time_control
    }
    pub fn time_control_text(&self) -> Option<&str> {
        self.time_control_text.as_deref()
    }
    pub fn pairing_system(&self) -> PairingSystem {
        self.pairing_system
    }
    pub fn double_round_robin_order(&self) -> DoubleRoundRobinOrder {
        self.double_round_robin_order
    }
    pub fn bye_points(&self) -> ByePoints {
        self.bye_points
    }
    pub fn tiebreaks(&self) -> &TiebreakOrder {
        &self.tiebreaks
    }
    pub fn swiss(&self) -> SwissSettings {
        self.swiss
    }
    /// Whether it counts for the local ratings. Can change at any time: the local
    /// ratings are always recalculated.
    pub fn rated_locally(&self) -> bool {
        self.rated_locally
    }
    /// A chess + checkers tournament: each board plays chess or checkers.
    pub fn mixed_games(&self) -> bool {
        self.mixed_games
    }
    /// A Chess960 tournament's choice of starting positions; `None`: another game.
    pub fn chess960(&self) -> Option<Chess960Settings> {
        self.chess960
    }
    /// FIDE rates it (ordinary chess only): checkers, chess + checkers and Chess960
    /// aren't, so they have no FIDE rating changes or TRF export.
    pub fn fide_rated(&self) -> bool {
        self.time_control != TimeControl::Checkers && !self.mixed_games && self.chess960.is_none()
    }
    /// The same settings, counted for the local ratings or not.
    /// The same settings under another name (allowed in any status: the name
    /// isn't a fixed setting).
    pub fn with_name(mut self, name: &str) -> Result<Self, SettingsError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(SettingsError::NameEmpty);
        }
        self.name = bounded(name)?;
        Ok(self)
    }

    /// The input these settings came from (to change one setting and re-check).
    pub fn input(&self) -> SettingsInput {
        SettingsInput {
            name: self.name.clone(),
            place: self.place.clone(),
            start_date: self.start_date,
            end_date: self.end_date,
            time_control: self.time_control,
            time_control_text: self.time_control_text.clone(),
            pairing_system: self.pairing_system,
            double_round_robin_order: self.double_round_robin_order,
            bye_points: self.bye_points,
            tiebreaks: self.tiebreaks.as_slice().to_vec(),
            swiss: self.swiss,
            rated_locally: self.rated_locally,
            mixed_games: self.mixed_games,
            chess960: self.chess960,
        }
    }

    pub fn with_rated_locally(mut self, rated_locally: bool) -> Self {
        self.rated_locally = rated_locally;
        self
    }

    /// Total rounds: the Swiss setting, or the round-robin count for `players`.
    pub fn round_count(&self, players: usize) -> u16 {
        if self.pairing_system.is_swiss() {
            self.swiss.rounds
        } else {
            self.pairing_system.round_count(players)
        }
    }

    /// Whether `other` changes a setting that's fixed once the tournament starts:
    /// time control, Chess960 and its positions, pairing system (and double round-robin order), bye points,
    /// tiebreaks or the Swiss settings. (Tiebreaks must be
    /// announced before the start.) Name, place, dates and time-control text stay editable.
    pub fn changes_fixed_settings(&self, other: &TournamentSettings) -> bool {
        // Switching to or from checkers is allowed after the start: nothing stored
        // depends on it (ratings are computed from the results).
        let checkers = self.time_control == TimeControl::Checkers
            || other.time_control == TimeControl::Checkers;
        (self.time_control != other.time_control && !checkers)
            || self.chess960 != other.chess960
            || self.pairing_system != other.pairing_system
            || self.double_round_robin_order != other.double_round_robin_order
            || self.bye_points != other.bye_points
            || self.tiebreaks != other.tiebreaks
            || (self.pairing_system.is_swiss() && self.swiss != other.swiss)
    }
}

/// Why tournament settings were rejected. Sent to the frontend as a code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, thiserror::Error)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum SettingsError {
    #[error("tournament name is empty")]
    NameEmpty,
    #[error("text is longer than {} characters", TournamentSettings::MAX_TEXT_LEN)]
    TextTooLong,
    #[error("end date is before start date")]
    EndBeforeStart,
    #[error("a tiebreak is listed twice")]
    DuplicateTiebreak,
    #[error("a Swiss tournament has 1 to 99 rounds")]
    InvalidRoundCount,
    #[error("Buchholz tiebreaks are for Swiss tournaments only")]
    BuchholzOnlyInSwiss,
    #[error("a chess + checkers tournament needs a chess time control")]
    MixedGamesNeedChessTimeControl,
    #[error("Chess960 can't be combined with checkers")]
    Chess960NotWithCheckers,
}

fn bounded(text: &str) -> Result<String, SettingsError> {
    if text.chars().count() > TournamentSettings::MAX_TEXT_LEN {
        return Err(SettingsError::TextTooLong);
    }
    Ok(text.to_owned())
}

fn optional_text(text: Option<String>) -> Result<Option<String>, SettingsError> {
    match text.as_deref().map(str::trim) {
        None | Some("") => Ok(None),
        Some(text) => bounded(text).map(Some),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn input() -> SettingsInput {
        SettingsInput {
            name: "ChessForge klubo čempionatas".into(),
            place: Some("Vilnius".into()),
            start_date: "2026-12-05".parse().unwrap(),
            end_date: "2026-12-07".parse().unwrap(),
            time_control: TimeControl::Standard,
            time_control_text: Some("90 min + 30 s/ėjimui".into()),
            pairing_system: PairingSystem::SingleRoundRobin,
            double_round_robin_order: DoubleRoundRobinOrder::default(),
            bye_points: ByePoints::Zero,
            tiebreaks: TiebreakOrder::round_robin_default().as_slice().to_vec(),
            swiss: SwissSettings::default(),
            rated_locally: true,
            mixed_games: false,
            chess960: None,
        }
    }

    #[test]
    fn accepts_valid_settings() {
        let settings = TournamentSettings::new(input()).unwrap();
        assert_eq!(settings.name(), "ChessForge klubo čempionatas");
        assert_eq!(settings.tiebreaks(), &TiebreakOrder::round_robin_default());
    }

    #[test]
    fn one_day_tournament_is_fine() {
        let day: Date = "2026-12-05".parse().unwrap();
        let settings = TournamentSettings::new(SettingsInput {
            start_date: day,
            end_date: day,
            ..input()
        });
        assert!(settings.is_ok());
    }

    #[test]
    fn rejects_bad_settings() {
        let err = |i| TournamentSettings::new(i).unwrap_err();
        assert_eq!(
            err(SettingsInput {
                name: "  ".into(),
                ..input()
            }),
            SettingsError::NameEmpty
        );
        assert_eq!(
            err(SettingsInput {
                end_date: "2026-12-04".parse().unwrap(),
                ..input()
            }),
            SettingsError::EndBeforeStart
        );
        assert_eq!(
            err(SettingsInput {
                tiebreaks: vec![Tiebreak::Wins, Tiebreak::Koya, Tiebreak::Wins],
                ..input()
            }),
            SettingsError::DuplicateTiebreak
        );
        assert_eq!(
            err(SettingsInput {
                place: Some("x".repeat(201)),
                ..input()
            }),
            SettingsError::TextTooLong
        );
    }

    #[test]
    fn empty_optional_text_becomes_none() {
        let settings = TournamentSettings::new(SettingsInput {
            place: Some(" ".into()),
            time_control_text: Some(String::new()),
            ..input()
        })
        .unwrap();
        assert_eq!(settings.place(), None);
        assert_eq!(settings.time_control_text(), None);
    }

    #[test]
    fn no_tiebreaks_is_allowed() {
        let settings = TournamentSettings::new(SettingsInput {
            tiebreaks: vec![],
            ..input()
        })
        .unwrap();
        assert!(settings.tiebreaks().as_slice().is_empty());
    }

    #[test]
    fn detects_changes_to_fixed_settings() {
        let base = TournamentSettings::new(input()).unwrap();
        let renamed = TournamentSettings::new(SettingsInput {
            name: "Kitas pavadinimas".into(),
            end_date: "2026-12-08".parse().unwrap(),
            ..input()
        })
        .unwrap();
        assert!(!base.changes_fixed_settings(&renamed));

        let new_bye = TournamentSettings::new(SettingsInput {
            bye_points: ByePoints::One,
            ..input()
        })
        .unwrap();
        assert!(base.changes_fixed_settings(&new_bye));

        let plain_order = TournamentSettings::new(SettingsInput {
            double_round_robin_order: DoubleRoundRobinOrder::PlainBerger,
            ..input()
        })
        .unwrap();
        assert!(base.changes_fixed_settings(&plain_order));

        let reordered = TournamentSettings::new(SettingsInput {
            tiebreaks: vec![Tiebreak::SonnebornBerger, Tiebreak::DirectEncounter],
            ..input()
        })
        .unwrap();
        assert!(base.changes_fixed_settings(&reordered));
    }

    #[test]
    fn double_round_robin_order_defaults_to_fide_recommendation() {
        assert_eq!(
            DoubleRoundRobinOrder::default(),
            DoubleRoundRobinOrder::FideRecommended
        );
        // Older or minimal input without the field still works.
        let json = r#"{"name":"X","place":null,"startDate":"2026-12-05","endDate":"2026-12-05",
            "timeControl":"standard","timeControlText":null,"pairingSystem":"doubleRoundRobin",
            "byePoints":"zero","tiebreaks":[]}"#;
        let input: SettingsInput = serde_json::from_str(json).unwrap();
        assert_eq!(
            input.double_round_robin_order,
            DoubleRoundRobinOrder::FideRecommended
        );
    }

    #[test]
    fn warns_when_swiss_rounds_exceed_half_the_players() {
        let rounds = |rounds| SwissSettings {
            rounds,
            ..SwissSettings::default()
        };
        // Test3: 8 players, 7 rounds got stuck in round 7.
        assert!(rounds(7).too_many_rounds_for(8));
        assert!(rounds(5).too_many_rounds_for(8));
        assert!(!rounds(4).too_many_rounds_for(8));
        assert!(!rounds(7).too_many_rounds_for(14));
        assert!(rounds(7).too_many_rounds_for(13));
        assert!(!rounds(9).too_many_rounds_for(60));
        // No players yet, or one: nothing to judge.
        assert!(!rounds(7).too_many_rounds_for(0));
        assert!(!rounds(7).too_many_rounds_for(1));
        assert_eq!(SwissSettings::recommended_max_rounds(9), 4);
    }

    #[test]
    fn round_counts() {
        let single = PairingSystem::SingleRoundRobin;
        let double = PairingSystem::DoubleRoundRobin;
        assert_eq!(single.round_count(1), 0);
        assert_eq!(single.round_count(2), 1);
        assert_eq!(single.round_count(5), 5);
        assert_eq!(single.round_count(6), 5);
        assert_eq!(double.round_count(5), 10);
        assert_eq!(double.round_count(10), 18);
    }

    #[test]
    fn picks_rating_for_time_control() {
        let ratings = Ratings {
            standard: Some(Rating::new(2000).unwrap()),
            rapid: Some(Rating::new(1950).unwrap()),
            blitz: None,
        };
        assert_eq!(
            ratings
                .for_time_control(TimeControl::Rapid)
                .map(Rating::get),
            Some(1950)
        );
        assert_eq!(ratings.for_time_control(TimeControl::Blitz), None);
    }

    #[test]
    fn buchholz_only_in_swiss() {
        let with = |system, tiebreaks: Vec<Tiebreak>| {
            TournamentSettings::new(SettingsInput {
                pairing_system: system,
                tiebreaks,
                ..input()
            })
            .map(|_| ())
        };
        assert_eq!(
            with(
                PairingSystem::SingleRoundRobin,
                vec![Tiebreak::BuchholzCut1]
            ),
            Err(SettingsError::BuchholzOnlyInSwiss)
        );
        assert_eq!(
            with(PairingSystem::DoubleRoundRobin, vec![Tiebreak::Buchholz]),
            Err(SettingsError::BuchholzOnlyInSwiss)
        );
        assert_eq!(
            with(
                PairingSystem::SwissDutch,
                TiebreakOrder::swiss_default().as_slice().to_vec()
            ),
            Ok(())
        );
    }
}
