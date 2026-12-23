//! Moving all data to another computer: export the whole database to one file,
//! and import such a file (it replaces everything, after a safety copy, when the
//! app restarts).

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use chessforge_domain::DataSummary;
use chessforge_storage::Storage;
use tauri::State;

use crate::commands::print::has_extension;
use crate::error::{AppError, ErrorCode};
use crate::state::AppState;

/// The export file's extension.
pub const EXTENSION: &str = "duelio";
/// What can be imported: also exports made when the app was called ChessForge.
const IMPORT_EXTENSIONS: [&str; 2] = [EXTENSION, "chessforge"];
/// The database file in the data folder.
pub const DB_FILE: &str = "chessforge.db";
/// The database's name inside an export (the same in old and new exports).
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
    Ok(state.storage().summary().await?)
}

/// Writes all data to `path` (a `.duelio` file); the FIDE list only if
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
    let summary = state.storage().copy_to(&copy, include_fide_list).await;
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
    if !has_extension(&path, &IMPORT_EXTENSIONS) {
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

/// Confirms the prepared import and swaps it in now, without restarting: a safety
/// copy of the current data goes to `backups/`, the database is closed, the
/// imported file takes its place and is opened (upgraded if it's from an older
/// version). If anything fails the current data is put back.
#[tauri::command]
pub async fn apply_import(state: State<'_, AppState>) -> Result<DataSummary, ErrorCode> {
    let pending = state.data_dir.join(PENDING);
    if !pending.exists() {
        return Err(AppError::NotDataFile.into());
    }
    let db = state.data_dir.join(DB_FILE);
    let current = state.storage();
    safety_copy(&state.data_dir, &current, &crate::utc_stamp()).await?;
    current.close().await;
    match replace_database(&db, &pending).await {
        Ok(storage) => {
            let summary = storage.summary().await;
            state.replace_storage(storage);
            Ok(summary?)
        }
        Err((err, storage)) => {
            if let Some(storage) = storage {
                state.replace_storage(storage);
            }
            Err(err)
        }
    }
}

/// At startup, before the database is opened: swaps in an import confirmed by an
/// older version of the app (which restarted to do it). Never stops the app
/// from starting: an import that can't be swapped in is set aside.
pub async fn swap_in_import(data_dir: &Path, db: &Path, stamp: &str) {
    remove_quietly(&data_dir.join(PENDING));
    let import = data_dir.join(IMPORT);
    if !import.exists() {
        return;
    }
    let ready = Storage::inspect(&import).await.is_ok()
        && (!db.exists() || {
            let backups = data_dir.join(BACKUPS);
            let _ = std::fs::create_dir_all(&backups);
            chessforge_storage::copy_file(db, &backups.join(format!("chessforge-{stamp}.db")))
                .await
                .is_ok()
        });
    let swapped = ready
        && match replace_database(db, &import).await {
            Ok(storage) => {
                storage.close().await;
                true
            }
            Err((_, storage)) => {
                if let Some(storage) = storage {
                    storage.close().await;
                }
                false
            }
        };
    if !swapped && import.exists() {
        let _ = std::fs::rename(&import, data_dir.join("chessforge.db.import-failed"));
    }
}

/// Copies the open database to `backups/chessforge-<stamp>.db`.
async fn safety_copy(data_dir: &Path, storage: &Storage, stamp: &str) -> Result<(), AppError> {
    let backups = data_dir.join(BACKUPS);
    std::fs::create_dir_all(&backups).map_err(|_| AppError::FileNotSaved)?;
    storage
        .copy_to(&backups.join(format!("chessforge-{stamp}.db")), true)
        .await
        .map_err(|_| AppError::FileNotSaved)?;
    Ok(())
}

/// Puts `import` in place of the (closed) database at `db` and opens it. On
/// failure the old database is put back and, if it opens, returned with the error.
async fn replace_database(
    db: &Path,
    import: &Path,
) -> Result<Storage, (ErrorCode, Option<Storage>)> {
    let old = with_suffix(db, ".replaced");
    for suffix in ["", "-wal", "-shm"] {
        remove_quietly(&with_suffix(&old, suffix));
    }
    // Move the old files aside (waiting for Windows to let go of them).
    let mut moved = Vec::new();
    for suffix in ["", "-wal", "-shm"] {
        let from = with_suffix(db, suffix);
        if from.exists() {
            if move_with_retries(&from, &with_suffix(&old, suffix))
                .await
                .is_err()
            {
                restore(db, &old, &moved);
                return Err((AppError::DataInUse.into(), Storage::open(db).await.ok()));
            }
            moved.push(suffix);
        }
    }
    if move_with_retries(import, db).await.is_err() {
        restore(db, &old, &moved);
        return Err((AppError::DataInUse.into(), Storage::open(db).await.ok()));
    }
    match Storage::open(db).await {
        Ok(storage) => {
            for suffix in moved {
                remove_quietly(&with_suffix(&old, suffix));
            }
            Ok(storage)
        }
        Err(err) => {
            for suffix in ["", "-wal", "-shm"] {
                remove_quietly(&with_suffix(db, suffix));
            }
            restore(db, &old, &moved);
            Err((err.into(), Storage::open(db).await.ok()))
        }
    }
}

/// Moves the files set aside back to `db`.
fn restore(db: &Path, old: &Path, moved: &[&str]) {
    for suffix in moved {
        let _ = std::fs::rename(with_suffix(old, suffix), with_suffix(db, suffix));
    }
}

/// Renames `from` to `to`, retrying for a few seconds while the file is still
/// held (Windows keeps a file locked briefly after it was closed).
async fn move_with_retries(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut tries = 0;
    loop {
        match std::fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(err) if tries >= 25 => return Err(err),
            Err(_) => {
                tries += 1;
                tokio_sleep(Duration::from_millis(200)).await;
            }
        }
    }
}

async fn tokio_sleep(duration: Duration) {
    let _ = tauri::async_runtime::spawn_blocking(move || std::thread::sleep(duration)).await;
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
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
    fn imports_accept_new_and_old_exports() {
        let dir = std::env::temp_dir();
        for name in ["a.duelio", "a.chessforge"] {
            assert!(has_extension(&dir.join(name), &IMPORT_EXTENSIONS), "{name}");
        }
        assert!(!has_extension(&dir.join("a.zip"), &IMPORT_EXTENSIONS));
    }

    #[test]
    fn a_zipped_file_comes_back_unchanged() {
        let dir = std::env::temp_dir().join(format!("chessforge-data-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("a.db");
        let bytes: Vec<u8> = (0..300_000u32)
            .flat_map(|i| (i % 251).to_le_bytes())
            .collect();
        std::fs::write(&file, &bytes).unwrap();
        let zipped = dir.join("export.duelio");
        zip_file(&file, &zipped).unwrap();
        let back = dir.join("back.db");
        unzip_file(&zipped, &back).unwrap();
        assert_eq!(std::fs::read(&back).unwrap(), bytes);

        let not_zip = dir.join("other.duelio");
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

            swap_in_import(&dir, &db, "2026-12-19-120000").await;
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

    fn surnames(storage: &Storage) -> Vec<String> {
        tauri::async_runtime::block_on(storage.players())
            .unwrap()
            .iter()
            .map(|p| p.details.surname().to_owned())
            .collect()
    }

    fn test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("chessforge-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    async fn storage_with(path: &Path, surname: &str) -> Storage {
        use chessforge_domain::{PlayerDetails, PlayerInput};
        let storage = Storage::open(path).await.unwrap();
        let details = PlayerDetails::new(PlayerInput {
            surname: surname.into(),
            first_name: "Ona".into(),
            ..Default::default()
        })
        .unwrap();
        storage.create_player(&details).await.unwrap();
        storage
    }

    #[test]
    fn a_running_app_swaps_in_an_import_and_leaves_nothing_behind() {
        let dir = test_dir("replace");
        let db = dir.join(DB_FILE);
        let import = dir.join(PENDING);
        let opened = tauri::async_runtime::block_on(async {
            let other = storage_with(&dir.join("other.db"), "Imported").await;
            other.copy_to(&import, true).await.unwrap();
            other.close().await;
            storage_with(&db, "Here").await.close().await;
            replace_database(&db, &import).await
        });
        let storage = opened.map_err(|(code, _)| code).unwrap();
        assert_eq!(surnames(&storage), ["Imported"]);
        tauri::async_runtime::block_on(storage.close());
        assert!(!import.exists());
        for suffix in ["", "-wal", "-shm"] {
            assert!(!with_suffix(&with_suffix(&db, ".replaced"), suffix).exists());
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_import_that_does_not_open_puts_the_old_data_back() {
        let dir = test_dir("rollback");
        let db = dir.join(DB_FILE);
        let import = dir.join(PENDING);
        std::fs::write(&import, "not a database").unwrap();
        let result = tauri::async_runtime::block_on(async {
            storage_with(&db, "Here").await.close().await;
            replace_database(&db, &import).await
        });
        let Err((_, Some(storage))) = result else {
            panic!("the import should fail and the old data reopen");
        };
        assert_eq!(surnames(&storage), ["Here"]);
        tauri::async_runtime::block_on(storage.close());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
