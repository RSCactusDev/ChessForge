use chessforge_domain::{
    EventError, InvalidKFactor, MarathonError, PlayerError, SettingsError, TournamentError,
};
use chessforge_storage::StorageError;
use serde::Serialize;

/// Error codes sent to the frontend. Never user-facing text: the frontend translates
/// each code via its `errors.<code>` i18n key. Serialized as the bare code string
/// (e.g. `"notDraft"`), whichever group it comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type, thiserror::Error)]
#[serde(untagged)]
pub enum ErrorCode {
    #[error(transparent)]
    App(AppError),
    #[error(transparent)]
    Player(PlayerError),
    #[error(transparent)]
    Settings(SettingsError),
    #[error(transparent)]
    Tournament(TournamentError),
    #[error(transparent)]
    Marathon(MarathonError),
    #[error(transparent)]
    Event(EventError),
}

/// Errors from the app itself and storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type, thiserror::Error)]
#[serde(rename_all = "camelCase")]
pub enum AppError {
    #[error("database error")]
    Database,
    #[error("stored data is invalid")]
    InvalidStoredData,
    #[error("another player already has this FIDE ID")]
    DuplicateFideId,
    #[error("player not found")]
    PlayerNotFound,
    #[error("the player is in a tournament")]
    PlayerInUse,
    #[error("tournament not found")]
    TournamentNotFound,
    #[error("marathon not found")]
    MarathonNotFound,
    #[error("tournament with groups not found")]
    EventNotFound,
    #[error("the groups have changed")]
    EventChanged,
    #[error("K-factor must be 1 to 40")]
    InvalidKFactor,
    #[error("only .pdf files can be saved")]
    NotPdfFile,
    #[error("only .trf or .txt files can be saved")]
    NotTrfFile,
    #[error("the file could not be saved")]
    FileNotSaved,
    #[error("not a ChessForge data file")]
    NotDataFile,
    #[error("the data comes from a newer version of ChessForge")]
    DataFromNewerVersion,
    /// The database file couldn't be replaced (another program still holds it).
    #[error("the data file is in use")]
    DataInUse,
    #[error("the pairing program can't be found")]
    PairingProgramMissing,
    #[error("the pairing program failed")]
    PairingProgramFailed,
    #[error("no valid pairing exists for this round")]
    NoValidPairing,
    #[error("only .zip or .txt files can be imported")]
    NotFideListFile,
    #[error("the file could not be read")]
    FileNotRead,
    #[error("the file is not a FIDE rating list")]
    NotFideList,
}

impl From<InvalidKFactor> for ErrorCode {
    fn from(_: InvalidKFactor) -> Self {
        ErrorCode::App(AppError::InvalidKFactor)
    }
}

impl From<StorageError> for ErrorCode {
    fn from(err: StorageError) -> Self {
        ErrorCode::App(match err {
            StorageError::DuplicateFideId => AppError::DuplicateFideId,
            StorageError::PlayerNotFound => AppError::PlayerNotFound,
            StorageError::PlayerInUse => AppError::PlayerInUse,
            StorageError::TournamentNotFound => AppError::TournamentNotFound,
            StorageError::MarathonNotFound => AppError::MarathonNotFound,
            StorageError::EventNotFound => AppError::EventNotFound,
            StorageError::EventGroupsChanged => AppError::EventChanged,
            StorageError::TournamentInEvent => return ErrorCode::Event(EventError::AlreadyInEvent),
            StorageError::NotChessForgeData => AppError::NotDataFile,
            StorageError::DataFromNewerVersion => AppError::DataFromNewerVersion,
            StorageError::Database(_) | StorageError::Migration(_) => {
                // The details stay in the log; the frontend only gets the code.
                eprintln!("storage error: {err}");
                AppError::Database
            }
            StorageError::InvalidSetting { .. }
            | StorageError::InvalidPlayer { .. }
            | StorageError::InvalidTournament { .. }
            | StorageError::InvalidMarathon { .. }
            | StorageError::InvalidFideList => {
                eprintln!("storage error: {err}");
                AppError::InvalidStoredData
            }
        })
    }
}

impl From<chessforge_trf::ExportError> for ErrorCode {
    fn from(err: chessforge_trf::ExportError) -> Self {
        match err {
            chessforge_trf::ExportError::NotStarted => {
                ErrorCode::Tournament(TournamentError::NotStarted)
            }
            // Every player of a started tournament has a start number.
            chessforge_trf::ExportError::MissingStartNumber => {
                ErrorCode::App(AppError::InvalidStoredData)
            }
            chessforge_trf::ExportError::NotNextRound => {
                ErrorCode::Tournament(TournamentError::PreviousRoundNotClosed)
            }
        }
    }
}

impl From<chessforge_pairing::PairingError> for ErrorCode {
    fn from(err: chessforge_pairing::PairingError) -> Self {
        use chessforge_pairing::PairingError as E;
        match err {
            E::TooFewPlayers => TournamentError::TooFewPlayers.into(),
            E::InvalidStartNumbers => TournamentError::InconsistentStartNumbers.into(),
            E::RoundOutOfRange { .. } => TournamentError::AllRoundsPaired.into(),
            E::NoValidPairing => AppError::NoValidPairing.into(),
            E::PairingProgramMissing => AppError::PairingProgramMissing.into(),
            // Our own TRF or the program's output is wrong: a bug, not the arbiter's
            // doing. The details stay in the log.
            E::MissingTournamentFile | E::InvalidTournamentFile | E::InvalidPairingOutput => {
                eprintln!("pairing error: {err}");
                AppError::PairingProgramFailed.into()
            }
            E::PairingProgramFailed => AppError::PairingProgramFailed.into(),
        }
    }
}

impl From<AppError> for ErrorCode {
    fn from(err: AppError) -> Self {
        ErrorCode::App(err)
    }
}

impl From<PlayerError> for ErrorCode {
    fn from(err: PlayerError) -> Self {
        ErrorCode::Player(err)
    }
}

impl From<SettingsError> for ErrorCode {
    fn from(err: SettingsError) -> Self {
        ErrorCode::Settings(err)
    }
}

impl From<EventError> for ErrorCode {
    fn from(err: EventError) -> Self {
        ErrorCode::Event(err)
    }
}

impl From<MarathonError> for ErrorCode {
    fn from(err: MarathonError) -> Self {
        ErrorCode::Marathon(err)
    }
}

impl From<TournamentError> for ErrorCode {
    fn from(err: TournamentError) -> Self {
        ErrorCode::Tournament(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_serialize_as_bare_camel_case_strings() {
        let json = |e: ErrorCode| serde_json::to_string(&e).unwrap();
        assert_eq!(
            json(AppError::DuplicateFideId.into()),
            r#""duplicateFideId""#
        );
        assert_eq!(json(PlayerError::SurnameEmpty.into()), r#""surnameEmpty""#);
        assert_eq!(
            json(SettingsError::EndBeforeStart.into()),
            r#""endBeforeStart""#
        );
        assert_eq!(json(TournamentError::NotDraft.into()), r#""notDraft""#);
        assert_eq!(json(InvalidKFactor.into()), r#""invalidKFactor""#);
    }

    #[test]
    fn storage_errors_map_to_codes() {
        assert_eq!(
            ErrorCode::from(StorageError::PlayerInUse),
            ErrorCode::App(AppError::PlayerInUse)
        );
        assert_eq!(
            ErrorCode::from(StorageError::InvalidTournament { id: 1 }),
            ErrorCode::App(AppError::InvalidStoredData)
        );
    }
}
