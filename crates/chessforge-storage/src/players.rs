//! The shared player database.

use chessforge_domain::{Player, PlayerDetails, PlayerId, PlayerInput};

use crate::codes::{sex_code, sex_from_code, title_code, title_from_code};
use crate::{Storage, StorageError};

/// A row of the `players` table.
struct PlayerRow {
    id: i64,
    surname: String,
    first_name: String,
    fide_id: Option<i64>,
    standard_rating: Option<i64>,
    rapid_rating: Option<i64>,
    blitz_rating: Option<i64>,
    title: Option<String>,
    city: Option<String>,
    club: Option<String>,
    birth_year: Option<i64>,
    sex: Option<String>,
}

impl PlayerRow {
    /// Rebuilds a player, re-checking every field with the domain's rules.
    fn into_player(self) -> Result<Player, StorageError> {
        let id = self.id;
        let invalid = || StorageError::InvalidPlayer { id };
        let small = |n: Option<i64>| n.map(u16::try_from).transpose().map_err(|_| invalid());
        let details = PlayerDetails::new(PlayerInput {
            surname: self.surname,
            first_name: self.first_name,
            fide_id: self
                .fide_id
                .map(u32::try_from)
                .transpose()
                .map_err(|_| invalid())?,
            standard_rating: small(self.standard_rating)?,
            rapid_rating: small(self.rapid_rating)?,
            blitz_rating: small(self.blitz_rating)?,
            title: self
                .title
                .map(|t| title_from_code(&t).ok_or_else(invalid))
                .transpose()?,
            city: self.city,
            club: self.club,
            birth_year: small(self.birth_year)?,
            sex: self
                .sex
                .map(|s| sex_from_code(&s).ok_or_else(invalid))
                .transpose()?,
        })
        .map_err(|_| invalid())?;
        Ok(Player {
            id: PlayerId(id),
            details,
        })
    }
}

/// Turns constraint violations into the errors the frontend understands.
fn write_error(err: sqlx::Error) -> StorageError {
    if let Some(db) = err.as_database_error() {
        if db.is_unique_violation() {
            return StorageError::DuplicateFideId;
        }
        // `ON DELETE RESTRICT` fails with SQLITE_CONSTRAINT_TRIGGER (1811), not the
        // foreign-key code sqlx checks for, so match the message too.
        if db.is_foreign_key_violation() || db.message().contains("FOREIGN KEY constraint failed") {
            return StorageError::PlayerInUse;
        }
    }
    StorageError::Database(err)
}

/// Column values for an insert or update.
struct Columns<'a> {
    surname: &'a str,
    first_name: &'a str,
    fide_id: Option<i64>,
    standard_rating: Option<i64>,
    rapid_rating: Option<i64>,
    blitz_rating: Option<i64>,
    title: Option<&'static str>,
    city: Option<&'a str>,
    club: Option<&'a str>,
    birth_year: Option<i64>,
    sex: Option<&'static str>,
}

impl<'a> Columns<'a> {
    fn of(d: &'a PlayerDetails) -> Self {
        let ratings = d.ratings();
        let rating = |r: Option<chessforge_domain::Rating>| r.map(|r| i64::from(r.get()));
        Columns {
            surname: d.surname(),
            first_name: d.first_name(),
            fide_id: d.fide_id().map(|f| i64::from(f.get())),
            standard_rating: rating(ratings.standard),
            rapid_rating: rating(ratings.rapid),
            blitz_rating: rating(ratings.blitz),
            title: d.title().map(title_code),
            city: d.city(),
            club: d.club(),
            birth_year: d.birth_year().map(i64::from),
            sex: d.sex().map(sex_code),
        }
    }
}

impl Storage {
    /// All players, in no particular order (the UI sorts with Lithuanian collation).
    pub async fn players(&self) -> Result<Vec<Player>, StorageError> {
        sqlx::query_as!(
            PlayerRow,
            r#"
            SELECT id, surname, first_name, fide_id, standard_rating, rapid_rating,
                   blitz_rating, title, city, club, birth_year, sex
            FROM players
            ORDER BY id
            "#
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(PlayerRow::into_player)
        .collect()
    }

    /// One player, or `None` if there is no player with that ID.
    pub async fn player(&self, id: PlayerId) -> Result<Option<Player>, StorageError> {
        load_player(&self.pool, id).await
    }

    /// Adds a player. A FIDE ID another player already has is refused.
    pub async fn create_player(&self, details: &PlayerDetails) -> Result<Player, StorageError> {
        let c = Columns::of(details);
        let id = sqlx::query_scalar!(
            r#"
            INSERT INTO players (surname, first_name, fide_id, standard_rating, rapid_rating,
                                 blitz_rating, title, city, birth_year, sex, club,
                                 created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11,
                    strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
            RETURNING id
            "#,
            c.surname,
            c.first_name,
            c.fide_id,
            c.standard_rating,
            c.rapid_rating,
            c.blitz_rating,
            c.title,
            c.city,
            c.birth_year,
            c.sex,
            c.club,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(write_error)?;
        Ok(Player {
            id: PlayerId(id),
            details: details.clone(),
        })
    }

    /// Replaces a player's details. Draft tournaments follow (their entry is
    /// refreshed in the same transaction); started and finished tournaments keep
    /// their own copy (names can be synced with [`Storage::sync_entry_names`]).
    pub async fn update_player(
        &self,
        id: PlayerId,
        details: &PlayerDetails,
    ) -> Result<Player, StorageError> {
        let mut tx = self.pool.begin().await?;
        let player = update_in(&mut tx, id, details).await?;
        tx.commit().await?;
        Ok(player)
    }

    /// Updates several players' details, all or none (as [`Storage::update_player`]).
    pub async fn update_players(
        &self,
        changes: &[(PlayerId, PlayerDetails)],
    ) -> Result<(), StorageError> {
        let mut tx = self.pool.begin().await?;
        for (id, details) in changes {
            update_in(&mut tx, *id, details).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Deletes a player. Refused while the player is in a tournament (once tournaments
    /// are stored, their entries reference players with `ON DELETE RESTRICT`).
    pub async fn delete_player(&self, id: PlayerId) -> Result<(), StorageError> {
        let deleted = sqlx::query!("DELETE FROM players WHERE id = ?", id.0)
            .execute(&self.pool)
            .await
            .map_err(write_error)?;
        if deleted.rows_affected() == 0 {
            return Err(StorageError::PlayerNotFound);
        }
        Ok(())
    }
}

/// One player, or `None` if there is no player with that ID.
pub(crate) async fn load_player(
    db: impl sqlx::SqliteExecutor<'_>,
    id: PlayerId,
) -> Result<Option<Player>, StorageError> {
    sqlx::query_as!(
        PlayerRow,
        r#"
        SELECT id, surname, first_name, fide_id, standard_rating, rapid_rating,
               blitz_rating, title, city, club, birth_year, sex
        FROM players
        WHERE id = ?
        "#,
        id.0
    )
    .fetch_optional(db)
    .await?
    .map(PlayerRow::into_player)
    .transpose()
}

async fn update_in(
    tx: &mut sqlx::SqliteConnection,
    id: PlayerId,
    details: &PlayerDetails,
) -> Result<Player, StorageError> {
    let c = Columns::of(details);
    let updated = sqlx::query!(
        r#"
        UPDATE players
        SET surname = ?2, first_name = ?3, fide_id = ?4, standard_rating = ?5,
            rapid_rating = ?6, blitz_rating = ?7, title = ?8, city = ?9,
            birth_year = ?10, sex = ?11, club = ?12,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        WHERE id = ?1
        "#,
        id.0,
        c.surname,
        c.first_name,
        c.fide_id,
        c.standard_rating,
        c.rapid_rating,
        c.blitz_rating,
        c.title,
        c.city,
        c.birth_year,
        c.sex,
        c.club,
    )
    .execute(&mut *tx)
    .await
    .map_err(write_error)?;
    if updated.rows_affected() == 0 {
        return Err(StorageError::PlayerNotFound);
    }
    let player = Player {
        id,
        details: details.clone(),
    };
    crate::tournaments::refresh_drafts(tx, &player).await?;
    Ok(player)
}

#[cfg(test)]
mod tests {
    use chessforge_domain::{PlayerInput, Sex, Title};

    use super::*;

    fn details(surname: &str, fide_id: Option<u32>) -> PlayerDetails {
        PlayerDetails::new(PlayerInput {
            surname: surname.into(),
            first_name: "Ąžuolas".into(),
            fide_id,
            standard_rating: Some(2150),
            rapid_rating: None,
            blitz_rating: Some(2080),
            title: Some(Title::FM),
            city: Some("Šiauliai".into()),
            club: Some("Šachmatų klubas „Bokštas“".into()),
            birth_year: Some(2008),
            sex: Some(Sex::Male),
        })
        .unwrap()
    }

    #[tokio::test]
    async fn players_round_trip_unchanged() {
        let storage = Storage::in_memory().await.unwrap();
        let created = storage
            .create_player(&details("Žemaitytė-Čiurlionienė", Some(12_345_678)))
            .await
            .unwrap();
        let read = storage.player(created.id).await.unwrap().unwrap();
        assert_eq!(read, created);
        assert_eq!(read.details.surname(), "Žemaitytė-Čiurlionienė");
        assert_eq!(read.details.city(), Some("Šiauliai"));
        assert_eq!(read.details.club(), Some("Šachmatų klubas „Bokštas“"));
        assert_eq!(read.details.ratings().rapid, None);
        assert_eq!(storage.players().await.unwrap(), [created]);
    }

    #[tokio::test]
    async fn every_title_and_sex_round_trips() {
        let storage = Storage::in_memory().await.unwrap();
        for (i, title) in [
            Title::GM,
            Title::IM,
            Title::FM,
            Title::CM,
            Title::WGM,
            Title::WIM,
            Title::WFM,
            Title::WCM,
        ]
        .into_iter()
        .enumerate()
        {
            let sex = if i % 2 == 0 { Sex::Male } else { Sex::Female };
            let d = PlayerDetails::new(PlayerInput {
                surname: format!("Žaidėjas {i}"),
                first_name: "Ona".into(),
                title: Some(title),
                sex: Some(sex),
                ..Default::default()
            })
            .unwrap();
            let p = storage.create_player(&d).await.unwrap();
            assert_eq!(storage.player(p.id).await.unwrap(), Some(p));
        }
    }

    #[tokio::test]
    async fn fide_ids_are_unique_but_may_be_empty() {
        let storage = Storage::in_memory().await.unwrap();
        storage
            .create_player(&details("Jonaitis", Some(1)))
            .await
            .unwrap();
        let err = storage
            .create_player(&details("Petraitis", Some(1)))
            .await
            .unwrap_err();
        assert!(matches!(err, StorageError::DuplicateFideId), "{err}");

        // Several players without a FIDE ID are fine.
        let a = storage.create_player(&details("A", None)).await.unwrap();
        storage.create_player(&details("B", None)).await.unwrap();

        // Updating to someone else's FIDE ID is refused too.
        let err = storage
            .update_player(a.id, &details("A", Some(1)))
            .await
            .unwrap_err();
        assert!(matches!(err, StorageError::DuplicateFideId), "{err}");
    }

    #[tokio::test]
    async fn update_and_delete() {
        let storage = Storage::in_memory().await.unwrap();
        let p = storage
            .create_player(&details("Jonaitis", None))
            .await
            .unwrap();
        let changed = details("Jonaitienė", Some(42));
        let updated = storage.update_player(p.id, &changed).await.unwrap();
        assert_eq!(updated.details, changed);
        assert_eq!(storage.player(p.id).await.unwrap(), Some(updated));

        storage.delete_player(p.id).await.unwrap();
        assert_eq!(storage.player(p.id).await.unwrap(), None);
        assert!(matches!(
            storage.delete_player(p.id).await,
            Err(StorageError::PlayerNotFound)
        ));
        assert!(matches!(
            storage.update_player(p.id, &changed).await,
            Err(StorageError::PlayerNotFound)
        ));
    }

    #[tokio::test]
    async fn invalid_stored_rows_are_reported() {
        let storage = Storage::in_memory().await.unwrap();
        sqlx::query(
            "INSERT INTO players (surname, first_name, standard_rating, created_at, updated_at)
             VALUES ('X', 'Y', 9999, 'now', 'now')",
        )
        .execute(&storage.pool)
        .await
        .unwrap();
        assert!(matches!(
            storage.players().await,
            Err(StorageError::InvalidPlayer { .. })
        ));
    }
}
