use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::pairing::{SeededPlayer, StartNumber, is_start_number_permutation};
use crate::player::{FideId, Player, PlayerId, Rating, Ratings, Sex, Title};
use crate::rating::KFactor;
use crate::round::{Game, GameKind, Round, Withdrawal};
use crate::seeding::{Seeding, SeedingRequest, order_by, order_randomly};
use crate::settings::{TimeControl, TournamentSettings};
use crate::{Color, Date, RatingPool};

/// ID of a tournament. Assigned by storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(transparent)]
pub struct TournamentId(
    // Exported to TypeScript as `number`: SQLite row IDs stay far below 2^53.
    #[cfg_attr(feature = "specta", specta(type = u32))] pub i64,
);

/// ID of a player's entry in one tournament. Assigned by storage.
///
/// Games and standings refer to this, not to [`PlayerId`]. That keeps tournament data
/// independent of later edits in the shared player database, and leaves room for
/// other kinds of participants (teams) later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(transparent)]
pub struct TournamentPlayerId(
    // Exported to TypeScript as `number`: SQLite row IDs stay far below 2^53.
    #[cfg_attr(feature = "specta", specta(type = u32))] pub i64,
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum TournamentStatus {
    /// Settings and players can be changed.
    #[default]
    Draft,
    /// Pairings exist; the player list is fixed.
    Started,
    /// All rounds closed.
    Finished,
}

/// A player as entered in one tournament: a snapshot of their details when added.
/// Later edits to the shared player don't change it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct TournamentPlayer {
    pub id: TournamentPlayerId,
    pub player_id: PlayerId,
    pub surname: String,
    pub first_name: String,
    pub fide_id: Option<FideId>,
    /// All three ratings, so changing the time control in Draft needs no new snapshot.
    pub ratings: Ratings,
    pub title: Option<Title>,
    pub city: Option<String>,
    pub club: Option<String>,
    pub birth_year: Option<u16>,
    pub sex: Option<Sex>,
    /// Set by [`Tournament::assign_start_numbers`]; cleared when the player list changes.
    pub start_number: Option<StartNumber>,
    /// K-factor confirmed by the arbiter; `None` uses the app's suggestion.
    pub k_factor: Option<KFactor>,
}

impl TournamentPlayer {
    /// Takes a snapshot of `player` for a tournament.
    pub fn snapshot(id: TournamentPlayerId, player: &Player) -> Self {
        let d = &player.details;
        TournamentPlayer {
            id,
            player_id: player.id,
            surname: d.surname().to_owned(),
            first_name: d.first_name().to_owned(),
            fide_id: d.fide_id(),
            ratings: d.ratings(),
            title: d.title(),
            city: d.city().map(str::to_owned),
            club: d.club().map(str::to_owned),
            birth_year: d.birth_year(),
            sex: d.sex(),
            start_number: None,
            k_factor: None,
        }
    }
}

/// A tournament: settings, status and the list of players.
/// Fields are private so the rules below can't be bypassed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Tournament {
    pub(crate) id: TournamentId,
    pub(crate) settings: TournamentSettings,
    pub(crate) status: TournamentStatus,
    pub(crate) players: Vec<TournamentPlayer>,
    /// How the current start numbers were assigned; `None` if they aren't assigned.
    pub(crate) seeding: Option<Seeding>,
    /// Rounds paired so far, in order (round 1 first).
    pub(crate) rounds: Vec<Round>,
    pub(crate) withdrawals: Vec<Withdrawal>,
    /// Swiss: the top seed's color in round 1, once decided (by lot or as set).
    pub(crate) first_color: Option<Color>,
    /// Checkers and chess + checkers: each player's local checkers rating before this tournament, given by
    /// the caller ([`Tournament::set_local_ratings`]); computed, never stored.
    #[serde(skip)]
    pub(crate) local_ratings: Option<HashMap<TournamentPlayerId, Rating>>,
}

/// A tournament as shown in the tournament list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct TournamentSummary {
    pub id: TournamentId,
    pub name: String,
    pub place: Option<String>,
    pub start_date: Date,
    pub end_date: Date,
    pub status: TournamentStatus,
    pub player_count: u16,
}

/// A player whose name, city, club, birth year or sex in a tournament differs from
/// the shared player list (e.g. the list was corrected after the tournament started), for "Sync".
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct EntryNameDifference {
    pub tournament: TournamentId,
    pub tournament_name: String,
    pub status: TournamentStatus,
    pub player: PlayerId,
    /// The name as entered in the tournament.
    pub entry_surname: String,
    pub entry_first_name: String,
    pub entry_city: Option<String>,
    pub entry_club: Option<String>,
    pub entry_birth_year: Option<u16>,
    pub entry_sex: Option<Sex>,
    /// The name in the player list now.
    pub surname: String,
    pub first_name: String,
    pub city: Option<String>,
    pub club: Option<String>,
    pub birth_year: Option<u16>,
    pub sex: Option<Sex>,
}

/// One player in one tournament, to take the player list's details into.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct EntryRef {
    pub tournament: TournamentId,
    pub player: PlayerId,
}

/// Everything storage keeps about a tournament, for [`Tournament::from_parts`].
#[derive(Debug, Clone)]
pub struct TournamentParts {
    pub id: TournamentId,
    pub settings: TournamentSettings,
    pub status: TournamentStatus,
    pub players: Vec<TournamentPlayer>,
    pub seeding: Option<Seeding>,
    pub rounds: Vec<Round>,
    pub withdrawals: Vec<Withdrawal>,
    pub first_color: Option<Color>,
}

impl Tournament {
    /// A new tournament in Draft with no players.
    pub fn new(id: TournamentId, settings: TournamentSettings) -> Self {
        Tournament {
            id,
            settings,
            status: TournamentStatus::Draft,
            players: Vec::new(),
            seeding: None,
            rounds: Vec::new(),
            withdrawals: Vec::new(),
            first_color: None,
            local_ratings: None,
        }
    }

    /// Rebuilds a tournament loaded from storage, checking the player list,
    /// start numbers and round numbering.
    pub fn from_parts(parts: TournamentParts) -> Result<Self, TournamentError> {
        let TournamentParts {
            id,
            settings,
            status,
            players,
            seeding,
            rounds,
            withdrawals,
            first_color,
        } = parts;
        let rounds_in_order = rounds.iter().zip(1u16..).all(|(r, n)| r.number == n);
        if !rounds_in_order || (status == TournamentStatus::Draft && !rounds.is_empty()) {
            return Err(TournamentError::InconsistentRounds);
        }
        let mut tournament = Tournament {
            id,
            settings,
            status,
            players: Vec::with_capacity(players.len()),
            seeding,
            rounds,
            withdrawals,
            first_color,
            local_ratings: None,
        };
        for player in players {
            tournament.check_not_entered(&player)?;
            tournament.players.push(player);
        }

        let assigned = tournament
            .players
            .iter()
            .filter(|p| p.start_number.is_some())
            .count();
        let consistent = match tournament.seeding {
            None => assigned == 0 && status == TournamentStatus::Draft,
            Some(_) => {
                assigned == tournament.players.len()
                    && is_start_number_permutation(
                        tournament.players.iter().filter_map(|p| p.start_number),
                    )
            }
        };
        if !consistent {
            return Err(TournamentError::InconsistentStartNumbers);
        }
        Ok(tournament)
    }

    pub fn id(&self) -> TournamentId {
        self.id
    }
    pub fn settings(&self) -> &TournamentSettings {
        &self.settings
    }
    pub fn status(&self) -> TournamentStatus {
        self.status
    }
    pub fn players(&self) -> &[TournamentPlayer] {
        &self.players
    }
    pub fn seeding(&self) -> Option<Seeding> {
        self.seeding
    }
    pub fn rounds(&self) -> &[Round] {
        &self.rounds
    }
    pub fn round(&self, number: u16) -> Option<&Round> {
        number
            .checked_sub(1)
            .and_then(|i| self.rounds.get(usize::from(i)))
    }
    pub fn withdrawals(&self) -> &[Withdrawal] {
        &self.withdrawals
    }
    pub fn withdrawal_of(&self, player: TournamentPlayerId) -> Option<&Withdrawal> {
        self.withdrawals.iter().find(|w| w.player == player)
    }
    /// Total rounds: the Swiss setting, or the round-robin count for the players.
    pub fn round_count(&self) -> u16 {
        self.settings.round_count(self.players.len())
    }
    /// Swiss: the top seed's color in round 1, once decided.
    pub fn first_color(&self) -> Option<Color> {
        self.first_color
    }

    /// Players with their start numbers, ordered by start number.
    /// `None` until start numbers are assigned.
    pub fn seeded_players(&self) -> Option<Vec<SeededPlayer>> {
        self.seeding?;
        let mut seeded: Vec<SeededPlayer> = self
            .players
            .iter()
            .map(|p| {
                p.start_number.map(|start_number| SeededPlayer {
                    id: p.id,
                    start_number,
                })
            })
            .collect::<Option<_>>()?;
        seeded.sort_by_key(|p| p.start_number);
        Some(seeded)
    }

    /// Assigns start numbers to all players (Draft only).
    pub fn assign_start_numbers(&mut self, request: SeedingRequest) -> Result<(), TournamentError> {
        self.check_draft()?;
        if self.players.is_empty() {
            return Err(TournamentError::NoPlayers);
        }
        let (numbers, seeding) = match request {
            SeedingRequest::ByRating => (
                numbered(order_by(&self.players, |p| self.rating_of(p))),
                Seeding::ByRating,
            ),
            SeedingRequest::Random { seed } => (
                numbered(order_randomly(&self.players, seed)),
                Seeding::Random { seed },
            ),
            SeedingRequest::Manual { numbers } => {
                let covers_everyone = numbers.len() == self.players.len()
                    && self
                        .players
                        .iter()
                        .all(|p| numbers.iter().filter(|n| n.id == p.id).count() == 1);
                if !covers_everyone
                    || !is_start_number_permutation(numbers.iter().map(|n| n.start_number))
                {
                    return Err(TournamentError::InvalidStartNumbers);
                }
                (numbers, Seeding::Manual)
            }
        };
        for player in &mut self.players {
            player.start_number = numbers
                .iter()
                .find(|n| n.id == player.id)
                .map(|n| n.start_number);
        }
        self.seeding = Some(seeding);
        Ok(())
    }

    fn clear_start_numbers(&mut self) {
        for player in &mut self.players {
            player.start_number = None;
        }
        self.seeding = None;
    }

    pub fn player(&self, id: TournamentPlayerId) -> Option<&TournamentPlayer> {
        self.players.iter().find(|p| p.id == id)
    }

    /// A player's rating for this tournament's time control (`None` = unrated).
    /// In a checkers tournament: the player's local checkers rating before it (see
    /// [`Tournament::set_local_ratings`]), never a chess rating.
    ///
    /// In a chess + checkers tournament: the average of the chess rating and the
    /// local checkers rating (the one a player has, if only one).
    pub fn rating_of(&self, player: &TournamentPlayer) -> Option<Rating> {
        if self.settings.time_control() == TimeControl::Checkers {
            return self.checkers_rating_of(player);
        }
        let chess = self.chess_rating_of(player);
        if !self.settings.mixed_games() {
            return chess;
        }
        match (chess, self.checkers_rating_of(player)) {
            (Some(a), Some(b)) => Some(Rating::clamped(
                (i32::from(a.get()) + i32::from(b.get()) + 1) / 2,
            )),
            (one, other) => one.or(other),
        }
    }

    /// The player's chess rating for the tournament's time control (none in checkers).
    pub fn chess_rating_of(&self, player: &TournamentPlayer) -> Option<Rating> {
        if self.settings.time_control() == TimeControl::Checkers {
            return None;
        }
        player
            .ratings
            .for_time_control(self.settings.time_control())
    }

    /// Checkers and chess + checkers: the player's local checkers rating before the
    /// tournament (see [`Tournament::set_local_ratings`]).
    pub fn checkers_rating_of(&self, player: &TournamentPlayer) -> Option<Rating> {
        self.local_ratings.as_ref()?.get(&player.id).copied()
    }

    /// Whether its players have a local checkers rating (checkers, chess + checkers).
    pub fn plays_checkers(&self) -> bool {
        self.settings.time_control() == TimeControl::Checkers || self.settings.mixed_games()
    }

    /// Gives a checkers tournament its players' local ratings before it (from
    /// [`crate::local_ratings_before`]), used for seeding, pairing and display.
    pub fn set_local_ratings(&mut self, ratings: HashMap<TournamentPlayerId, Rating>) {
        self.local_ratings = Some(ratings);
    }

    /// Whether the tournament may be deleted. A draft always; a started or finished
    /// one only when the arbiter confirmed it a second time (`confirmed_started`),
    /// since its official record (pairings, results, corrections) goes with it.
    pub fn check_deletable(&self, confirmed_started: bool) -> Result<(), TournamentError> {
        match self.status {
            TournamentStatus::Draft => Ok(()),
            TournamentStatus::Started | TournamentStatus::Finished if confirmed_started => Ok(()),
            TournamentStatus::Started | TournamentStatus::Finished => {
                Err(TournamentError::DeleteNotConfirmed)
            }
        }
    }

    /// Replaces the settings. After the start, only name, place, dates and
    /// time-control text may change.
    pub fn update_settings(&mut self, settings: TournamentSettings) -> Result<(), TournamentError> {
        if self.status != TournamentStatus::Draft && self.settings.changes_fixed_settings(&settings)
        {
            return Err(TournamentError::SettingsFixedAfterStart);
        }
        let was_mixed = self.settings.mixed_games();
        if was_mixed && !settings.mixed_games() {
            // Leaving chess + checkers: every game must already be the new single game.
            let only = if settings.time_control() == TimeControl::Checkers {
                GameKind::Checkers
            } else {
                GameKind::Chess
            };
            let all_games = self.rounds.iter().flat_map(|r| r.games.iter());
            if all_games.clone().any(|g| g.kind != only) {
                return Err(TournamentError::MixedGamesInUse);
            }
        }
        if !was_mixed && settings.mixed_games() {
            // Becoming chess + checkers: the games keep the game they were.
            let kind = self.tournament_game();
            for game in self.rounds.iter_mut().flat_map(|r| r.games.iter_mut()) {
                game.kind = kind;
            }
        }
        self.settings = settings;
        Ok(())
    }

    /// The single game of a chess, checkers or Chess960 tournament (chess for chess + checkers).
    pub fn tournament_game(&self) -> GameKind {
        if self.settings.time_control() == TimeControl::Checkers {
            GameKind::Checkers
        } else if self.settings.chess960().is_some() {
            GameKind::Chess960
        } else {
            GameKind::Chess
        }
    }

    /// The game a board plays: its own in a chess + checkers tournament, else the
    /// tournament's game.
    pub fn game_kind(&self, game: &Game) -> GameKind {
        if self.settings.mixed_games() {
            game.kind
        } else {
            self.tournament_game()
        }
    }

    /// A checkers game in a chess + checkers tournament: marked "š" in tables.
    pub fn is_marked_checkers(&self, game: &Game) -> bool {
        self.settings.mixed_games() && game.kind == GameKind::Checkers
    }

    /// The local rating a game counts for: checkers and Chess960 games their own,
    /// chess games the tournament's chess time control.
    pub fn rating_pool(&self, game: &Game) -> RatingPool {
        match self.game_kind(game) {
            GameKind::Checkers => RatingPool::Checkers,
            GameKind::Chess960 => RatingPool::Chess960,
            GameKind::Chess => self.settings.time_control().into(),
        }
    }

    /// Adds a player from the shared database (Draft only, each player once).
    pub fn add_player(
        &mut self,
        id: TournamentPlayerId,
        player: &Player,
    ) -> Result<&TournamentPlayer, TournamentError> {
        self.check_draft()?;
        let entry = TournamentPlayer::snapshot(id, player);
        self.check_not_entered(&entry)?;
        self.clear_start_numbers();
        self.players.push(entry);
        Ok(&self.players[self.players.len() - 1])
    }

    /// Copies `player`'s current details (name, ratings, title, city, club, birth year,
    /// sex, FIDE ID) into their entry: before the start, a tournament follows the
    /// player list. Start number and K-factor stay. Draft only; returns whether the
    /// player is in this tournament.
    pub fn refresh_entry(&mut self, player: &Player) -> Result<bool, TournamentError> {
        self.check_draft()?;
        let Some(entry) = self.players.iter_mut().find(|e| e.player_id == player.id) else {
            return Ok(false);
        };
        let fresh = TournamentPlayer::snapshot(entry.id, player);
        *entry = TournamentPlayer {
            start_number: entry.start_number,
            k_factor: entry.k_factor,
            ..fresh
        };
        Ok(true)
    }

    /// Takes a player's corrected name, city, club, birth year and sex into their
    /// entry, in any status: nothing else changes (ratings, title, start number,
    /// a confirmed K and results stay as they were). The birth year can change the
    /// K suggested where none is confirmed.
    pub fn correct_entry(&mut self, player: &Player) -> Result<(), TournamentError> {
        let entry = self
            .players
            .iter_mut()
            .find(|e| e.player_id == player.id)
            .ok_or(TournamentError::PlayerNotInTournament)?;
        let d = &player.details;
        d.surname().clone_into(&mut entry.surname);
        d.first_name().clone_into(&mut entry.first_name);
        entry.city = d.city().map(str::to_owned);
        entry.club = d.club().map(str::to_owned);
        entry.birth_year = d.birth_year();
        entry.sex = d.sex();
        Ok(())
    }

    /// Removes a player (Draft only).
    pub fn remove_player(&mut self, id: TournamentPlayerId) -> Result<(), TournamentError> {
        self.check_draft()?;
        let index = self
            .players
            .iter()
            .position(|p| p.id == id)
            .ok_or(TournamentError::PlayerNotInTournament)?;
        self.players.remove(index);
        self.clear_start_numbers();
        Ok(())
    }

    pub(crate) fn check_draft(&self) -> Result<(), TournamentError> {
        match self.status {
            TournamentStatus::Draft => Ok(()),
            TournamentStatus::Started | TournamentStatus::Finished => {
                Err(TournamentError::NotDraft)
            }
        }
    }

    fn check_not_entered(&self, entry: &TournamentPlayer) -> Result<(), TournamentError> {
        if self.players.iter().any(|p| p.player_id == entry.player_id) {
            return Err(TournamentError::PlayerAlreadyEntered);
        }
        if self.players.iter().any(|p| p.id == entry.id) {
            return Err(TournamentError::DuplicateTournamentPlayerId);
        }
        Ok(())
    }
}

/// Gives start numbers 1, 2, 3… in the given order.
fn numbered(order: Vec<TournamentPlayerId>) -> Vec<SeededPlayer> {
    order
        .into_iter()
        .zip(1u16..)
        .filter_map(|(id, n)| {
            StartNumber::new(n).map(|start_number| SeededPlayer { id, start_number })
        })
        .collect()
}

/// Why a tournament change was rejected. Sent to the frontend as a code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, thiserror::Error)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum TournamentError {
    #[error("only possible while the tournament is a draft")]
    NotDraft,
    #[error("only a chess + checkers tournament chooses the game per board")]
    NotMixedGames,
    #[error("only a Chess960 tournament has starting positions")]
    NotChess960,
    #[error("the round's starting position can no longer change")]
    StartPositionFixed,
    #[error("some boards already play the other game")]
    MixedGamesInUse,
    #[error("deleting a started or finished tournament needs a second confirmation")]
    DeleteNotConfirmed,
    #[error("a round is closed, so the start can no longer be undone")]
    StartCannotBeUndone,
    #[error(
        "time control, pairing system, round order, bye points and tiebreaks are fixed after the start"
    )]
    SettingsFixedAfterStart,
    #[error("player is already in this tournament")]
    PlayerAlreadyEntered,
    #[error("player is not in this tournament")]
    PlayerNotInTournament,
    #[error("the tournament has no players")]
    NoPlayers,
    #[error("start numbers must be 1 to n, one per player")]
    InvalidStartNumbers,
    /// An internal error (storage gave two entries the same ID), not a user mistake.
    #[error("two tournament players have the same ID")]
    DuplicateTournamentPlayerId,
    /// An internal error (stored start numbers don't add up), not a user mistake.
    #[error("stored start numbers are inconsistent")]
    InconsistentStartNumbers,
    /// An internal error (stored rounds aren't numbered 1, 2, 3…), not a user mistake.
    #[error("stored rounds are inconsistent")]
    InconsistentRounds,

    // Starting and pairing
    #[error("start numbers haven't been assigned")]
    NotSeeded,
    #[error("at least 2 players are needed")]
    TooFewPlayers,
    #[error("only possible while the tournament is running")]
    NotStarted,
    #[error("the previous round isn't closed yet")]
    PreviousRoundNotClosed,
    #[error("all rounds have already been paired")]
    AllRoundsPaired,
    #[error("the pairings break a tournament rule")]
    InvalidPairings,
    #[error("a Swiss tournament can't have more rounds than a round-robin of its players")]
    TooManyRounds,
    #[error("players can only be left out of the pairing in a Swiss tournament")]
    AbsencesOnlyInSwiss,
    #[error("the player has already had the most ½-point byes allowed")]
    TooManyHalfByes,
    #[error("½-point byes aren't allowed in this round")]
    HalfByeNotAllowed,
    #[error("a withdrawn player can't be paired or given a bye")]
    PlayerWithdrawn,

    // Rounds and results
    #[error("round not found")]
    RoundNotFound,
    #[error("board not found")]
    BoardNotFound,
    #[error("the round has already been published")]
    RoundAlreadyPublished,
    #[error("the round isn't open for results")]
    RoundNotOpenForResults,
    #[error("the round is closed; use a correction")]
    RoundClosed,
    #[error("the round isn't closed")]
    RoundNotClosed,
    #[error("some games have no result")]
    MissingResults,
    #[error("this game's result is set by a withdrawal")]
    ResultSetByWithdrawal,

    // Corrections
    #[error("a correction needs a reason")]
    CorrectionReasonEmpty,
    #[error("the reason is too long")]
    CorrectionReasonTooLong,
    #[error("the corrected result is the same as the current one")]
    CorrectionUnchanged,
    #[error("this game has no result to correct")]
    NoResultToCorrect,

    // Withdrawals
    #[error("the player has already withdrawn")]
    AlreadyWithdrawn,
    #[error("a withdrawn player's games can only be annulled in a round-robin")]
    AnnulOnlyInRoundRobin,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ByePoints;
    use crate::player::{PlayerDetails, PlayerInput};
    use crate::settings::tests::input as settings_input;
    use crate::settings::{SettingsInput, TimeControl};

    fn player(id: i64, surname: &str) -> Player {
        Player {
            id: PlayerId(id),
            details: PlayerDetails::new(PlayerInput {
                surname: surname.into(),
                first_name: "Jonas".into(),
                standard_rating: Some(1800),
                rapid_rating: Some(1750),
                city: Some("Vilnius".into()),
                club: Some("ChessForge".into()),
                ..Default::default()
            })
            .unwrap(),
        }
    }

    fn settings(input: SettingsInput) -> TournamentSettings {
        TournamentSettings::new(input).unwrap()
    }

    fn draft() -> Tournament {
        Tournament::new(TournamentId(1), settings(settings_input()))
    }

    fn parts(
        status: TournamentStatus,
        players: Vec<TournamentPlayer>,
        seeding: Option<Seeding>,
    ) -> TournamentParts {
        TournamentParts {
            id: TournamentId(1),
            settings: settings(settings_input()),
            status,
            players,
            seeding,
            rounds: vec![],
            withdrawals: vec![],
            first_color: None,
        }
    }

    fn started() -> Tournament {
        Tournament::from_parts(parts(
            TournamentStatus::Started,
            vec![],
            Some(Seeding::Manual),
        ))
        .unwrap()
    }

    fn renamed(id: i64, surname: &str, rating: u16) -> Player {
        Player {
            id: PlayerId(id),
            details: PlayerDetails::new(PlayerInput {
                surname: surname.into(),
                first_name: "Klauda".into(),
                standard_rating: Some(rating),
                title: Some(crate::Title::CM),
                ..Default::default()
            })
            .unwrap(),
        }
    }

    #[test]
    fn a_draft_follows_the_player_list() {
        let mut t = draft_with(&[(1, "Onaa", 1500), (2, "Petraitis", 1600)]);
        t.assign_start_numbers(SeedingRequest::ByRating).unwrap();
        let before = t.players()[0].clone();

        assert_eq!(t.refresh_entry(&renamed(1, "Ona", 1520)), Ok(true));
        let after = t
            .players()
            .iter()
            .find(|e| e.player_id == PlayerId(1))
            .unwrap();
        assert_eq!(after.surname, "Ona");
        assert_eq!(after.first_name, "Klauda");
        assert_eq!(after.ratings.standard.map(Rating::get), Some(1520));
        assert_eq!(after.title, Some(crate::Title::CM));
        // The entry itself and its start number stay.
        assert_eq!(after.id, TournamentPlayerId(10));
        assert_eq!(
            after.start_number,
            t.players()
                .iter()
                .find(|e| e.id == before.id)
                .unwrap()
                .start_number
        );
        assert!(after.start_number.is_some());
        // Someone not in the tournament: nothing to do.
        assert_eq!(t.refresh_entry(&renamed(9, "Kitas", 1500)), Ok(false));
    }

    #[test]
    fn a_started_tournament_only_takes_corrections_of_who_a_player_is() {
        let mut t = started();
        assert_eq!(
            t.refresh_entry(&renamed(1, "Ona", 1520)),
            Err(TournamentError::NotDraft)
        );
        assert_eq!(
            t.correct_entry(&renamed(99, "Ona", 1520)),
            Err(TournamentError::PlayerNotInTournament)
        );

        let mut t = draft_with(&[(1, "Onaa", 1500), (2, "Petraitis", 1600)]);
        let corrected = Player {
            id: PlayerId(1),
            details: PlayerDetails::new(PlayerInput {
                surname: "Ona".into(),
                first_name: "Klauda".into(),
                standard_rating: Some(1520),
                title: Some(crate::Title::CM),
                city: Some("Skuodas".into()),
                club: Some("ŠK Bokštas".into()),
                birth_year: Some(2012),
                sex: Some(Sex::Female),
                ..Default::default()
            })
            .unwrap(),
        };
        t.correct_entry(&corrected).unwrap();
        let e = t
            .players()
            .iter()
            .find(|e| e.player_id == PlayerId(1))
            .unwrap();
        assert_eq!(
            (e.surname.as_str(), e.first_name.as_str()),
            ("Ona", "Klauda")
        );
        assert_eq!(
            (e.city.as_deref(), e.club.as_deref()),
            (Some("Skuodas"), Some("ŠK Bokštas"))
        );
        assert_eq!((e.birth_year, e.sex), (Some(2012), Some(Sex::Female)));
        assert_eq!(e.title, None);
        // The rating is the one entered.
        assert_eq!(e.ratings.standard.map(Rating::get), Some(1500));
    }

    #[test]
    fn started_tournaments_need_a_second_confirmation_to_delete() {
        assert_eq!(draft().check_deletable(false), Ok(()));
        assert_eq!(draft().check_deletable(true), Ok(()));
        assert_eq!(
            started().check_deletable(false),
            Err(TournamentError::DeleteNotConfirmed)
        );
        assert_eq!(started().check_deletable(true), Ok(()));
        let finished = Tournament::from_parts(parts(
            TournamentStatus::Finished,
            vec![],
            Some(Seeding::Manual),
        ))
        .unwrap();
        assert_eq!(
            finished.check_deletable(false),
            Err(TournamentError::DeleteNotConfirmed)
        );
        assert_eq!(finished.check_deletable(true), Ok(()));
    }

    #[test]
    fn new_tournament_is_an_empty_draft() {
        let t = draft();
        assert_eq!(t.status(), TournamentStatus::Draft);
        assert!(t.players().is_empty());
    }

    #[test]
    fn adds_players_as_snapshots() {
        let mut t = draft();
        let mut p = player(10, "Kazlauskas");
        t.add_player(TournamentPlayerId(100), &p).unwrap();

        // Editing the shared player afterwards doesn't change the tournament entry.
        p.details = PlayerDetails::new(PlayerInput {
            surname: "Pakeistas".into(),
            first_name: "Jonas".into(),
            ..Default::default()
        })
        .unwrap();

        let entry = t.player(TournamentPlayerId(100)).unwrap();
        assert_eq!(entry.player_id, PlayerId(10));
        assert_eq!(entry.surname, "Kazlauskas");
        assert_eq!(entry.city.as_deref(), Some("Vilnius"));
        assert_eq!(entry.club.as_deref(), Some("ChessForge"));
    }

    #[test]
    fn a_player_can_be_entered_only_once() {
        let mut t = draft();
        let p = player(10, "Kazlauskas");
        t.add_player(TournamentPlayerId(100), &p).unwrap();
        assert_eq!(
            t.add_player(TournamentPlayerId(101), &p).unwrap_err(),
            TournamentError::PlayerAlreadyEntered
        );
        assert_eq!(t.players().len(), 1);
    }

    #[test]
    fn removes_players_in_draft() {
        let mut t = draft();
        t.add_player(TournamentPlayerId(100), &player(10, "A"))
            .unwrap();
        t.add_player(TournamentPlayerId(101), &player(11, "B"))
            .unwrap();
        t.remove_player(TournamentPlayerId(100)).unwrap();
        assert_eq!(t.players().len(), 1);
        assert_eq!(
            t.remove_player(TournamentPlayerId(100)).unwrap_err(),
            TournamentError::PlayerNotInTournament
        );
    }

    #[test]
    fn player_list_is_fixed_after_start() {
        let mut t = started();
        assert_eq!(
            t.add_player(TournamentPlayerId(100), &player(10, "A"))
                .unwrap_err(),
            TournamentError::NotDraft
        );
        assert_eq!(
            t.remove_player(TournamentPlayerId(100)).unwrap_err(),
            TournamentError::NotDraft
        );
    }

    #[test]
    fn rating_follows_time_control() {
        let mut t = draft();
        t.add_player(TournamentPlayerId(100), &player(10, "A"))
            .unwrap();
        let entry = t.players()[0].clone();
        assert_eq!(t.rating_of(&entry).map(Rating::get), Some(1800));

        t.update_settings(settings(SettingsInput {
            time_control: TimeControl::Rapid,
            ..settings_input()
        }))
        .unwrap();
        assert_eq!(t.rating_of(&entry).map(Rating::get), Some(1750));

        t.update_settings(settings(SettingsInput {
            time_control: TimeControl::Blitz,
            ..settings_input()
        }))
        .unwrap();
        assert_eq!(t.rating_of(&entry), None);
    }

    #[test]
    fn after_start_only_descriptive_settings_change() {
        let mut t = started();
        t.update_settings(settings(SettingsInput {
            name: "Naujas pavadinimas".into(),
            place: Some("Kaunas".into()),
            ..settings_input()
        }))
        .unwrap();
        assert_eq!(t.settings().name(), "Naujas pavadinimas");

        assert_eq!(
            t.update_settings(settings(SettingsInput {
                bye_points: ByePoints::Half,
                ..settings_input()
            }))
            .unwrap_err(),
            TournamentError::SettingsFixedAfterStart
        );
        assert_eq!(t.settings().bye_points(), ByePoints::Zero);
    }

    #[test]
    fn a_started_tournament_can_switch_to_and_from_checkers_only() {
        let mut t = started();
        let base = settings_input();
        let with = |time_control| {
            settings(SettingsInput {
                time_control,
                ..settings_input()
            })
        };
        let other = if base.time_control == TimeControl::Rapid {
            TimeControl::Blitz
        } else {
            TimeControl::Rapid
        };
        assert_eq!(
            t.update_settings(with(other)).unwrap_err(),
            TournamentError::SettingsFixedAfterStart
        );
        t.update_settings(with(TimeControl::Checkers)).unwrap();
        assert_eq!(t.settings().time_control(), TimeControl::Checkers);
        t.update_settings(with(base.time_control)).unwrap();
        assert_eq!(t.settings().time_control(), base.time_control);
    }

    #[test]
    fn from_parts_rejects_duplicate_entries() {
        let a = TournamentPlayer::snapshot(TournamentPlayerId(1), &player(10, "A"));
        let same_player = TournamentPlayer::snapshot(TournamentPlayerId(2), &player(10, "A"));
        let same_id = TournamentPlayer::snapshot(TournamentPlayerId(1), &player(11, "B"));
        let build = |players| Tournament::from_parts(parts(TournamentStatus::Draft, players, None));
        assert_eq!(
            build(vec![a.clone(), same_player]).unwrap_err(),
            TournamentError::PlayerAlreadyEntered
        );
        assert_eq!(
            build(vec![a, same_id]).unwrap_err(),
            TournamentError::DuplicateTournamentPlayerId
        );
    }

    fn seeded(t: &Tournament) -> Vec<(i64, u16)> {
        t.seeded_players()
            .unwrap()
            .iter()
            .map(|p| (p.id.0, p.start_number.get()))
            .collect()
    }

    fn sp(id: i64, n: u16) -> SeededPlayer {
        SeededPlayer {
            id: TournamentPlayerId(id),
            start_number: StartNumber::new(n).unwrap(),
        }
    }

    fn draft_with(players: &[(i64, &str, u16)]) -> Tournament {
        let mut t = draft();
        for &(id, surname, rating) in players {
            let p = Player {
                id: PlayerId(id),
                details: PlayerDetails::new(PlayerInput {
                    surname: surname.into(),
                    first_name: "Jonas".into(),
                    standard_rating: Some(rating),
                    ..Default::default()
                })
                .unwrap(),
            };
            t.add_player(TournamentPlayerId(id * 10), &p).unwrap();
        }
        t
    }

    #[test]
    fn start_numbers_by_rating() {
        let mut t = draft_with(&[(1, "A", 1700), (2, "B", 2100), (3, "C", 1900)]);
        assert_eq!(t.seeded_players(), None);
        t.assign_start_numbers(SeedingRequest::ByRating).unwrap();
        assert_eq!(seeded(&t), [(20, 1), (30, 2), (10, 3)]);
        assert_eq!(t.seeding(), Some(Seeding::ByRating));
    }

    #[test]
    fn start_numbers_by_random_draw_record_the_seed() {
        let mut t = draft_with(&[(1, "A", 1700), (2, "B", 2100), (3, "C", 1900)]);
        t.assign_start_numbers(SeedingRequest::Random { seed: 42 })
            .unwrap();
        assert_eq!(t.seeding(), Some(Seeding::Random { seed: 42 }));
        let first = seeded(&t);

        // Redoing the draw with the recorded seed gives the same numbers.
        t.assign_start_numbers(SeedingRequest::ByRating).unwrap();
        t.assign_start_numbers(SeedingRequest::Random { seed: 42 })
            .unwrap();
        assert_eq!(seeded(&t), first);
    }

    #[test]
    fn manual_start_numbers() {
        let mut t = draft_with(&[(1, "A", 1700), (2, "B", 2100), (3, "C", 1900)]);
        t.assign_start_numbers(SeedingRequest::Manual {
            numbers: vec![sp(10, 2), sp(20, 3), sp(30, 1)],
        })
        .unwrap();
        assert_eq!(seeded(&t), [(30, 1), (10, 2), (20, 3)]);
        assert_eq!(t.seeding(), Some(Seeding::Manual));
    }

    #[test]
    fn manual_start_numbers_must_be_complete_and_unique() {
        let mut t = draft_with(&[(1, "A", 1700), (2, "B", 2100), (3, "C", 1900)]);
        let bad = [
            vec![sp(10, 1), sp(20, 2)],                       // someone missing
            vec![sp(10, 1), sp(20, 2), sp(30, 2)],            // number used twice
            vec![sp(10, 1), sp(20, 2), sp(30, 4)],            // gap
            vec![sp(10, 1), sp(10, 2), sp(30, 3)],            // player listed twice
            vec![sp(10, 1), sp(20, 2), sp(30, 3), sp(99, 4)], // stranger
        ];
        for numbers in bad {
            assert_eq!(
                t.assign_start_numbers(SeedingRequest::Manual { numbers })
                    .unwrap_err(),
                TournamentError::InvalidStartNumbers
            );
        }
        assert_eq!(t.seeded_players(), None);
    }

    #[test]
    fn changing_the_player_list_clears_start_numbers() {
        let mut t = draft_with(&[(1, "A", 1700), (2, "B", 2100)]);
        t.assign_start_numbers(SeedingRequest::ByRating).unwrap();
        t.add_player(TournamentPlayerId(30), &player(3, "C"))
            .unwrap();
        assert_eq!(t.seeded_players(), None);
        assert!(t.players().iter().all(|p| p.start_number.is_none()));

        t.assign_start_numbers(SeedingRequest::ByRating).unwrap();
        t.remove_player(TournamentPlayerId(30)).unwrap();
        assert_eq!(t.seeded_players(), None);
    }

    #[test]
    fn start_numbers_need_players_and_a_draft() {
        assert_eq!(
            draft()
                .assign_start_numbers(SeedingRequest::ByRating)
                .unwrap_err(),
            TournamentError::NoPlayers
        );
        assert_eq!(
            started()
                .assign_start_numbers(SeedingRequest::ByRating)
                .unwrap_err(),
            TournamentError::NotDraft
        );
    }

    #[test]
    fn from_parts_checks_start_numbers() {
        let mut a = TournamentPlayer::snapshot(TournamentPlayerId(1), &player(10, "A"));
        let mut b = TournamentPlayer::snapshot(TournamentPlayerId(2), &player(11, "B"));
        let build =
            |status, players, seeding| Tournament::from_parts(parts(status, players, seeding));

        // Draft without numbers: fine.
        assert!(build(TournamentStatus::Draft, vec![a.clone(), b.clone()], None).is_ok());
        // Started without numbers: inconsistent.
        assert_eq!(
            build(TournamentStatus::Started, vec![a.clone(), b.clone()], None).unwrap_err(),
            TournamentError::InconsistentStartNumbers
        );

        a.start_number = StartNumber::new(1);
        b.start_number = StartNumber::new(1);
        assert_eq!(
            build(
                TournamentStatus::Started,
                vec![a.clone(), b.clone()],
                Some(Seeding::ByRating)
            )
            .unwrap_err(),
            TournamentError::InconsistentStartNumbers
        );

        b.start_number = StartNumber::new(2);
        let t = build(
            TournamentStatus::Started,
            vec![b, a],
            Some(Seeding::ByRating),
        )
        .unwrap();
        assert_eq!(seeded(&t), [(1, 1), (2, 2)]);
    }
}
