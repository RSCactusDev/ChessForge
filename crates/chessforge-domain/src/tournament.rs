use serde::{Deserialize, Serialize};

use crate::player::{FideId, Player, PlayerId, Rating, Ratings, Sex, Title};
use crate::settings::TournamentSettings;

/// ID of a tournament. Assigned by storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(transparent)]
pub struct TournamentId(pub i64);

/// ID of a player's entry in one tournament. Assigned by storage.
///
/// Games and standings refer to this, not to [`PlayerId`]. That keeps tournament data
/// independent of later edits in the shared player database, and leaves room for
/// other kinds of participants (teams) later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(transparent)]
pub struct TournamentPlayerId(pub i64);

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
    pub club: Option<String>,
    pub birth_year: Option<u16>,
    pub sex: Option<Sex>,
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
            club: d.club().map(str::to_owned),
            birth_year: d.birth_year(),
            sex: d.sex(),
        }
    }
}

/// A tournament: settings, status and the list of players.
/// Fields are private so the rules below can't be bypassed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Tournament {
    id: TournamentId,
    settings: TournamentSettings,
    status: TournamentStatus,
    players: Vec<TournamentPlayer>,
}

impl Tournament {
    /// A new tournament in Draft with no players.
    pub fn new(id: TournamentId, settings: TournamentSettings) -> Self {
        Tournament {
            id,
            settings,
            status: TournamentStatus::Draft,
            players: Vec::new(),
        }
    }

    /// Rebuilds a tournament loaded from storage, checking the player list.
    pub fn from_parts(
        id: TournamentId,
        settings: TournamentSettings,
        status: TournamentStatus,
        players: Vec<TournamentPlayer>,
    ) -> Result<Self, TournamentError> {
        let mut tournament = Tournament {
            id,
            settings,
            status,
            players: Vec::with_capacity(players.len()),
        };
        for player in players {
            tournament.check_not_entered(&player)?;
            tournament.players.push(player);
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

    pub fn player(&self, id: TournamentPlayerId) -> Option<&TournamentPlayer> {
        self.players.iter().find(|p| p.id == id)
    }

    /// A player's rating for this tournament's time control (`None` = unrated).
    pub fn rating_of(&self, player: &TournamentPlayer) -> Option<Rating> {
        player
            .ratings
            .for_time_control(self.settings.time_control())
    }

    /// Replaces the settings. After the start, only name, place, dates and
    /// time-control text may change.
    pub fn update_settings(&mut self, settings: TournamentSettings) -> Result<(), TournamentError> {
        if self.status != TournamentStatus::Draft && self.settings.changes_fixed_settings(&settings)
        {
            return Err(TournamentError::SettingsFixedAfterStart);
        }
        self.settings = settings;
        Ok(())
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
        self.players.push(entry);
        Ok(&self.players[self.players.len() - 1])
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
        Ok(())
    }

    fn check_draft(&self) -> Result<(), TournamentError> {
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

/// Why a tournament change was rejected. Sent to the frontend as a code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, thiserror::Error)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum TournamentError {
    #[error("only possible while the tournament is a draft")]
    NotDraft,
    #[error("time control, pairing system, bye points and tiebreaks are fixed after the start")]
    SettingsFixedAfterStart,
    #[error("player is already in this tournament")]
    PlayerAlreadyEntered,
    #[error("player is not in this tournament")]
    PlayerNotInTournament,
    /// An internal error (storage gave two entries the same ID), not a user mistake.
    #[error("two tournament players have the same ID")]
    DuplicateTournamentPlayerId,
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

    fn started() -> Tournament {
        Tournament::from_parts(
            TournamentId(1),
            settings(settings_input()),
            TournamentStatus::Started,
            vec![],
        )
        .unwrap()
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
    fn from_parts_rejects_duplicate_entries() {
        let a = TournamentPlayer::snapshot(TournamentPlayerId(1), &player(10, "A"));
        let same_player = TournamentPlayer::snapshot(TournamentPlayerId(2), &player(10, "A"));
        let same_id = TournamentPlayer::snapshot(TournamentPlayerId(1), &player(11, "B"));
        let build = |players| {
            Tournament::from_parts(
                TournamentId(1),
                settings(settings_input()),
                TournamentStatus::Draft,
                players,
            )
        };
        assert_eq!(
            build(vec![a.clone(), same_player]).unwrap_err(),
            TournamentError::PlayerAlreadyEntered
        );
        assert_eq!(
            build(vec![a, same_id]).unwrap_err(),
            TournamentError::DuplicateTournamentPlayerId
        );
    }
}
