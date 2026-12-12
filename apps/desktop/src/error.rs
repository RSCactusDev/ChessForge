use chessforge_storage::StorageError;
use serde::Serialize;

/// Error codes sent to the frontend. Never user-facing text:
/// the frontend translates each code via its `errors.<code>` i18n key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type, thiserror::Error)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    #[error("database error")]
    Database,
    #[error("stored data is invalid")]
    InvalidStoredData,
}

impl From<StorageError> for ErrorCode {
    fn from(err: StorageError) -> Self {
        // The details stay in the log; the frontend only gets the code.
        eprintln!("storage error: {err}");
        match err {
            StorageError::Database(_) | StorageError::Migration(_) => ErrorCode::Database,
            StorageError::InvalidSetting { .. } => ErrorCode::InvalidStoredData,
        }
    }
}
