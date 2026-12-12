use chessforge_domain::PlayerError;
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

    // Players
    #[error("surname is empty")]
    SurnameEmpty,
    #[error("first name is empty")]
    FirstNameEmpty,
    #[error("text is too long")]
    TextTooLong,
    #[error("invalid FIDE ID")]
    InvalidFideId,
    #[error("invalid rating")]
    InvalidRating,
    #[error("invalid birth year")]
    InvalidBirthYear,
    #[error("another player already has this FIDE ID")]
    DuplicateFideId,
    #[error("player not found")]
    PlayerNotFound,
    #[error("the player is in a tournament")]
    PlayerInUse,
}

impl From<StorageError> for ErrorCode {
    fn from(err: StorageError) -> Self {
        match err {
            StorageError::DuplicateFideId => ErrorCode::DuplicateFideId,
            StorageError::PlayerNotFound => ErrorCode::PlayerNotFound,
            StorageError::PlayerInUse => ErrorCode::PlayerInUse,
            StorageError::Database(_) | StorageError::Migration(_) => {
                // The details stay in the log; the frontend only gets the code.
                eprintln!("storage error: {err}");
                ErrorCode::Database
            }
            StorageError::InvalidSetting { .. } | StorageError::InvalidPlayer { .. } => {
                eprintln!("storage error: {err}");
                ErrorCode::InvalidStoredData
            }
        }
    }
}

impl From<PlayerError> for ErrorCode {
    fn from(err: PlayerError) -> Self {
        match err {
            PlayerError::SurnameEmpty => ErrorCode::SurnameEmpty,
            PlayerError::FirstNameEmpty => ErrorCode::FirstNameEmpty,
            PlayerError::TextTooLong => ErrorCode::TextTooLong,
            PlayerError::InvalidFideId => ErrorCode::InvalidFideId,
            PlayerError::InvalidRating => ErrorCode::InvalidRating,
            PlayerError::InvalidBirthYear => ErrorCode::InvalidBirthYear,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_serialize_as_camel_case() {
        let json = serde_json::to_string(&ErrorCode::DuplicateFideId).unwrap();
        assert_eq!(json, r#""duplicateFideId""#);
    }

    #[test]
    fn storage_and_player_errors_map_to_codes() {
        assert_eq!(
            ErrorCode::from(StorageError::DuplicateFideId),
            ErrorCode::DuplicateFideId
        );
        assert_eq!(
            ErrorCode::from(StorageError::InvalidPlayer { id: 1 }),
            ErrorCode::InvalidStoredData
        );
        assert_eq!(
            ErrorCode::from(PlayerError::SurnameEmpty),
            ErrorCode::SurnameEmpty
        );
    }
}
