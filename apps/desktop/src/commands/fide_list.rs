//! FIDE's monthly rating list: import from the downloaded file, and search it.

use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

use chessforge_domain::{
    FideListInfo, FideListPlayer, PlayerId, RatingUpdates, name_matches, rating_updates,
    unlinked_name_keys,
};
use chessforge_storage::FideListImport;
use chessforge_trf::FideListLayout;
use serde::Serialize;
use tauri::State;
use tauri::ipc::Channel;

use crate::commands::print::has_extension;
use crate::error::{AppError, ErrorCode};
use crate::state::AppState;

/// Most players a search returns.
const SEARCH_LIMIT: u32 = 20;
/// Players stored per batch while importing.
const BATCH: usize = 5_000;

/// How far an import has got, in kilobytes of the list's text.
#[derive(Debug, Clone, Copy, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FideImportProgress {
    pub read: u32,
    pub total: u32,
}

fn kilobytes(bytes: u64) -> u32 {
    u32::try_from(bytes / 1024).unwrap_or(u32::MAX)
}

/// The imported FIDE list, if any.
#[tauri::command]
pub async fn get_fide_list_info(
    state: State<'_, AppState>,
) -> Result<Option<FideListInfo>, ErrorCode> {
    Ok(state.storage().fide_list_info().await?)
}

/// Players of the FIDE list whose name starts with `query`, or with that FIDE ID.
#[tauri::command]
pub async fn search_fide_list(
    state: State<'_, AppState>,
    query: String,
) -> Result<Vec<FideListPlayer>, ErrorCode> {
    Ok(state
        .storage()
        .search_fide_list(&query, SEARCH_LIMIT)
        .await?)
}

/// What updating the club's players' ratings from the FIDE list would change.
#[tauri::command]
pub async fn preview_fide_rating_updates(
    state: State<'_, AppState>,
) -> Result<RatingUpdates, ErrorCode> {
    compare_with_list(&state).await
}

/// Sets the chosen players' ratings to those in the FIDE list, all or none;
/// returns how many changed. Compared again here, so a preview that is out of
/// date can't write old numbers.
#[tauri::command]
pub async fn apply_fide_rating_updates(
    state: State<'_, AppState>,
    players: Vec<PlayerId>,
) -> Result<u32, ErrorCode> {
    let updates: Vec<_> = compare_with_list(&state)
        .await?
        .updates
        .into_iter()
        .filter(|u| players.contains(&u.player))
        .map(|u| (u.player, u.after))
        .collect();
    state.storage().set_player_ratings(&updates).await?;
    Ok(u32::try_from(updates.len()).unwrap_or(u32::MAX))
}

/// Links players without a FIDE ID to the list entries the arbiter picked (by
/// name): FIDE ID and ratings, plus title, birth year and sex where empty. All or
/// none; returns how many were linked. Checked again here: a pick that is no
/// longer a name match (or a FIDE ID picked twice) is skipped.
#[tauri::command]
pub async fn link_fide_players(
    state: State<'_, AppState>,
    links: Vec<FideLink>,
) -> Result<u32, ErrorCode> {
    let players = state.storage().players().await?;
    let matches = compare_with_list(&state).await?.name_matches;
    let mut used = std::collections::HashSet::new();
    let mut changes = Vec::new();
    for link in links {
        let Some(candidate) = matches
            .iter()
            .find(|m| m.player == link.player)
            .and_then(|m| m.candidates.iter().find(|c| c.fide_id == link.fide_id))
        else {
            continue;
        };
        let Some(player) = players.iter().find(|p| p.id == link.player) else {
            continue;
        };
        if !used.insert(link.fide_id) || changes.iter().any(|(id, _)| *id == link.player) {
            continue;
        }
        changes.push((player.id, player.details.clone().linked_to(candidate)?));
    }
    state.storage().update_players(&changes).await?;
    Ok(u32::try_from(changes.len()).unwrap_or(u32::MAX))
}

/// A player without a FIDE ID and the list entry the arbiter picked for them.
#[derive(Debug, Clone, Copy, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FideLink {
    pub player: PlayerId,
    pub fide_id: u32,
}

async fn compare_with_list(state: &AppState) -> Result<RatingUpdates, ErrorCode> {
    let players = state.storage().players().await?;
    let ids: Vec<u32> = players
        .iter()
        .filter_map(|p| p.details.fide_id().map(|id| id.get()))
        .collect();
    let list = state.storage().fide_list_players(&ids).await?;
    let mut result = rating_updates(&players, &list);
    let by_name = state
        .storage()
        .fide_list_by_keys(&unlinked_name_keys(&players))
        .await?;
    result.name_matches = name_matches(&players, &by_name);
    Ok(result)
}

/// Replaces the FIDE list with the one in `path`: the zip from
/// ratings.fide.com/download, or the TXT inside it. Sends progress as it reads.
#[tauri::command]
pub async fn import_fide_list(
    state: State<'_, AppState>,
    path: String,
    on_progress: Channel<FideImportProgress>,
) -> Result<FideListInfo, ErrorCode> {
    let path = PathBuf::from(path);
    if !has_extension(&path, &["zip", "txt"]) {
        return Err(AppError::NotFideListFile.into());
    }
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let import = state.storage().begin_fide_list_import().await?;
    // Reading and unzipping block, so they run off the async threads; each
    // batch is stored from there.
    let (import, skipped) =
        tauri::async_runtime::spawn_blocking(move || read_list(&path, import, &on_progress))
            .await
            .map_err(|_| ErrorCode::from(AppError::FileNotRead))??;
    Ok(import.finish(&file_name, skipped).await?)
}

/// Reads every player into `import`; returns it with the number of lines skipped.
fn read_list(
    path: &Path,
    mut import: FideListImport,
    on_progress: &Channel<FideImportProgress>,
) -> Result<(FideListImport, u32), ErrorCode> {
    let file = File::open(path).map_err(|_| AppError::FileNotRead)?;
    let skipped = if has_extension(path, &["zip"]) {
        let mut archive = zip::ZipArchive::new(file).map_err(|_| AppError::NotFideList)?;
        let index = (0..archive.len())
            .find(|&i| {
                archive.name_for_index(i).is_some_and(|name| {
                    name.is_ok_and(|name| name.to_ascii_lowercase().ends_with(".txt"))
                })
            })
            .ok_or(AppError::NotFideList)?;
        let entry = archive.by_index(index).map_err(|_| AppError::NotFideList)?;
        let total = entry.size();
        read_lines(entry, total, &mut import, on_progress)?
    } else {
        let total = file.metadata().map_err(|_| AppError::FileNotRead)?.len();
        read_lines(file, total, &mut import, on_progress)?
    };
    Ok((import, skipped))
}

fn read_lines(
    source: impl Read,
    total: u64,
    import: &mut FideListImport,
    on_progress: &Channel<FideImportProgress>,
) -> Result<u32, ErrorCode> {
    let mut reader = BufReader::with_capacity(1 << 20, source);
    let mut line = Vec::new();
    let mut read: u64 = 0;
    let mut next_report: u64 = 0;
    let mut next_line = |line: &mut Vec<u8>| -> Result<u64, ErrorCode> {
        line.clear();
        let n = reader
            .read_until(b'\n', line)
            .map_err(|_| AppError::FileNotRead)?;
        Ok(n as u64)
    };

    let n = next_line(&mut line)?;
    read += n;
    if n == 0 {
        return Err(AppError::NotFideList.into());
    }
    let layout = FideListLayout::from_header(&String::from_utf8_lossy(&line))
        .map_err(|_| AppError::NotFideList)?;

    let mut batch = Vec::with_capacity(BATCH);
    let mut skipped: u32 = 0;
    loop {
        let n = next_line(&mut line)?;
        read += n;
        let more = n > 0;
        if more {
            let text = String::from_utf8_lossy(&line);
            if !text.trim().is_empty() {
                match layout.parse(&text) {
                    Ok(player) => batch.push(player),
                    Err(_) => skipped = skipped.saturating_add(1),
                }
            }
        }
        if batch.len() >= BATCH || (!more && !batch.is_empty()) {
            tauri::async_runtime::block_on(import.add(&batch))?;
            batch.clear();
        }
        if read >= next_report || !more {
            // About every 1%; a closed window just stops listening.
            let _ = on_progress.send(FideImportProgress {
                read: kilobytes(read),
                total: kilobytes(total),
            });
            next_report = read + total / 100;
        }
        if !more {
            return Ok(skipped);
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use std::io::Write;

    use chessforge_storage::Storage;

    use super::*;

    const HEADER: &str = "ID Number      Name                                                         Fed Sex Tit  WTit OTit           FOA SRtng SGm SK RRtng RGm Rk BRtng BGm BK B-day Flag";

    fn list() -> String {
        let line = |id: &str, name: &str, fed: &str, sex: &str, tit: &str, rest: &str| {
            format!(
                "{id:<15}{name:<61}{fed:<4}{sex:<4}{tit:<5}{:<5}{:<15}{rest}",
                "", ""
            )
        };
        [
            HEADER.to_owned(),
            line(
                "99000001",
                "Testaite, Ruta",
                "LTU",
                "F",
                "WIM",
                "    2150  0   20 2100  0   20 0     0   0  1999      ",
            ),
            line(
                "99000002",
                "Testas, Jonas",
                "LTU",
                "M",
                "",
                "    0     0   0  1800  0   40 0     0   0  2010  i   ",
            ),
            "not a player line".to_owned(),
            String::new(),
        ]
        .join("\r\n")
    }

    fn import(path: &Path) -> (FideListInfo, Vec<f64>, Storage) {
        tauri::async_runtime::block_on(async {
            let storage = Storage::in_memory().await.unwrap();
            let progress = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
            let seen = progress.clone();
            let channel = Channel::new(move |body| {
                if let tauri::ipc::InvokeResponseBody::Json(json) = body {
                    let p: serde_json::Value = serde_json::from_str(&json).unwrap();
                    let (read, total) = (p["read"].as_f64().unwrap(), p["total"].as_f64().unwrap());
                    // A tiny test file is under 1 kB: 0 of 0 means done.
                    seen.lock()
                        .unwrap()
                        .push(if total > 0.0 { read / total } else { 1.0 });
                }
                Ok(())
            });
            let import = storage.begin_fide_list_import().await.unwrap();
            let path = path.to_owned();
            let (import, skipped) = tauri::async_runtime::spawn_blocking(move || {
                read_list(&path, import, &channel).map_err(|_| ()).unwrap()
            })
            .await
            .unwrap();
            let info = import.finish("list", skipped).await.unwrap();
            let progress = progress.lock().unwrap().clone();
            (info, progress, storage)
        })
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("chessforge-fide-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join(name)
    }

    #[test]
    fn imports_a_zip_and_a_txt() {
        let txt = temp("players_list_foa.txt");
        std::fs::write(&txt, list()).unwrap();
        let zip_path = temp("players_list.zip");
        let mut zip = zip::ZipWriter::new(File::create(&zip_path).unwrap());
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        zip.start_file("players_list_foa.txt", options).unwrap();
        zip.write_all(list().as_bytes()).unwrap();
        zip.finish().unwrap();

        for path in [&txt, &zip_path] {
            let (info, progress, storage) = import(path);
            assert_eq!((info.players, info.skipped), (2, 1), "{path:?}");
            assert_eq!(progress.last().copied(), Some(1.0));
            let found =
                tauri::async_runtime::block_on(storage.search_fide_list("testa", 20)).unwrap();
            assert_eq!(found.len(), 2);
            assert_eq!(found[0].surname, "Testaite");
            assert_eq!(found[1].rapid_rating, Some(1800));
            assert!(found[1].inactive);
        }
    }

    #[test]
    fn refuses_files_that_arent_a_fide_list() {
        let other = temp("other.txt");
        std::fs::write(&other, "Name;Rating\r\nJonas;1800\r\n").unwrap();
        let empty_zip = temp("empty.zip");
        zip::ZipWriter::new(File::create(&empty_zip).unwrap())
            .finish()
            .unwrap();
        for path in [other, empty_zip, temp("missing.zip")] {
            tauri::async_runtime::block_on(async {
                let storage = Storage::in_memory().await.unwrap();
                let import = storage.begin_fide_list_import().await.unwrap();
                let channel = Channel::new(|_| Ok(()));
                let path2 = path.clone();
                let result = tauri::async_runtime::spawn_blocking(move || {
                    read_list(&path2, import, &channel).map(|_| ())
                })
                .await
                .unwrap();
                assert!(result.is_err(), "{path:?}");
            });
        }
    }

    /// The real list, timed: `FIDE_LIST=/path/players_list.zip cargo test --release
    /// -p chessforge-desktop real_fide_list -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs the real FIDE list"]
    fn real_fide_list() {
        let Ok(path) = std::env::var("FIDE_LIST") else {
            return;
        };
        let started = std::time::Instant::now();
        let (info, progress, storage) = import(Path::new(&path));
        println!(
            "{info:?} in {:?}, {} progress messages",
            started.elapsed(),
            progress.len()
        );
        let started = std::time::Instant::now();
        let found =
            tauri::async_runtime::block_on(storage.search_fide_list("cmilyte", 20)).unwrap();
        println!("search in {:?}: {found:?}", started.elapsed());
    }
}
