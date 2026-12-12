// Hide the extra console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod error;
mod events;
mod state;

use chessforge_storage::Storage;
use tauri::Manager;

use crate::state::AppState;

const DB_FILE_NAME: &str = "chessforge.db";

fn main() {
    let specta = commands::specta_builder();

    #[cfg(debug_assertions)]
    if let Err(err) = commands::export_bindings(&specta) {
        eprintln!("failed to export TypeScript bindings: {err}");
    }

    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(specta.invoke_handler())
        .setup(move |app| {
            specta.mount_events(app)?;

            let data_dir = app.path().app_data_dir()?;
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
