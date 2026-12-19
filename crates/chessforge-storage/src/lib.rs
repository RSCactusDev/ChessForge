//! SQLite storage for ChessForge.
//!
//! Owns the connection pool and migrations, and maps database rows to domain types.

mod backup;
mod codes;
mod error;
mod events;
mod fide_list;
mod marathons;
mod players;
mod rounds;
mod settings;
mod tournaments;

use std::path::Path;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions};

pub use backup::copy_file;
pub use error::StorageError;
pub use fide_list::FideListImport;
pub use tournaments::ChangeContext;

/// Migrations from the workspace's `migrations/` folder, embedded at compile time.
static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

/// Handle to the app database. Cheap to clone.
#[derive(Debug, Clone)]
pub struct Storage {
    pool: SqlitePool,
}

impl Storage {
    /// Opens (creating if needed) the database file at `path` and runs pending migrations.
    pub async fn open(path: &Path) -> Result<Self, StorageError> {
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new().connect_with(options).await?;
        Self::from_pool(pool).await
    }

    /// Opens a fresh in-memory database with all migrations applied. For tests.
    pub async fn in_memory() -> Result<Self, StorageError> {
        let options = SqliteConnectOptions::new()
            .in_memory(true)
            .foreign_keys(true);
        // A single connection that never expires: each in-memory connection is its own database.
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .min_connections(1)
            .idle_timeout(None)
            .max_lifetime(None)
            .connect_with(options)
            .await?;
        Self::from_pool(pool).await
    }

    async fn from_pool(pool: SqlitePool) -> Result<Self, StorageError> {
        align_checksums(&pool).await?;
        MIGRATOR.run(&pool).await?;
        Ok(Self { pool })
    }
}

/// Makes the recorded checksums of applied migrations match this build's.
///
/// A checksum is a hash of the migration file, line endings included, and a
/// Windows checkout can turn them into CRLF. A database made by a macOS or Linux
/// build would then be refused by a Windows build (and the other way round), as
/// if its migrations had been edited. Existing migrations are never edited (see
/// CLAUDE.md), so a known version with another checksum only differs in line
/// endings: record this build's checksum for it.
async fn align_checksums(pool: &SqlitePool) -> Result<(), StorageError> {
    let has_table: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = '_sqlx_migrations')",
    )
    .fetch_one(pool)
    .await?;
    if !has_table {
        return Ok(());
    }
    for migration in MIGRATOR.iter() {
        if migration.migration_type.is_down_migration() {
            continue;
        }
        let checksum: &[u8] = &migration.checksum;
        sqlx::query("UPDATE _sqlx_migrations SET checksum = ? WHERE version = ? AND checksum <> ?")
            .bind(checksum)
            .bind(migration.version)
            .bind(checksum)
            .execute(pool)
            .await?;
    }
    Ok(())
}

#[cfg(test)]
mod checksum_tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[tokio::test]
    async fn a_database_from_another_platform_opens_despite_other_line_endings() {
        let storage = Storage::in_memory().await.unwrap();
        // As if the migrations had been applied by a build with CRLF files.
        sqlx::query("UPDATE _sqlx_migrations SET checksum = x'0d0a'")
            .execute(&storage.pool)
            .await
            .unwrap();
        assert!(MIGRATOR.run(&storage.pool).await.is_err());

        let reopened = Storage::from_pool(storage.pool.clone()).await.unwrap();
        let mismatched: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations WHERE checksum = x'0d0a'")
                .fetch_one(&reopened.pool)
                .await
                .unwrap();
        assert_eq!(mismatched, 0);
    }
}
