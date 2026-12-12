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
}
