use chessforge_domain::{HighlightColor, Language, MenuLayout, PrintTemplate, Theme};
use tauri::State;

use crate::error::ErrorCode;
use crate::state::AppState;

/// The saved UI language, or `null` on first launch (the frontend then picks one).
#[tauri::command]
pub async fn get_language(state: State<'_, AppState>) -> Result<Option<Language>, ErrorCode> {
    Ok(state.storage().language().await?)
}

/// Saves the UI language.
#[tauri::command]
pub async fn set_language(state: State<'_, AppState>, language: Language) -> Result<(), ErrorCode> {
    Ok(state.storage().set_language(language).await?)
}

/// The saved color theme; light until one is chosen.
#[tauri::command]
pub async fn get_theme(state: State<'_, AppState>) -> Result<Theme, ErrorCode> {
    Ok(state.storage().theme().await?.unwrap_or_default())
}

/// Saves the color theme.
#[tauri::command]
pub async fn set_theme(state: State<'_, AppState>, theme: Theme) -> Result<(), ErrorCode> {
    Ok(state.storage().set_theme(theme).await?)
}

/// The color of what is selected; green until changed.
#[tauri::command]
pub async fn get_highlight_color(state: State<'_, AppState>) -> Result<HighlightColor, ErrorCode> {
    Ok(state.storage().highlight_color().await?)
}

/// Saves the color of what is selected.
#[tauri::command]
pub async fn set_highlight_color(
    state: State<'_, AppState>,
    color: HighlightColor,
) -> Result<(), ErrorCode> {
    Ok(state.storage().set_highlight_color(color).await?)
}

/// Where the main menu sits; the icon sidebar until changed.
#[tauri::command]
pub async fn get_menu_layout(state: State<'_, AppState>) -> Result<MenuLayout, ErrorCode> {
    Ok(state.storage().menu_layout().await?)
}

/// Saves where the main menu sits.
#[tauri::command]
pub async fn set_menu_layout(
    state: State<'_, AppState>,
    layout: MenuLayout,
) -> Result<(), ErrorCode> {
    Ok(state.storage().set_menu_layout(layout).await?)
}

/// The printout template last chosen; classical until one is.
#[tauri::command]
pub async fn get_print_template(state: State<'_, AppState>) -> Result<PrintTemplate, ErrorCode> {
    Ok(state.storage().print_template().await?)
}

/// Saves the printout template.
#[tauri::command]
pub async fn set_print_template(
    state: State<'_, AppState>,
    template: PrintTemplate,
) -> Result<(), ErrorCode> {
    Ok(state.storage().set_print_template(template).await?)
}

/// Whether the final standings show medals for the first three places.
#[tauri::command]
pub async fn get_show_medals(state: State<'_, AppState>) -> Result<bool, ErrorCode> {
    Ok(state.storage().show_medals().await?)
}

/// Turns the medals in the final standings on or off.
#[tauri::command]
pub async fn set_show_medals(state: State<'_, AppState>, show: bool) -> Result<(), ErrorCode> {
    Ok(state.storage().set_show_medals(show).await?)
}
