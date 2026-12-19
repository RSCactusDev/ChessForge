//! Marathons: series of tournaments with one combined standings table.

use chessforge_domain::{
    Marathon, MarathonId, MarathonInput, MarathonSettings, MarathonStandings, TournamentId,
    marathon_standings,
};
use tauri::State;

use crate::error::ErrorCode;
use crate::state::AppState;

/// All marathons, newest first.
#[tauri::command]
pub async fn list_marathons(state: State<'_, AppState>) -> Result<Vec<Marathon>, ErrorCode> {
    Ok(state.storage().marathons().await?)
}

#[tauri::command]
pub async fn get_marathon(
    state: State<'_, AppState>,
    id: MarathonId,
) -> Result<Marathon, ErrorCode> {
    Ok(state.storage().marathon(id).await?)
}

/// The place-points table a new marathon starts with.
#[tauri::command]
pub fn default_marathon_place_points() -> Vec<u16> {
    MarathonSettings::default_place_points()
}

#[tauri::command]
pub async fn create_marathon(
    state: State<'_, AppState>,
    input: MarathonInput,
) -> Result<Marathon, ErrorCode> {
    let settings = MarathonSettings::new(input)?;
    Ok(state.storage().create_marathon(&settings).await?)
}

#[tauri::command]
pub async fn update_marathon(
    state: State<'_, AppState>,
    id: MarathonId,
    input: MarathonInput,
) -> Result<Marathon, ErrorCode> {
    let settings = MarathonSettings::new(input)?;
    Ok(state.storage().update_marathon(id, &settings).await?)
}

/// Deletes the marathon; its tournaments stay.
#[tauri::command]
pub async fn delete_marathon(state: State<'_, AppState>, id: MarathonId) -> Result<(), ErrorCode> {
    Ok(state.storage().delete_marathon(id).await?)
}

/// Adds a tournament as the marathon's last stage.
#[tauri::command]
pub async fn add_marathon_stage(
    state: State<'_, AppState>,
    id: MarathonId,
    tournament: TournamentId,
) -> Result<Marathon, ErrorCode> {
    Ok(state.storage().add_marathon_stage(id, tournament).await?)
}

/// Takes a tournament out of the marathon; the tournament stays.
#[tauri::command]
pub async fn remove_marathon_stage(
    state: State<'_, AppState>,
    id: MarathonId,
    tournament: TournamentId,
) -> Result<Marathon, ErrorCode> {
    Ok(state
        .storage()
        .remove_marathon_stage(id, tournament)
        .await?)
}

/// The marathon's combined standings, counting each stage's closed rounds.
#[tauri::command]
pub async fn get_marathon_standings(
    state: State<'_, AppState>,
    id: MarathonId,
) -> Result<MarathonStandings, ErrorCode> {
    let marathon = state.storage().marathon(id).await?;
    let mut stages = Vec::with_capacity(marathon.stages.len());
    for stage in &marathon.stages {
        stages.push(state.storage().tournament(*stage).await?);
    }
    Ok(marathon_standings(&marathon.settings, &stages)?)
}
