use std::sync::RwLock;

use chessforge_storage::Storage;

/// State shared by all commands.
pub struct AppState {
    /// The open database; replaced as a whole when data is imported.
    storage: RwLock<Storage>,
    /// The folder the database is in (for exports, imports and safety copies).
    pub data_dir: std::path::PathBuf,
}

impl AppState {
    pub fn new(storage: Storage, data_dir: std::path::PathBuf) -> Self {
        Self {
            storage: RwLock::new(storage),
            data_dir,
        }
    }

    /// The open database (a cheap handle).
    pub fn storage(&self) -> Storage {
        match self.storage.read() {
            Ok(storage) => storage.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    /// Puts a newly opened database in place of the current one.
    pub fn replace_storage(&self, storage: Storage) {
        match self.storage.write() {
            Ok(mut current) => *current = storage,
            Err(poisoned) => *poisoned.into_inner() = storage,
        }
    }
}
