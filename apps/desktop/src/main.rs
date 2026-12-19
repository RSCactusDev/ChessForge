// Hide the extra console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod data_dir;
mod error;
mod events;
mod menu;
mod state;

use chessforge_storage::Storage;
use tauri::Manager;

use crate::state::AppState;

const DB_FILE_NAME: &str = "chessforge.db";

/// The `data` folder next to the app when portable mode is on (see `data_dir`).
fn portable_data_dir() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let appimage = std::env::var_os("APPIMAGE").map(std::path::PathBuf::from);
    let location = data_dir::app_location(&exe, appimage.as_deref())?;
    data_dir::portable_data_dir(&location, |p| p.exists())
}

fn main() {
    let specta = commands::specta_builder();

    #[cfg(debug_assertions)]
    if let Err(err) = commands::export_bindings(&specta) {
        eprintln!("failed to export TypeScript bindings: {err}");
    }

    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .menu(menu::app_menu)
        .invoke_handler(specta.invoke_handler())
        .setup(move |app| {
            specta.mount_events(app)?;

            let data_dir = match portable_data_dir() {
                Some(dir) => dir,
                None => app.path().app_data_dir()?,
            };
            std::fs::create_dir_all(&data_dir)?;
            let storage =
                tauri::async_runtime::block_on(Storage::open(&data_dir.join(DB_FILE_NAME)))?;
            app.manage(AppState { storage });
            Ok(())
        })
        .run(tauri::generate_context!());

    if let Err(err) = result {
        eprintln!("ChessForge failed to run: {err}");
        std::process::exit(1);
    }
}
