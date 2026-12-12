use chessforge_storage::Storage;

/// State shared by all commands.
pub struct AppState {
    pub storage: Storage,
}
