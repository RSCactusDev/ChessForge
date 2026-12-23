//! Club statistics (spec §8c): always computed from the tournaments' results.

use chessforge_domain::{
    ClubStatistics, GameKind, PlayerId, PlayerStatistics, StatisticsFilter, TournamentId,
    TournamentStatistics, club_statistics, player_statistics, tournament_statistics,
};
use tauri::State;

use crate::error::ErrorCode;
use crate::state::AppState;

/// The club's totals and top lists: all years or one, both games or one.
#[tauri::command]
pub async fn get_club_statistics(
    state: State<'_, AppState>,
    year: Option<u16>,
    game: Option<GameKind>,
) -> Result<ClubStatistics, ErrorCode> {
    let tournaments = state.storage().all_tournaments().await?;
    let players = state.storage().players().await?;
    let filter = StatisticsFilter { year, game };
    Ok(club_statistics(&tournaments, &players, filter)?)
}

/// One player's statistics; `None` if none of their games count.
#[tauri::command]
pub async fn get_player_statistics(
    state: State<'_, AppState>,
    player: PlayerId,
    year: Option<u16>,
    game: Option<GameKind>,
) -> Result<Option<PlayerStatistics>, ErrorCode> {
    let tournaments = state.storage().all_tournaments().await?;
    let players = state.storage().players().await?;
    let filter = StatisticsFilter { year, game };
    Ok(player_statistics(&tournaments, &players, player, filter)?)
}

/// One tournament's results, highlights and players by city, club, age and sex.
#[tauri::command]
pub async fn get_tournament_statistics(
    state: State<'_, AppState>,
    id: TournamentId,
) -> Result<TournamentStatistics, ErrorCode> {
    let tournament = state.storage().tournament(id).await?;
    Ok(tournament_statistics(&tournament)?)
}
