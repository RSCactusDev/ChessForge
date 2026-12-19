//! Moving all data to another computer: export the whole database to one file,
//! and import such a file (it replaces everything, after a safety copy, when the
//! app restarts).

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use chessforge_domain::DataSummary;
use chessforge_storage::{Storage, StorageError};
use tauri::{AppHandle, State};

use crate::commands::print::has_extension;
use crate::error::{AppError, ErrorCode};
use crate::state::AppState;

/// The export file's extension.
pub const EXTENSION: &str = "chessforge";
/// The database's name inside an export.
const ENTRY: &str = "chessforge.db";
/// An import waiting for the user's confirmation.
const PENDING: &str = "chessforge.db.pending";
/// An import confirmed: swapped in at the next start.
pub const IMPORT: &str = "chessforge.db.import";
/// Where safety copies go, in the data folder.
pub const BACKUPS: &str = "backups";

/// What this computer's data holds.
#[tauri::command]
pub async fn data_summary(state: State<'_, AppState>) -> Result<DataSummary, ErrorCode> {
    Ok(state.storage.summary().await?)
}

/// Writes all data to `path` (a `.chessforge` file); the FIDE list only if
/// `include_fide_list`. Returns what the file holds.
#[tauri::command]
pub async fn export_data(
    state: State<'_, AppState>,
    path: String,
    include_fide_list: bool,
) -> Result<DataSummary, ErrorCode> {
    let path = PathBuf::from(path);
    if !has_extension(&path, &[EXTENSION]) {
        return Err(AppError::NotDataFile.into());
    }
    let copy = state.data_dir.join("chessforge.db.export");
    remove_quietly(&copy);
    let summary = state.storage.copy_to(&copy, include_fide_list).await;
    let zipped = match summary {
        Ok(_) => {
            let (copy, path) = (copy.clone(), path.clone());
            tauri::async_runtime::spawn_blocking(move || zip_file(&copy, &path))
                .await
                .map_err(|_| AppError::FileNotSaved)
                .and_then(|r| r)
        }
        Err(_) => Err(AppError::FileNotSaved),
    };
    remove_quietly(&copy);
    zipped?;
    Ok(summary?)
}

/// Reads an export and checks it can be imported; it then waits for
/// [`apply_import`] (or [`cancel_import`]). Returns what it holds.
#[tauri::command]
pub async fn prepare_import(
    state: State<'_, AppState>,
    path: String,
) -> Result<DataSummary, ErrorCode> {
    let path = PathBuf::from(path);
    if !has_extension(&path, &[EXTENSION]) {
        return Err(AppError::NotDataFile.into());
    }
    let pending = state.data_dir.join(PENDING);
    remove_quietly(&pending);
    let target = pending.clone();
    tauri::async_runtime::spawn_blocking(move || unzip_file(&path, &target))
        .await
        .map_err(|_| AppError::NotDataFile)??;
    match Storage::inspect(&pending).await {
        Ok(summary) => Ok(summary),
        Err(err) => {
            remove_quietly(&pending);
            Err(err.into())
        }
    }
}

/// Drops an import that wasn't confirmed.
#[tauri::command]
pub async fn cancel_import(state: State<'_, AppState>) -> Result<(), ErrorCode> {
    remove_quietly(&state.data_dir.join(PENDING));
    Ok(())
}

/// Confirms the prepared import and restarts the app, which swaps it in (after
/// a safety copy of the current data).
#[tauri::command]
pub async fn apply_import(app: AppHandle, state: State<'_, AppState>) -> Result<(), ErrorCode> {
    let pending = state.data_dir.join(PENDING);
    if !pending.exists() {
        return Err(AppError::NotDataFile.into());
    }
    std::fs::rename(&pending, state.data_dir.join(IMPORT)).map_err(|_| AppError::FileNotSaved)?;
    state.storage.close().await;
    app.restart()
}

/// At startup, before the database is opened: swaps in a confirmed import. The
/// current database is first copied to `backups/` (named with `stamp`). An
/// import that can't be read is set aside and the current data kept.
pub async fn swap_in_import(data_dir: &Path, db: &Path, stamp: &str) -> Result<(), StorageError> {
    remove_quietly(&data_dir.join(PENDING));
    let import = data_dir.join(IMPORT);
    if !import.exists() {
        return Ok(());
    }
    if Storage::inspect(&import).await.is_err() {
        let _ = std::fs::rename(&import, data_dir.join("chessforge.db.import-failed"));
        return Ok(());
    }
    if db.exists() {
        let backups = data_dir.join(BACKUPS);
        let _ = std::fs::create_dir_all(&backups);
        chessforge_storage::copy_file(db, &backups.join(format!("chessforge-{stamp}.db"))).await?;
        for suffix in ["", "-wal", "-shm"] {
            remove_quietly(&PathBuf::from(format!("{}{suffix}", db.display())));
        }
    }
    let _ = std::fs::rename(&import, db);
    Ok(())
}

fn zip_file(file: &Path, zip_path: &Path) -> Result<(), AppError> {
    let write = || -> std::io::Result<()> {
        let mut zip = zip::ZipWriter::new(File::create(zip_path)?);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .large_file(true);
        zip.start_file(ENTRY, options)?;
        std::io::copy(&mut File::open(file)?, &mut zip)?;
        zip.finish()?.flush()
    };
    write().map_err(|_| {
        remove_quietly(zip_path);
        AppError::FileNotSaved
    })
}

fn unzip_file(zip_path: &Path, target: &Path) -> Result<(), AppError> {
    let file = File::open(zip_path).map_err(|_| AppError::NotDataFile)?;
    let mut archive = zip::ZipArchive::new(file).map_err(|_| AppError::NotDataFile)?;
    let mut entry = archive.by_name(ENTRY).map_err(|_| AppError::NotDataFile)?;
    let mut out = File::create(target).map_err(|_| AppError::FileNotSaved)?;
    let mut buffer = vec![0; 1 << 20];
    loop {
        let n = entry.read(&mut buffer).map_err(|_| AppError::NotDataFile)?;
        if n == 0 {
            break;
        }
        out.write_all(&buffer[..n])
            .map_err(|_| AppError::FileNotSaved)?;
    }
    Ok(())
}

fn remove_quietly(path: &Path) {
    let _ = std::fs::remove_file(path);
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_zipped_file_comes_back_unchanged() {
        let dir = std::env::temp_dir().join(format!("chessforge-data-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("a.db");
        let bytes: Vec<u8> = (0..300_000u32)
            .flat_map(|i| (i % 251).to_le_bytes())
            .collect();
        std::fs::write(&file, &bytes).unwrap();
        let zipped = dir.join("export.chessforge");
        zip_file(&file, &zipped).unwrap();
        let back = dir.join("back.db");
        unzip_file(&zipped, &back).unwrap();
        assert_eq!(std::fs::read(&back).unwrap(), bytes);

        let not_zip = dir.join("other.chessforge");
        std::fs::write(&not_zip, "hello").unwrap();
        assert!(matches!(
            unzip_file(&not_zip, &back),
            Err(AppError::NotDataFile)
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_import_replaces_the_data_at_startup_after_a_safety_copy() {
        use chessforge_domain::{PlayerDetails, PlayerInput};
        tauri::async_runtime::block_on(async {
            let dir = std::env::temp_dir().join(format!("chessforge-swap-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let player = |surname: &str| {
                PlayerDetails::new(PlayerInput {
                    surname: surname.into(),
                    first_name: "Ona".into(),
                    ..Default::default()
                })
                .unwrap()
            };
            // The other computer's data, exported.
            let other = Storage::open(&dir.join("other.db")).await.unwrap();
            other.create_player(&player("Imported")).await.unwrap();
            other.copy_to(&dir.join(IMPORT), true).await.unwrap();
            other.close().await;
            // This computer's data.
            let db = dir.join("chessforge.db");
            let here = Storage::open(&db).await.unwrap();
            here.create_player(&player("Here")).await.unwrap();
            here.close().await;

            swap_in_import(&dir, &db, "2026-12-19-120000")
                .await
                .unwrap();
            let now = Storage::open(&db).await.unwrap();
            let names: Vec<String> = now
                .players()
                .await
                .unwrap()
                .iter()
                .map(|p| p.details.surname().to_owned())
                .collect();
            assert_eq!(names, ["Imported"]);
            now.close().await;
            assert!(!dir.join(IMPORT).exists());
            let backup = dir.join(BACKUPS).join("chessforge-2026-12-19-120000.db");
            let kept = Storage::open(&backup).await.unwrap();
            assert_eq!(kept.players().await.unwrap()[0].details.surname(), "Here");
            kept.close().await;
            std::fs::remove_dir_all(&dir).unwrap();
        });
    }
}
