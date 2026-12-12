use chessforge_domain::Language;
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
