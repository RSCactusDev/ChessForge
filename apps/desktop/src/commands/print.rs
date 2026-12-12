//! Data for the print views. Language-neutral: the frontend prints it in the chosen language.

use chessforge_domain::TournamentId;
use chessforge_reports::{CrosstableSheet, PairingsSheet, ResultSlips, StandingsSheet};
use tauri::State;

use crate::error::ErrorCode;
use crate::state::AppState;

#[tauri::command]
pub async fn print_pairings(
    state: State<'_, AppState>,
    id: TournamentId,
    round: u16,
) -> Result<PairingsSheet, ErrorCode> {
    let t = state.storage.tournament(id).await?;
    Ok(chessforge_reports::pairings(&t, round)?)
}

#[tauri::command]
pub async fn print_result_slips(
    state: State<'_, AppState>,
    id: TournamentId,
    round: u16,
) -> Result<ResultSlips, ErrorCode> {
    let t = state.storage.tournament(id).await?;
    Ok(chessforge_reports::result_slips(&t, round)?)
}

/// `after_round`: `null` = after the last closed round.
#[tauri::command]
pub async fn print_standings(
    state: State<'_, AppState>,
    id: TournamentId,
    after_round: Option<u16>,
) -> Result<StandingsSheet, ErrorCode> {
    let t = state.storage.tournament(id).await?;
    Ok(chessforge_reports::standings(&t, after_round)?)
}

/// `after_round`: `null` = after the last closed round.
#[tauri::command]
pub async fn print_crosstable(
    state: State<'_, AppState>,
    id: TournamentId,
    after_round: Option<u16>,
) -> Result<CrosstableSheet, ErrorCode> {
    let t = state.storage.tournament(id).await?;
    Ok(chessforge_reports::crosstable(&t, after_round)?)
}
