/// Errors from the storage layer.
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("migration failed: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),

    /// A stored value couldn't be read back as its expected type.
    #[error("invalid value for setting {key:?}: {value:?}")]
    InvalidSetting { key: &'static str, value: String },

    /// A stored player doesn't pass the domain's checks.
    #[error("stored player {id} is invalid")]
    InvalidPlayer { id: i64 },

    #[error("another player already has this FIDE ID")]
    DuplicateFideId,

    #[error("player not found")]
    PlayerNotFound,

    #[error("the player is in a tournament")]
    PlayerInUse,

    /// A stored tournament doesn't pass the domain's checks.
    #[error("stored tournament {id} is invalid")]
    InvalidTournament { id: i64 },

    #[error("tournament not found")]
    TournamentNotFound,

    #[error("marathon not found")]
    MarathonNotFound,

    #[error("tournament with groups not found")]
    EventNotFound,

    #[error("a tournament is already in a tournament with groups")]
    TournamentInEvent,

    /// The groups were changed meanwhile (e.g. one was deleted in another window).
    #[error("the groups have changed")]
    EventGroupsChanged,

    /// A stored marathon doesn't pass the domain's checks.
    #[error("stored marathon {id} is invalid")]
    InvalidMarathon { id: i64 },

    /// The stored FIDE list has a value that can't be read back.
    #[error("stored FIDE list is invalid")]
    InvalidFideList,

    /// The file isn't a ChessForge database (or export).
    #[error("not ChessForge data")]
    NotChessForgeData,

    /// The data comes from a newer version of the app.
    #[error("the data comes from a newer version of ChessForge")]
    DataFromNewerVersion,
}
