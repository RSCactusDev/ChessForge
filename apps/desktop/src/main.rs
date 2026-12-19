// Hide the extra console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod data_dir;
mod error;
mod events;
#[cfg(target_os = "macos")]
mod menu;
mod state;

use chessforge_storage::Storage;
use tauri::Manager;

use crate::state::AppState;

/// The `data` folder next to the app when portable mode is on (see `data_dir`).
fn portable_data_dir() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let appimage = std::env::var_os("APPIMAGE").map(std::path::PathBuf::from);
    let location = data_dir::app_location(&exe, appimage.as_deref())?;
    data_dir::portable_data_dir(&location, |p| p.exists())
}

/// The current UTC time as "2026-12-19-153000", for safety copies' file names.
pub(crate) fn utc_stamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (days, rest) = (secs / 86_400, secs % 86_400);
    // Days since 1970-01-01 to a civil date (Howard Hinnant's algorithm).
    let z = i64::try_from(days).unwrap_or(0) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}-{:02}{:02}{:02}",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

fn main() {
    let specta = commands::specta_builder();

    #[cfg(debug_assertions)]
    if let Err(err) = commands::export_bindings(&specta) {
        eprintln!("failed to export TypeScript bindings: {err}");
    }

    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init());
    // Only macOS gets a menu bar (its menu is outside the window); on Windows and
    // Linux the app's own sidebar and header are the menu.
    #[cfg(target_os = "macos")]
    let builder = builder.menu(menu::app_menu);
    let result = builder
        .invoke_handler(specta.invoke_handler())
        .setup(move |app| {
            specta.mount_events(app)?;

            let data_dir = match portable_data_dir() {
                Some(dir) => dir,
                None => app.path().app_data_dir()?,
            };
            std::fs::create_dir_all(&data_dir)?;
            let db = data_dir.join(commands::data::DB_FILE);
            // An import confirmed before the restart replaces the data now.
            tauri::async_runtime::block_on(commands::data::swap_in_import(
                &data_dir,
                &db,
                &utc_stamp(),
            ));
            let storage = tauri::async_runtime::block_on(Storage::open(&db))?;
            app.manage(AppState::new(storage, data_dir));
            Ok(())
        })
        .run(tauri::generate_context!());

    if let Err(err) = result {
        eprintln!("ChessForge failed to run: {err}");
        std::process::exit(1);
    }
}
