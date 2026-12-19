use chessforge_domain::{Language, Theme};
use tauri::State;

use crate::error::ErrorCode;
use crate::state::AppState;

/// The saved UI language, or `null` on first launch (the frontend then picks one).
#[tauri::command]
pub async fn get_language(state: State<'_, AppState>) -> Result<Option<Language>, ErrorCode> {
    Ok(state.storage.language().await?)
}

/// Saves the UI language.
#[tauri::command]
pub async fn set_language(state: State<'_, AppState>, language: Language) -> Result<(), ErrorCode> {
    Ok(state.storage.set_language(language).await?)
}

/// The saved color theme; dark until one is chosen.
#[tauri::command]
pub async fn get_theme(state: State<'_, AppState>) -> Result<Theme, ErrorCode> {
    Ok(state.storage.theme().await?.unwrap_or_default())
}

/// Saves the color theme.
#[tauri::command]
pub async fn set_theme(state: State<'_, AppState>, theme: Theme) -> Result<(), ErrorCode> {
    Ok(state.storage.set_theme(theme).await?)
}

/// Whether the final standings show medals for the first three places.
#[tauri::command]
pub async fn get_show_medals(state: State<'_, AppState>) -> Result<bool, ErrorCode> {
    Ok(state.storage.show_medals().await?)
}

/// Turns the medals in the final standings on or off.
#[tauri::command]
pub async fn set_show_medals(state: State<'_, AppState>, show: bool) -> Result<(), ErrorCode> {
    Ok(state.storage.set_show_medals(show).await?)
}
