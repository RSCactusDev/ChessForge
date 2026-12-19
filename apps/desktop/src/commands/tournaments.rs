use chessforge_domain::{
    PlayerId, SeedingRequest, SettingsInput, TournamentDetails, TournamentId, TournamentPlayerId,
    TournamentSettings, TournamentSummary,
};
use tauri::State;

use crate::error::{AppError, ErrorCode};
use crate::state::AppState;

/// All tournaments, newest first.
#[tauri::command]
pub async fn list_tournaments(
    state: State<'_, AppState>,
) -> Result<Vec<TournamentSummary>, ErrorCode> {
    Ok(state.storage().tournament_summaries().await?)
}

/// One tournament with its players.
#[tauri::command]
pub async fn get_tournament(
    state: State<'_, AppState>,
    id: TournamentId,
) -> Result<TournamentDetails, ErrorCode> {
    Ok(state.storage().tournament(id).await?.details())
}

/// Creates a draft tournament.
#[tauri::command]
pub async fn create_tournament(
    state: State<'_, AppState>,
    input: SettingsInput,
) -> Result<TournamentDetails, ErrorCode> {
    let settings = TournamentSettings::new(input)?;
    Ok(state
        .storage()
        .create_tournament(&settings)
        .await?
        .details())
}

/// Changes a tournament's settings (after the start, only name, place, dates and
/// time-control text).
#[tauri::command]
pub async fn update_tournament_settings(
    state: State<'_, AppState>,
    id: TournamentId,
    input: SettingsInput,
) -> Result<TournamentDetails, ErrorCode> {
    let settings = TournamentSettings::new(input)?;
    let (_, t) = state
        .storage()
        .update_tournament(id, |t, _| Ok::<_, ErrorCode>(t.update_settings(settings)?))
        .await?;
    Ok(t.details())
}

/// Deletes a tournament with all its rounds and results. A started or finished one
/// needs `confirmed_started`: the arbiter's second confirmation.
#[tauri::command]
pub async fn delete_tournament(
    state: State<'_, AppState>,
    id: TournamentId,
    confirmed_started: bool,
) -> Result<(), ErrorCode> {
    state
        .storage()
        .tournament(id)
        .await?
        .check_deletable(confirmed_started)?;
    Ok(state.storage().delete_tournament(id).await?)
}

/// Enters players from the shared list (Draft only), all or none.
#[tauri::command]
pub async fn add_tournament_players(
    state: State<'_, AppState>,
    id: TournamentId,
    player_ids: Vec<PlayerId>,
) -> Result<TournamentDetails, ErrorCode> {
    let mut players = Vec::with_capacity(player_ids.len());
    for player_id in player_ids {
        let player = state
            .storage()
            .player(player_id)
            .await?
            .ok_or(AppError::PlayerNotFound)?;
        players.push(player);
    }
    let (_, t) = state
        .storage()
        .update_tournament(id, |t, ids| {
            for player in &players {
                t.add_player(ids.allocate(), player)?;
            }
            Ok::<_, ErrorCode>(())
        })
        .await?;
    Ok(t.details())
}

/// Removes a player from a draft tournament.
#[tauri::command]
pub async fn remove_tournament_player(
    state: State<'_, AppState>,
    id: TournamentId,
    player: TournamentPlayerId,
) -> Result<TournamentDetails, ErrorCode> {
    let (_, t) = state
        .storage()
        .update_tournament(id, |t, _| Ok::<_, ErrorCode>(t.remove_player(player)?))
        .await?;
    Ok(t.details())
}

/// Assigns start numbers: by rating, by random draw (the seed comes from the
/// frontend and is recorded) or as entered.
#[tauri::command]
pub async fn assign_start_numbers(
    state: State<'_, AppState>,
    id: TournamentId,
    request: SeedingRequest,
) -> Result<TournamentDetails, ErrorCode> {
    let (_, t) = state
        .storage()
        .update_tournament(id, |t, _| {
            Ok::<_, ErrorCode>(t.assign_start_numbers(request)?)
        })
        .await?;
    Ok(t.details())
}

/// Starts the tournament: the player list and fixed settings can't change after this.
#[tauri::command]
pub async fn start_tournament(
    state: State<'_, AppState>,
    id: TournamentId,
) -> Result<TournamentDetails, ErrorCode> {
    let (_, t) = state
        .storage()
        .update_tournament(id, |t, _| Ok::<_, ErrorCode>(t.start()?))
        .await?;
    Ok(t.details())
}

/// Takes a started tournament back to a draft while no round is closed: the open
/// round's pairings and results are deleted.
#[tauri::command]
pub async fn undo_start_tournament(
    state: State<'_, AppState>,
    id: TournamentId,
) -> Result<TournamentDetails, ErrorCode> {
    let (_, t) = state
        .storage()
        .update_tournament(id, |t, _| Ok::<_, ErrorCode>(t.undo_start()?))
        .await?;
    Ok(t.details())
}
