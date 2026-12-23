//! Data for the print views. Language-neutral: the frontend prints it in the chosen language.

use chessforge_domain::{CategoryFilter, TournamentId};
use chessforge_reports::{
    ColorsSheet, CrosstableSheet, PairingsSheet, PlayerListSheet, ResultSlips, StandingsSheet,
};
use tauri::State;

use crate::error::{AppError, ErrorCode};
use crate::state::AppState;

#[tauri::command]
pub async fn print_pairings(
    state: State<'_, AppState>,
    id: TournamentId,
    round: u16,
) -> Result<PairingsSheet, ErrorCode> {
    let t = state.storage().tournament(id).await?;
    Ok(chessforge_reports::pairings(&t, round)?)
}

/// Every published or closed round's pairings; `up_to`: only up to that round.
#[tauri::command]
pub async fn print_all_pairings(
    state: State<'_, AppState>,
    id: TournamentId,
    up_to: Option<u16>,
) -> Result<Vec<PairingsSheet>, ErrorCode> {
    let t = state.storage().tournament(id).await?;
    Ok(chessforge_reports::all_pairings(&t, up_to)?)
}

#[tauri::command]
pub async fn print_result_slips(
    state: State<'_, AppState>,
    id: TournamentId,
    round: u16,
) -> Result<ResultSlips, ErrorCode> {
    let t = state.storage().tournament(id).await?;
    Ok(chessforge_reports::result_slips(&t, round)?)
}

#[tauri::command]
pub async fn print_player_list(
    state: State<'_, AppState>,
    id: TournamentId,
) -> Result<PlayerListSheet, ErrorCode> {
    let t = state.storage().tournament(id).await?;
    Ok(chessforge_reports::player_list(&t))
}

#[tauri::command]
pub async fn print_colors(
    state: State<'_, AppState>,
    id: TournamentId,
) -> Result<ColorsSheet, ErrorCode> {
    let t = state.storage().tournament(id).await?;
    Ok(chessforge_reports::colors(&t)?)
}

/// `after_round`: `null` = after the last closed round. `category`: only those players.
#[tauri::command]
pub async fn print_standings(
    state: State<'_, AppState>,
    id: TournamentId,
    after_round: Option<u16>,
    category: Option<CategoryFilter>,
) -> Result<StandingsSheet, ErrorCode> {
    let t = state.storage().tournament(id).await?;
    Ok(chessforge_reports::standings(&t, after_round, category)?)
}

/// `after_round`: `null` = after the last closed round.
#[tauri::command]
pub async fn print_crosstable(
    state: State<'_, AppState>,
    id: TournamentId,
    after_round: Option<u16>,
) -> Result<CrosstableSheet, ErrorCode> {
    let t = state.storage().tournament(id).await?;
    Ok(chessforge_reports::crosstable(&t, after_round)?)
}

/// Writes a PDF made by the frontend to the path the arbiter chose in the save
/// dialog. Only `.pdf` paths are accepted.
#[tauri::command]
pub async fn save_pdf(path: String, bytes: Vec<u8>) -> Result<(), ErrorCode> {
    let path = std::path::PathBuf::from(path);
    if !is_pdf_path(&path) || !bytes.starts_with(b"%PDF") {
        return Err(AppError::NotPdfFile.into());
    }
    write_file(path, bytes).await
}

fn is_pdf_path(path: &std::path::Path) -> bool {
    has_extension(path, &["pdf"])
}

/// An absolute path ending in one of `extensions` (any letter case).
pub(crate) fn has_extension(path: &std::path::Path, extensions: &[&str]) -> bool {
    path.is_absolute()
        && path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| extensions.iter().any(|e| ext.eq_ignore_ascii_case(e)))
}

/// Writes a file off the async runtime's threads.
pub(crate) async fn write_file(path: std::path::PathBuf, bytes: Vec<u8>) -> Result<(), ErrorCode> {
    tauri::async_runtime::spawn_blocking(move || std::fs::write(&path, bytes))
        .await
        .ok()
        .and_then(Result::ok)
        .ok_or_else(|| AppError::FileNotSaved.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_absolute_pdf_paths_are_accepted() {
        assert!(is_pdf_path(std::path::Path::new("/Users/a/Turnyras.pdf")));
        assert!(is_pdf_path(std::path::Path::new("/Users/a/Turnyras.PDF")));
        assert!(!is_pdf_path(std::path::Path::new("Turnyras.pdf")));
        assert!(!is_pdf_path(std::path::Path::new("/Users/a/.zshrc")));
        assert!(!is_pdf_path(std::path::Path::new("/Users/a/notes.txt")));
    }

    #[test]
    fn refuses_other_files_and_writes_pdfs() {
        tauri::async_runtime::block_on(refuses_other_files_and_writes_pdfs_async());
    }

    async fn refuses_other_files_and_writes_pdfs_async() {
        let dir = std::env::temp_dir().join(format!("chessforge-pdf-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let txt = dir.join("a.txt").to_string_lossy().into_owned();
        assert!(save_pdf(txt, b"%PDF-1.7".to_vec()).await.is_err());
        let pdf = dir.join("a.pdf");
        let not_pdf = save_pdf(pdf.to_string_lossy().into_owned(), b"hello".to_vec()).await;
        assert!(not_pdf.is_err());
        save_pdf(pdf.to_string_lossy().into_owned(), b"%PDF-1.7 x".to_vec())
            .await
            .unwrap();
        assert_eq!(std::fs::read(&pdf).unwrap(), b"%PDF-1.7 x");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
