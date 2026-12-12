use chessforge_domain::{Player, PlayerDetails, PlayerId, PlayerInput};
use tauri::State;

use crate::error::ErrorCode;
use crate::state::AppState;

/// All players in the shared player database.
#[tauri::command]
pub async fn list_players(state: State<'_, AppState>) -> Result<Vec<Player>, ErrorCode> {
    Ok(state.storage.players().await?)
}

/// Adds a player after checking the details.
#[tauri::command]
pub async fn create_player(
    state: State<'_, AppState>,
    input: PlayerInput,
) -> Result<Player, ErrorCode> {
    let details = PlayerDetails::new(input)?;
    Ok(state.storage.create_player(&details).await?)
}

/// Replaces a player's details after checking them.
#[tauri::command]
pub async fn update_player(
    state: State<'_, AppState>,
    id: PlayerId,
    input: PlayerInput,
) -> Result<Player, ErrorCode> {
    let details = PlayerDetails::new(input)?;
    Ok(state.storage.update_player(id, &details).await?)
}

/// Deletes a player (refused while the player is in a tournament).
#[tauri::command]
pub async fn delete_player(state: State<'_, AppState>, id: PlayerId) -> Result<(), ErrorCode> {
    Ok(state.storage.delete_player(id).await?)
}
