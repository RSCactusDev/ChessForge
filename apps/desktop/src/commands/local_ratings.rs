//! The club's local ratings (spec §8a): always recalculated from the tournaments.

use chessforge_domain::{
    EntryRating, LocalRatingReport, LocalRatings, LocalStart, Rating, TimeControl, TournamentId,
    local_rating_reports, local_ratings, local_ratings_before,
};
use tauri::State;

use crate::error::ErrorCode;
use crate::state::AppState;

/// Every player's local ratings, per time control.
#[tauri::command]
pub async fn get_local_ratings(state: State<'_, AppState>) -> Result<LocalRatings, ErrorCode> {
    let tournaments = state.storage().all_tournaments().await?;
    let start = local_start(&state).await?;
    Ok(local_ratings(&tournaments, &start)?)
}

/// One tournament's local rating calculation (a running one counts its closed rounds).
#[tauri::command]
pub async fn get_local_rating_reports(
    state: State<'_, AppState>,
    id: TournamentId,
) -> Result<Vec<LocalRatingReport>, ErrorCode> {
    let tournaments = state.storage().all_tournaments().await?;
    let target = tournaments
        .iter()
        .find(|t| t.id() == id)
        .ok_or(chessforge_storage::StorageError::TournamentNotFound)?;
    let start = local_start(&state).await?;
    Ok(local_rating_reports(&tournaments, target, &start)?)
}

/// Each player's local rating going into a tournament, in its time control (a chess
/// + checkers tournament: its chess one), to show beside the FIDE rating.
#[tauri::command]
pub async fn get_local_ratings_before(
    state: State<'_, AppState>,
    id: TournamentId,
) -> Result<Vec<EntryRating>, ErrorCode> {
    let tournaments = state.storage().all_tournaments().await?;
    let target = tournaments
        .iter()
        .find(|t| t.id() == id)
        .ok_or(chessforge_storage::StorageError::TournamentNotFound)?;
    let start = local_start(&state).await?;
    let time_control: TimeControl = target.settings().time_control();
    let before = local_ratings_before(&tournaments, target, &start, time_control)?;
    Ok(target
        .players()
        .iter()
        .filter_map(|p| {
            before.get(&p.id).map(|&rating| EntryRating {
                player: p.id,
                rating,
            })
        })
        .collect())
}

/// The local rating players without a FIDE rating start with.
#[tauri::command]
pub async fn get_local_start_rating(state: State<'_, AppState>) -> Result<Rating, ErrorCode> {
    Ok(state.storage().local_start_rating().await?)
}

#[tauri::command]
pub async fn set_local_start_rating(
    state: State<'_, AppState>,
    rating: u16,
) -> Result<Rating, ErrorCode> {
    let rating = Rating::new(rating)?;
    state.storage().set_local_start_rating(rating).await?;
    Ok(rating)
}

/// The default start rating, and the player list for players whose tournament
/// copy has no FIDE rating.
async fn local_start(state: &AppState) -> Result<LocalStart, ErrorCode> {
    let default = state.storage().local_start_rating().await?;
    let players = state.storage().players().await?;
    Ok(LocalStart::new(default, &players))
}
