//! Copies of the whole database, for moving all data to another computer: a
//! consistent copy while the app runs, what a copy holds, and whether this
//! version of the app can open it.

use std::path::Path;

use chessforge_domain::DataSummary;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Connection, SqliteConnection};

use crate::{MIGRATOR, Storage, StorageError};

impl Storage {
    /// Writes a consistent copy of the whole database to `path` (which must not
    /// exist), without the FIDE list unless `include_fide_list`. Returns what
    /// the copy holds.
    pub async fn copy_to(
        &self,
        path: &Path,
        include_fide_list: bool,
    ) -> Result<DataSummary, StorageError> {
        let target = path.to_string_lossy().into_owned();
        sqlx::query("VACUUM INTO ?")
            .bind(&target)
            .execute(&self.pool)
            .await?;
        let mut copy =
            SqliteConnection::connect_with(&SqliteConnectOptions::new().filename(path)).await?;
        if !include_fide_list {
            sqlx::query("DELETE FROM fide_players")
                .execute(&mut copy)
                .await?;
            sqlx::query("DELETE FROM fide_list_info")
                .execute(&mut copy)
                .await?;
            sqlx::query("VACUUM").execute(&mut copy).await?;
        }
        let summary = summary_of(&mut copy).await?;
        copy.close().await?;
        Ok(summary)
    }

    /// What this database holds.
    pub async fn summary(&self) -> Result<DataSummary, StorageError> {
        let mut conn = self.pool.acquire().await?;
        summary_of(&mut conn).await
    }

    /// Checks that `path` is a ChessForge database this version can open (an
    /// older one is upgraded when opened), and says what it holds. Opened read-only.
    pub async fn inspect(path: &Path) -> Result<DataSummary, StorageError> {
        let options = SqliteConnectOptions::new().filename(path).read_only(true);
        let mut conn = SqliteConnection::connect_with(&options)
            .await
            .map_err(|_| StorageError::NotChessForgeData)?;
        // SQLite reads the file on first use: a file that isn't a database fails here.
        let result = match check_and_summarize(&mut conn).await {
            Err(StorageError::Database(_)) => Err(StorageError::NotChessForgeData),
            other => other,
        };
        let _ = conn.close().await;
        result
    }

    /// Closes the database (before its file is replaced).
    pub async fn close(&self) {
        self.pool.close().await;
    }
}

/// Opens `path` without running migrations, copies it consistently to `backup`
/// and closes it. For the safety copy made at startup before an import.
pub async fn copy_file(path: &Path, backup: &Path) -> Result<(), StorageError> {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(SqliteConnectOptions::new().filename(path))
        .await?;
    sqlx::query("VACUUM INTO ?")
        .bind(backup.to_string_lossy().into_owned())
        .execute(&pool)
        .await?;
    pool.close().await;
    Ok(())
}

async fn check_and_summarize(conn: &mut SqliteConnection) -> Result<DataSummary, StorageError> {
    if !table_exists(conn, "_sqlx_migrations").await? || !table_exists(conn, "tournaments").await? {
        return Err(StorageError::NotChessForgeData);
    }
    let applied: Vec<i64> = sqlx::query_scalar("SELECT version FROM _sqlx_migrations")
        .fetch_all(&mut *conn)
        .await?;
    let known: Vec<i64> = MIGRATOR.iter().map(|m| m.version).collect();
    if applied.iter().any(|v| !known.contains(v)) {
        return Err(StorageError::DataFromNewerVersion);
    }
    summary_of(conn).await
}

async fn summary_of(conn: &mut SqliteConnection) -> Result<DataSummary, StorageError> {
    let fide_list_file = if table_exists(conn, "fide_list_info").await? {
        sqlx::query_scalar("SELECT file_name FROM fide_list_info LIMIT 1")
            .fetch_optional(&mut *conn)
            .await?
    } else {
        None
    };
    Ok(DataSummary {
        tournaments: count(conn, "tournaments").await?,
        players: count(conn, "players").await?,
        marathons: count(conn, "marathons").await?,
        fide_players: count(conn, "fide_players").await?,
        fide_list_file,
    })
}

async fn table_exists(conn: &mut SqliteConnection, table: &str) -> Result<bool, StorageError> {
    let found: Option<i64> =
        sqlx::query_scalar("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?")
            .bind(table)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(found.is_some())
}

/// Rows in one of the counted tables, 0 if an older copy lacks it.
async fn count(conn: &mut SqliteConnection, table: &str) -> Result<u32, StorageError> {
    if !table_exists(conn, table).await? {
        return Ok(0);
    }
    let sql = match table {
        "tournaments" => "SELECT COUNT(*) FROM tournaments",
        "players" => "SELECT COUNT(*) FROM players",
        "marathons" => "SELECT COUNT(*) FROM marathons",
        "fide_players" => "SELECT COUNT(*) FROM fide_players",
        _ => return Ok(0),
    };
    let n: i64 = sqlx::query_scalar(sql).fetch_one(&mut *conn).await?;
    Ok(u32::try_from(n).unwrap_or(u32::MAX))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use std::path::PathBuf;

    use chessforge_domain::{FideListPlayer, PlayerDetails, PlayerInput};

    use super::*;
    use crate::tournaments::tests::settings;

    /// A fresh, empty folder for this test's files.
    fn folder(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("chessforge-backup-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    async fn filled(dir: &Path) -> Storage {
        let storage = Storage::open(&dir.join("chessforge.db")).await.unwrap();
        storage
            .create_player(
                &PlayerDetails::new(PlayerInput {
                    surname: "Gulbinas".into(),
                    first_name: "Ignas".into(),
                    ..Default::default()
                })
                .unwrap(),
            )
            .await
            .unwrap();
        storage
            .create_tournament(&settings("Kalėdinis turnyras"))
            .await
            .unwrap();
        let mut import = storage.begin_fide_list_import().await.unwrap();
        import
            .add(&[FideListPlayer {
                fide_id: 12881163,
                surname: "Gulbinas".into(),
                first_name: "Ignas".into(),
                federation: "LTU".into(),
                sex: None,
                title: None,
                standard_rating: None,
                rapid_rating: Some(1747),
                blitz_rating: None,
                birth_year: Some(1998),
                inactive: false,
            }])
            .await
            .unwrap();
        import.finish("players_list.zip", 0).await.unwrap();
        storage
    }

    #[tokio::test]
    async fn a_copy_holds_everything_and_opens_on_another_computer() {
        let dir = folder("copy");
        let storage = filled(&dir).await;
        let expected = DataSummary {
            tournaments: 1,
            players: 1,
            marathons: 0,
            fide_players: 1,
            fide_list_file: Some("players_list.zip".into()),
        };
        assert_eq!(storage.summary().await.unwrap(), expected);

        let full = dir.join("full.db");
        assert_eq!(storage.copy_to(&full, true).await.unwrap(), expected);
        assert_eq!(Storage::inspect(&full).await.unwrap(), expected);
        let opened = Storage::open(&full).await.unwrap();
        let tournaments = opened.all_tournaments().await.unwrap();
        assert_eq!(tournaments[0].settings().name(), "Kalėdinis turnyras");
        assert_eq!(
            opened.search_fide_list("gulbinas", 5).await.unwrap().len(),
            1
        );
        opened.close().await;

        let small = dir.join("small.db");
        let without = storage.copy_to(&small, false).await.unwrap();
        assert_eq!((without.fide_players, without.fide_list_file), (0, None));
        assert_eq!(without.players, 1);
        // The running database still has its list.
        assert_eq!(storage.summary().await.unwrap().fide_players, 1);
        storage.close().await;
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn other_files_and_newer_versions_are_refused() {
        let dir = folder("refuse");
        let text = dir.join("notes.db");
        std::fs::write(&text, "not a database").unwrap();
        assert!(matches!(
            Storage::inspect(&text).await,
            Err(StorageError::NotChessForgeData)
        ));

        let storage = filled(&dir).await;
        let newer = dir.join("newer.db");
        storage.copy_to(&newer, false).await.unwrap();
        storage.close().await;
        let mut conn =
            SqliteConnection::connect_with(&SqliteConnectOptions::new().filename(&newer))
                .await
                .unwrap();
        sqlx::query(
            "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
             VALUES (99991231235959, 'from the future', 1, x'00', 0)",
        )
        .execute(&mut conn)
        .await
        .unwrap();
        conn.close().await.unwrap();
        assert!(matches!(
            Storage::inspect(&newer).await,
            Err(StorageError::DataFromNewerVersion)
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
