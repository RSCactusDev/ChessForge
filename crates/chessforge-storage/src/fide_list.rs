//! FIDE's rating list: imported as a whole, then searched when adding players.

use chessforge_domain::{FideListInfo, FideListPlayer, PlayerId, Ratings, search_key};
use sqlx::{QueryBuilder, Sqlite, Transaction};

use crate::codes::{sex_code, sex_from_code, title_code, title_from_code};
use crate::{Storage, StorageError};

/// Rows per INSERT: 13 values each stays well under SQLite's variable limit.
const ROWS_PER_INSERT: usize = 500;

/// An import in progress. Everything happens in one transaction: until
/// [`FideListImport::finish`], searches still see the previous list, and an
/// import that fails or is dropped leaves it untouched.
pub struct FideListImport {
    tx: Transaction<'static, Sqlite>,
}

impl Storage {
    /// Starts replacing the FIDE list.
    pub async fn begin_fide_list_import(&self) -> Result<FideListImport, StorageError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query!("DELETE FROM fide_players")
            .execute(&mut *tx)
            .await?;
        // Building the index once at the end is much faster than keeping it
        // up to date row by row.
        sqlx::query("DROP INDEX IF EXISTS fide_players_search")
            .execute(&mut *tx)
            .await?;
        Ok(FideListImport { tx })
    }

    /// The imported list, if any.
    pub async fn fide_list_info(&self) -> Result<Option<FideListInfo>, StorageError> {
        let row = sqlx::query!(
            r#"SELECT file_name, imported_at, players AS "players: u32", skipped AS "skipped: u32"
               FROM fide_list_info WHERE id = 1"#
        )
        .fetch_optional(&self.pool)
        .await?;
        row.map(|r| {
            Ok(FideListInfo {
                file_name: r.file_name,
                imported_at: r
                    .imported_at
                    .parse()
                    .map_err(|_| StorageError::InvalidFideList)?,
                players: r.players,
                skipped: r.skipped,
            })
        })
        .transpose()
    }

    /// Players whose name starts with `query` (surname first, case and accents
    /// ignored), or whose FIDE ID is `query`. "Carlsen Magnus" and "Magnus
    /// Carlsen" both work. At most `limit`, in name order.
    pub async fn search_fide_list(
        &self,
        query: &str,
        limit: u32,
    ) -> Result<Vec<FideListPlayer>, StorageError> {
        let query = query.trim();
        if let Ok(id) = query.parse::<u32>() {
            let rows = sqlx::query_as!(
                Row,
                r#"SELECT fide_id AS "fide_id: u32", surname, first_name, federation, sex, title,
                          standard_rating AS "standard_rating: u16",
                          rapid_rating AS "rapid_rating: u16",
                          blitz_rating AS "blitz_rating: u16",
                          birth_year AS "birth_year: u16", inactive AS "inactive: bool"
                   FROM fide_players WHERE fide_id = ?"#,
                id
            )
            .fetch_all(&self.pool)
            .await?;
            return rows.into_iter().map(Row::into_player).collect();
        }

        let key = search_key(query);
        if key.is_empty() {
            return Ok(Vec::new());
        }
        let mut found = self.search_prefix(&key, limit).await?;
        // Also "first name surname": move the last word to the front.
        if let Some((first, last)) = key.rsplit_once(' ') {
            let mut more = self
                .search_prefix(&format!("{last} {first}"), limit)
                .await?;
            more.retain(|p| !found.iter().any(|f| f.fide_id == p.fide_id));
            found.append(&mut more);
            found.sort_by_cached_key(FideListPlayer::search_key);
            found.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
        }
        Ok(found)
    }

    /// The list's entries for these FIDE IDs (those it has).
    pub async fn fide_list_players(
        &self,
        fide_ids: &[u32],
    ) -> Result<Vec<FideListPlayer>, StorageError> {
        let mut conn = self.pool.acquire().await?;
        let mut found = Vec::new();
        for id in fide_ids {
            let row = sqlx::query_as!(
                Row,
                r#"SELECT fide_id AS "fide_id: u32", surname, first_name, federation, sex, title,
                          standard_rating AS "standard_rating: u16",
                          rapid_rating AS "rapid_rating: u16",
                          blitz_rating AS "blitz_rating: u16",
                          birth_year AS "birth_year: u16", inactive AS "inactive: bool"
                   FROM fide_players WHERE fide_id = ?"#,
                id
            )
            .fetch_optional(&mut *conn)
            .await?;
            if let Some(row) = row {
                found.push(row.into_player()?);
            }
        }
        Ok(found)
    }

    /// The list's entries with these search keys (see `chessforge_domain::search_key`).
    pub async fn fide_list_by_keys(
        &self,
        keys: &[String],
    ) -> Result<Vec<FideListPlayer>, StorageError> {
        let mut conn = self.pool.acquire().await?;
        let mut found = Vec::new();
        for key in keys {
            let rows = sqlx::query_as!(
                Row,
                r#"SELECT fide_id AS "fide_id: u32", surname, first_name, federation, sex, title,
                          standard_rating AS "standard_rating: u16",
                          rapid_rating AS "rapid_rating: u16",
                          blitz_rating AS "blitz_rating: u16",
                          birth_year AS "birth_year: u16", inactive AS "inactive: bool"
                   FROM fide_players WHERE search_key = ? ORDER BY fide_id"#,
                key
            )
            .fetch_all(&mut *conn)
            .await?;
            for row in rows {
                found.push(row.into_player()?);
            }
        }
        Ok(found)
    }

    /// Sets these players' ratings, all or none. Tournaments keep their own
    /// snapshot, so they don't change.
    pub async fn set_player_ratings(
        &self,
        updates: &[(PlayerId, Ratings)],
    ) -> Result<(), StorageError> {
        let mut tx = self.pool.begin().await?;
        for (id, ratings) in updates {
            let rating = |r: Option<chessforge_domain::Rating>| r.map(|r| i64::from(r.get()));
            let (standard, rapid, blitz) = (
                rating(ratings.standard),
                rating(ratings.rapid),
                rating(ratings.blitz),
            );
            let updated = sqlx::query!(
                r#"UPDATE players
                   SET standard_rating = ?2, rapid_rating = ?3, blitz_rating = ?4,
                       updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                   WHERE id = ?1"#,
                id.0,
                standard,
                rapid,
                blitz
            )
            .execute(&mut *tx)
            .await?;
            if updated.rows_affected() == 0 {
                return Err(StorageError::PlayerNotFound);
            }
        }
        tx.commit().await?;
        Ok(())
    }

    async fn search_prefix(
        &self,
        key: &str,
        limit: u32,
    ) -> Result<Vec<FideListPlayer>, StorageError> {
        // Keys are plain ASCII, so every key starting with `key` sorts below
        // `key` followed by the highest character.
        let end = format!("{key}\u{10FFFF}");
        let rows = sqlx::query_as!(
            Row,
            r#"SELECT fide_id AS "fide_id: u32", surname, first_name, federation, sex, title,
                      standard_rating AS "standard_rating: u16",
                      rapid_rating AS "rapid_rating: u16",
                      blitz_rating AS "blitz_rating: u16",
                      birth_year AS "birth_year: u16", inactive AS "inactive: bool"
               FROM fide_players
               WHERE search_key >= ? AND search_key < ?
               ORDER BY search_key, fide_id
               LIMIT ?"#,
            key,
            end,
            limit
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(Row::into_player).collect()
    }
}

impl FideListImport {
    /// Adds a batch of players. A FIDE ID seen twice keeps the later line.
    pub async fn add(&mut self, players: &[FideListPlayer]) -> Result<(), StorageError> {
        for chunk in players.chunks(ROWS_PER_INSERT) {
            let mut insert = QueryBuilder::<Sqlite>::new(
                "INSERT OR REPLACE INTO fide_players (fide_id, surname, first_name, search_key, \
                 federation, sex, title, standard_rating, rapid_rating, blitz_rating, \
                 birth_year, inactive) ",
            );
            insert.push_values(chunk, |mut row, p| {
                row.push_bind(p.fide_id)
                    .push_bind(p.surname.clone())
                    .push_bind(p.first_name.clone())
                    .push_bind(p.search_key())
                    .push_bind(p.federation.clone())
                    .push_bind(p.sex.map(sex_code))
                    .push_bind(p.title.map(title_code))
                    .push_bind(p.standard_rating)
                    .push_bind(p.rapid_rating)
                    .push_bind(p.blitz_rating)
                    .push_bind(p.birth_year)
                    .push_bind(p.inactive);
            });
            insert.build().execute(&mut *self.tx).await?;
        }
        Ok(())
    }

    /// Makes the new list the current one.
    pub async fn finish(
        mut self,
        file_name: &str,
        skipped: u32,
    ) -> Result<FideListInfo, StorageError> {
        sqlx::query("CREATE INDEX fide_players_search ON fide_players (search_key)")
            .execute(&mut *self.tx)
            .await?;
        sqlx::query!(
            r#"INSERT INTO fide_list_info (id, file_name, imported_at, players, skipped)
               VALUES (1, ?, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
                       (SELECT count(*) FROM fide_players), ?)
               ON CONFLICT (id) DO UPDATE SET file_name = excluded.file_name,
                   imported_at = excluded.imported_at, players = excluded.players,
                   skipped = excluded.skipped"#,
            file_name,
            skipped
        )
        .execute(&mut *self.tx)
        .await?;
        let row = sqlx::query!(
            r#"SELECT imported_at, players AS "players: u32" FROM fide_list_info WHERE id = 1"#
        )
        .fetch_one(&mut *self.tx)
        .await?;
        self.tx.commit().await?;
        Ok(FideListInfo {
            file_name: file_name.to_owned(),
            imported_at: row
                .imported_at
                .parse()
                .map_err(|_| StorageError::InvalidFideList)?,
            players: row.players,
            skipped,
        })
    }
}

struct Row {
    fide_id: u32,
    surname: String,
    first_name: String,
    federation: String,
    sex: Option<String>,
    title: Option<String>,
    standard_rating: Option<u16>,
    rapid_rating: Option<u16>,
    blitz_rating: Option<u16>,
    birth_year: Option<u16>,
    inactive: bool,
}

impl Row {
    fn into_player(self) -> Result<FideListPlayer, StorageError> {
        let sex = match self.sex {
            None => None,
            Some(c) => Some(sex_from_code(&c).ok_or(StorageError::InvalidFideList)?),
        };
        let title = match self.title {
            None => None,
            Some(c) => Some(title_from_code(&c).ok_or(StorageError::InvalidFideList)?),
        };
        Ok(FideListPlayer {
            fide_id: self.fide_id,
            surname: self.surname,
            first_name: self.first_name,
            federation: self.federation,
            sex,
            title,
            standard_rating: self.standard_rating,
            rapid_rating: self.rapid_rating,
            blitz_rating: self.blitz_rating,
            birth_year: self.birth_year,
            inactive: self.inactive,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use chessforge_domain::{FideListPlayer, Sex, Title};

    use crate::Storage;

    fn player(fide_id: u32, surname: &str, first_name: &str) -> FideListPlayer {
        FideListPlayer {
            fide_id,
            surname: surname.into(),
            first_name: first_name.into(),
            federation: "LTU".into(),
            sex: Some(Sex::Female),
            title: Some(Title::WIM),
            standard_rating: Some(2150),
            rapid_rating: None,
            blitz_rating: Some(2101),
            birth_year: Some(1999),
            inactive: false,
        }
    }

    async fn import(storage: &Storage, players: &[FideListPlayer]) {
        let mut import = storage.begin_fide_list_import().await.unwrap();
        import.add(players).await.unwrap();
        let info = import.finish("players_list.zip", 2).await.unwrap();
        assert_eq!(info.players, u32::try_from(players.len()).unwrap());
        assert_eq!(info.skipped, 2);
    }

    fn ids(found: &[FideListPlayer]) -> Vec<u32> {
        found.iter().map(|p| p.fide_id).collect()
    }

    #[tokio::test]
    async fn imports_and_searches_by_name_and_fide_id() {
        let storage = Storage::in_memory().await.unwrap();
        assert_eq!(storage.fide_list_info().await.unwrap(), None);
        // More rows than one INSERT holds.
        let mut players: Vec<_> = (0..1200)
            .map(|i| player(90_000_000 + i, &format!("Filler{i:04}"), "Test"))
            .collect();
        players.push(player(1, "Sarke", "Ruta"));
        players.push(player(2, "Sarkis", "Aram"));
        players.push(player(3, "Cruz Arce", "Francisco J."));
        players.push(player(4, "A Test Kumar", ""));
        import(&storage, &players).await;

        let info = storage.fide_list_info().await.unwrap().unwrap();
        assert_eq!(
            (info.file_name.as_str(), info.players),
            ("players_list.zip", 1204)
        );

        let search = |q: &'static str| {
            let storage = storage.clone();
            async move { ids(&storage.search_fide_list(q, 20).await.unwrap()) }
        };
        assert_eq!(search("sark").await, [1, 2]);
        assert_eq!(search("Šarkė").await, [1]);
        assert_eq!(search("SARKE, R").await, [1]);
        assert_eq!(search("Ruta Sarke").await, [1]);
        assert_eq!(search("cruz arce fr").await, [3]);
        assert_eq!(search("Francisco Cruz").await, Vec::<u32>::new());
        assert_eq!(search("a test kumar").await, [4]);
        assert_eq!(search("3").await, [3]);
        assert_eq!(search("").await, Vec::<u32>::new());
        assert_eq!(search("nobody").await, Vec::<u32>::new());
        assert_eq!(
            storage.search_fide_list("filler", 5).await.unwrap().len(),
            5
        );

        let found = storage.search_fide_list("1", 5).await.unwrap();
        assert_eq!(found, [player(1, "Sarke", "Ruta")]);
    }

    #[tokio::test]
    async fn looks_up_entries_and_sets_ratings_all_or_none() {
        use chessforge_domain::{PlayerDetails, PlayerInput, Rating, Ratings};

        let storage = Storage::in_memory().await.unwrap();
        import(
            &storage,
            &[player(1, "Sarke", "Ruta"), player(2, "Sarkis", "Aram")],
        )
        .await;
        let found = storage.fide_list_players(&[2, 7, 1]).await.unwrap();
        assert_eq!(ids(&found), [2, 1]);

        let input = |fide_id| PlayerInput {
            surname: "Test".into(),
            first_name: "Ona".into(),
            fide_id: Some(fide_id),
            standard_rating: Some(1800),
            rapid_rating: None,
            blitz_rating: None,
            title: None,
            city: Some("Klubas".into()),
            club: None,
            birth_year: None,
            sex: None,
        };
        let ona = storage
            .create_player(&PlayerDetails::new(input(1)).unwrap())
            .await
            .unwrap();
        let new = Ratings {
            standard: Some(Rating::new(2150).unwrap()),
            rapid: None,
            blitz: Some(Rating::new(2101).unwrap()),
        };
        storage.set_player_ratings(&[(ona.id, new)]).await.unwrap();
        let saved = storage.player(ona.id).await.unwrap().unwrap();
        assert_eq!(saved.details.ratings(), new);
        assert_eq!(saved.details.city(), Some("Klubas"));

        // An unknown player: nothing is saved, not even the valid first update.
        let other = Ratings::default();
        let result = storage
            .set_player_ratings(&[(ona.id, other), (chessforge_domain::PlayerId(999), other)])
            .await;
        assert!(result.is_err());
        let saved = storage.player(ona.id).await.unwrap().unwrap();
        assert_eq!(saved.details.ratings(), new);
    }

    #[tokio::test]
    async fn players_are_linked_to_entries_found_by_name() {
        use chessforge_domain::{PlayerDetails, PlayerInput, name_matches, unlinked_name_keys};

        let storage = Storage::in_memory().await.unwrap();
        import(
            &storage,
            &[
                player(12881163, "Gulbinas", "Ignas"),
                player(12821160, "Gulbinas", "Taurius"),
                player(3, "Sarke", "Ruta"),
            ],
        )
        .await;
        let gulbinas = storage
            .create_player(
                &PlayerDetails::new(PlayerInput {
                    surname: "Gulbinas".into(),
                    first_name: "Ignas".into(),
                    fide_id: None,
                    standard_rating: None,
                    rapid_rating: None,
                    blitz_rating: None,
                    title: None,
                    city: Some("Skuodas".into()),
                    club: None,
                    birth_year: None,
                    sex: None,
                })
                .unwrap(),
            )
            .await
            .unwrap();
        let players = storage.players().await.unwrap();
        let keys = unlinked_name_keys(&players);
        let list = storage.fide_list_by_keys(&keys).await.unwrap();
        assert_eq!(ids(&list), [12881163]);
        let matches = name_matches(&players, &list);
        assert_eq!(matches.len(), 1);

        let linked = gulbinas
            .details
            .clone()
            .linked_to(&matches[0].candidates[0])
            .unwrap();
        storage
            .update_players(&[(gulbinas.id, linked)])
            .await
            .unwrap();
        let saved = storage.player(gulbinas.id).await.unwrap().unwrap();
        assert_eq!(saved.details.fide_id().map(|id| id.get()), Some(12881163));
        assert_eq!(
            saved.details.ratings().standard.map(|r| r.get()),
            Some(2150)
        );
        assert_eq!(saved.details.city(), Some("Skuodas"));
    }

    #[tokio::test]
    async fn a_new_import_replaces_the_list_and_an_unfinished_one_changes_nothing() {
        let storage = Storage::in_memory().await.unwrap();
        import(&storage, &[player(1, "Sarke", "Ruta")]).await;

        // Dropped before finishing (an error mid-file): the old list stays.
        {
            let mut import = storage.begin_fide_list_import().await.unwrap();
            import.add(&[player(2, "Sarkis", "Aram")]).await.unwrap();
        }
        assert_eq!(
            ids(&storage.search_fide_list("sark", 20).await.unwrap()),
            [1]
        );

        import(&storage, &[player(2, "Sarkis", "Aram")]).await;
        assert_eq!(
            ids(&storage.search_fide_list("sark", 20).await.unwrap()),
            [2]
        );
        assert_eq!(storage.fide_list_info().await.unwrap().unwrap().players, 1);
    }
}
