//! Tournaments with groups (spec §4a): join tournaments as groups of one event,
//! rename and reorder them, add a group, or separate them again.

use chessforge_domain::{
    Event, EventGroup, EventId, TournamentId, check_event_name, check_groups, check_join,
};
use tauri::State;

use crate::error::{AppError, ErrorCode};
use crate::state::AppState;

/// Every tournament with groups, with its groups in tab order.
#[tauri::command]
pub async fn list_events(state: State<'_, AppState>) -> Result<Vec<Event>, ErrorCode> {
    Ok(state.storage().events().await?)
}

/// The tournament with groups that `tournament` is a group of, if any.
#[tauri::command]
pub async fn tournament_event(
    state: State<'_, AppState>,
    tournament: TournamentId,
) -> Result<Option<Event>, ErrorCode> {
    Ok(state.storage().event_of(tournament).await?)
}

/// Joins tournaments into one, as its groups (in this order). Their players,
/// rounds and results don't change; each is renamed "name – group".
#[tauri::command]
pub async fn join_tournaments(
    state: State<'_, AppState>,
    name: String,
    groups: Vec<EventGroup>,
) -> Result<Event, ErrorCode> {
    let name = check_event_name(&name)?;
    let groups = check_join(&name, &groups)?;
    Ok(state.storage().join_into_event(&name, &groups).await?)
}

/// Makes an ordinary tournament the first group (`this_group`) of a new tournament
/// with groups `name`, with an empty second group `new_group` set up like it.
#[tauri::command]
pub async fn split_into_groups(
    state: State<'_, AppState>,
    name: String,
    tournament: TournamentId,
    this_group: String,
    new_group: String,
) -> Result<Event, ErrorCode> {
    let name = check_event_name(&name)?;
    // The new group's tournament doesn't exist yet: a placeholder for the checks.
    let groups = check_join(
        &name,
        &[
            EventGroup {
                tournament,
                name: this_group,
            },
            EventGroup {
                tournament: TournamentId(-1),
                name: new_group,
            },
        ],
    )?;
    let (this_group, new_group) = (&groups[0].name, &groups[1].name);
    Ok(state
        .storage()
        .split_into_groups(&name, tournament, this_group, new_group)
        .await?)
}

/// Renames a tournament with groups and its groups, and sets their order.
#[tauri::command]
pub async fn update_event(
    state: State<'_, AppState>,
    id: EventId,
    name: String,
    groups: Vec<EventGroup>,
) -> Result<Event, ErrorCode> {
    let name = check_event_name(&name)?;
    let groups = check_groups(&name, &groups)?;
    Ok(state.storage().update_event(id, &name, &groups).await?)
}

/// Adds an empty group with the settings of the group `like`. Returns its
/// tournament.
#[tauri::command]
pub async fn add_event_group(
    state: State<'_, AppState>,
    id: EventId,
    name: String,
    like: TournamentId,
) -> Result<TournamentId, ErrorCode> {
    let event = state
        .storage()
        .event_of(like)
        .await?
        .filter(|e| e.id == id)
        .ok_or(ErrorCode::App(AppError::EventChanged))?;
    let mut groups = event.groups;
    // The new group's tournament doesn't exist yet: a placeholder for the checks.
    groups.push(EventGroup {
        tournament: TournamentId(-1),
        name,
    });
    let checked = check_groups(&event.name, &groups)?;
    let name = checked.last().map(|g| g.name.clone()).unwrap_or_default();
    Ok(state.storage().add_event_group(id, &name, like).await?)
}

/// Takes one group out of a tournament with groups; it becomes an ordinary
/// tournament (one group left dissolves the tournament with groups).
#[tauri::command]
pub async fn remove_event_group(
    state: State<'_, AppState>,
    id: EventId,
    tournament: TournamentId,
) -> Result<(), ErrorCode> {
    Ok(state.storage().remove_event_group(id, tournament).await?)
}

/// Separates the groups back into ordinary tournaments (they keep their names
/// and everything in them).
#[tauri::command]
pub async fn separate_event(state: State<'_, AppState>, id: EventId) -> Result<(), ErrorCode> {
    Ok(state.storage().separate_event(id).await?)
}
