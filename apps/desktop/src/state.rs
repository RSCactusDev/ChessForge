use chessforge_storage::Storage;

/// State shared by all commands.
pub struct AppState {
    pub storage: Storage,
    /// The folder the database is in (for exports, imports and safety copies).
    pub data_dir: std::path::PathBuf,
}
