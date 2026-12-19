//! TRF (FIDE Tournament Report File) export.

use chessforge_domain::TournamentId;
use tauri::State;

use crate::commands::print::{has_extension, write_file};
use crate::error::{AppError, ErrorCode};
use crate::state::AppState;

/// Writes the tournament's TRF file (closed rounds only) to the path the arbiter
/// chose in the save dialog. Only `.trf` and `.txt` paths are accepted.
#[tauri::command]
pub async fn export_trf(
    state: State<'_, AppState>,
    id: TournamentId,
    path: String,
) -> Result<(), ErrorCode> {
    let path = std::path::PathBuf::from(path);
    if !is_trf_path(&path) {
        return Err(AppError::NotTrfFile.into());
    }
    let t = state.storage().tournament(id).await?;
    let trf = chessforge_trf::export(&t)?;
    write_file(path, trf.to_string().into_bytes()).await
}

fn is_trf_path(path: &std::path::Path) -> bool {
    has_extension(path, &["trf", "txt"])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_absolute_trf_or_txt_paths_are_accepted() {
        assert!(is_trf_path(std::path::Path::new("/Users/a/Turnyras.trf")));
        assert!(is_trf_path(std::path::Path::new("/Users/a/Turnyras.TXT")));
        assert!(!is_trf_path(std::path::Path::new("Turnyras.trf")));
        assert!(!is_trf_path(std::path::Path::new("/Users/a/Turnyras.pdf")));
        assert!(!is_trf_path(std::path::Path::new("/Users/a/.zshrc")));
    }
}
