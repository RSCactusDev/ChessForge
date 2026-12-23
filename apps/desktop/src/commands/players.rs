use chessforge_domain::{
    EntryNameDifference, EntryRef, Player, PlayerDetails, PlayerId, PlayerInput, TournamentId,
};
use tauri::State;

use crate::error::ErrorCode;
use crate::state::AppState;

/// All players in the shared player database.
#[tauri::command]
pub async fn list_players(state: State<'_, AppState>) -> Result<Vec<Player>, ErrorCode> {
    Ok(state.storage().players().await?)
}

/// Adds a player after checking the details.
#[tauri::command]
pub async fn create_player(
    state: State<'_, AppState>,
    input: PlayerInput,
) -> Result<Player, ErrorCode> {
    let details = PlayerDetails::new(input)?;
    Ok(state.storage().create_player(&details).await?)
}

/// Players whose details in a tournament differ from the player list (draft
/// tournaments follow the list, so these are started or finished ones), optionally
/// only for one player or one tournament.
#[tauri::command]
pub async fn entry_name_differences(
    state: State<'_, AppState>,
    player: Option<PlayerId>,
    tournament: Option<TournamentId>,
) -> Result<Vec<EntryNameDifference>, ErrorCode> {
    Ok(state
        .storage()
        .entry_name_differences(player, tournament)
        .await?)
}

/// Takes the player list's details into the given tournament entries (name, city, club, birth year and sex).
/// Returns how many were updated.
#[tauri::command]
pub async fn sync_entry_names(
    state: State<'_, AppState>,
    entries: Vec<EntryRef>,
) -> Result<u32, ErrorCode> {
    Ok(state.storage().sync_entry_names(&entries).await?)
}

/// Replaces a player's details after checking them (draft tournaments follow).
#[tauri::command]
pub async fn update_player(
    state: State<'_, AppState>,
    id: PlayerId,
    input: PlayerInput,
) -> Result<Player, ErrorCode> {
    let details = PlayerDetails::new(input)?;
    Ok(state.storage().update_player(id, &details).await?)
}

/// Deletes a player (refused while the player is in a tournament).
#[tauri::command]
pub async fn delete_player(state: State<'_, AppState>, id: PlayerId) -> Result<(), ErrorCode> {
    Ok(state.storage().delete_player(id).await?)
}
