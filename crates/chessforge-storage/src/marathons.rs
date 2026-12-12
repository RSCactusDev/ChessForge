//! Marathons and their stages (spec §7a).

use chessforge_domain::{
    Marathon, MarathonId, MarathonInput, MarathonScoring, MarathonSettings, TournamentId,
};
use sqlx::SqliteConnection;

use crate::{Storage, StorageError};

fn scoring_code(scoring: MarathonScoring) -> &'static str {
    match scoring {
        MarathonScoring::Points => "points",
        MarathonScoring::PlacePoints => "placePoints",
    }
}

fn scoring_from_code(code: &str) -> Option<MarathonScoring> {
    match code {
        "points" => Some(MarathonScoring::Points),
        "placePoints" => Some(MarathonScoring::PlacePoints),
        _ => None,
    }
}

async fn load(conn: &mut SqliteConnection, id: MarathonId) -> Result<Marathon, StorageError> {
    let row = sqlx::query!("SELECT name, scoring FROM marathons WHERE id = ?", id.0)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(StorageError::MarathonNotFound)?;
    let invalid = || StorageError::InvalidMarathon { id: id.0 };
    let place_points = sqlx::query_scalar!(
        r#"SELECT points AS "points: u16" FROM marathon_place_points
           WHERE marathon_id = ? ORDER BY place"#,
        id.0
    )
    .fetch_all(&mut *conn)
    .await?;
    let stages = sqlx::query_scalar!(
        r#"SELECT tournament_id AS "id: i64" FROM marathon_tournaments
           WHERE marathon_id = ? ORDER BY position"#,
        id.0
    )
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .map(TournamentId)
    .collect();
    let settings = MarathonSettings::new(MarathonInput {
        name: row.name,
        scoring: scoring_from_code(&row.scoring).ok_or_else(invalid)?,
        place_points,
    })
    .map_err(|_| invalid())?;
    Ok(Marathon {
        id,
        settings,
        stages,
    })
}

async fn save_settings(
    conn: &mut SqliteConnection,
    id: MarathonId,
    settings: &MarathonSettings,
) -> Result<(), StorageError> {
    let name = settings.name();
    let scoring = scoring_code(settings.scoring());
    sqlx::query!(
        "UPDATE marathons SET name = ?2, scoring = ?3 WHERE id = ?1",
        id.0,
        name,
        scoring
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!(
        "DELETE FROM marathon_place_points WHERE marathon_id = ?",
        id.0
    )
    .execute(&mut *conn)
    .await?;
    for (place, points) in (1i64..).zip(settings.place_points()) {
        sqlx::query!(
            "INSERT INTO marathon_place_points (marathon_id, place, points) VALUES (?, ?, ?)",
            id.0,
            place,
            points
        )
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

impl Storage {
    /// All marathons, newest first.
    pub async fn marathons(&self) -> Result<Vec<Marathon>, StorageError> {
        let mut conn = self.pool.acquire().await?;
        let ids = sqlx::query_scalar!(r#"SELECT id AS "id: i64" FROM marathons ORDER BY id DESC"#)
            .fetch_all(&mut *conn)
            .await?;
        let mut marathons = Vec::with_capacity(ids.len());
        for id in ids {
            marathons.push(load(&mut conn, MarathonId(id)).await?);
        }
        Ok(marathons)
    }

    pub async fn marathon(&self, id: MarathonId) -> Result<Marathon, StorageError> {
        let mut conn = self.pool.acquire().await?;
        load(&mut conn, id).await
    }

    /// Creates a marathon with no stages.
    pub async fn create_marathon(
        &self,
        settings: &MarathonSettings,
    ) -> Result<Marathon, StorageError> {
        let mut tx = self.pool.begin().await?;
        let name = settings.name();
        let scoring = scoring_code(settings.scoring());
        let id = sqlx::query_scalar!(
            r#"INSERT INTO marathons (name, scoring, created_at)
               VALUES (?, ?, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
               RETURNING id AS "id: i64""#,
            name,
            scoring
        )
        .fetch_one(&mut *tx)
        .await?;
        let id = MarathonId(id);
        save_settings(&mut tx, id, settings).await?;
        let marathon = load(&mut tx, id).await?;
        tx.commit().await?;
        Ok(marathon)
    }

    pub async fn update_marathon(
        &self,
        id: MarathonId,
        settings: &MarathonSettings,
    ) -> Result<Marathon, StorageError> {
        let mut tx = self.pool.begin().await?;
        load(&mut tx, id).await?;
        save_settings(&mut tx, id, settings).await?;
        let marathon = load(&mut tx, id).await?;
        tx.commit().await?;
        Ok(marathon)
    }

    /// Deletes the marathon; its tournaments stay.
    pub async fn delete_marathon(&self, id: MarathonId) -> Result<(), StorageError> {
        let deleted = sqlx::query!("DELETE FROM marathons WHERE id = ?", id.0)
            .execute(&self.pool)
            .await?;
        if deleted.rows_affected() == 0 {
            return Err(StorageError::MarathonNotFound);
        }
        Ok(())
    }

    /// Adds a tournament as the marathon's last stage (no change if it's
    /// already a stage).
    pub async fn add_marathon_stage(
        &self,
        id: MarathonId,
        tournament: TournamentId,
    ) -> Result<Marathon, StorageError> {
        let mut tx = self.pool.begin().await?;
        load(&mut tx, id).await?;
        let exists = sqlx::query_scalar!(
            r#"SELECT COUNT(*) AS "n!: i64" FROM tournaments WHERE id = ?"#,
            tournament.0
        )
        .fetch_one(&mut *tx)
        .await?;
        if exists == 0 {
            return Err(StorageError::TournamentNotFound);
        }
        sqlx::query!(
            r#"INSERT OR IGNORE INTO marathon_tournaments (marathon_id, tournament_id, position)
               VALUES (?1, ?2, (SELECT COALESCE(MAX(position), 0) + 1
                                FROM marathon_tournaments WHERE marathon_id = ?1))"#,
            id.0,
            tournament.0
        )
        .execute(&mut *tx)
        .await?;
        let marathon = load(&mut tx, id).await?;
        tx.commit().await?;
        Ok(marathon)
    }

    /// Takes a tournament out of the marathon; the tournament stays.
    pub async fn remove_marathon_stage(
        &self,
        id: MarathonId,
        tournament: TournamentId,
    ) -> Result<Marathon, StorageError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query!(
            "DELETE FROM marathon_tournaments WHERE marathon_id = ? AND tournament_id = ?",
            id.0,
            tournament.0
        )
        .execute(&mut *tx)
        .await?;
        let marathon = load(&mut tx, id).await?;
        tx.commit().await?;
        Ok(marathon)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn settings(name: &str, scoring: MarathonScoring, place_points: Vec<u16>) -> MarathonSettings {
        MarathonSettings::new(MarathonInput {
            name: name.into(),
            scoring,
            place_points,
        })
        .unwrap()
    }

    async fn tournament(storage: &Storage, name: &str) -> TournamentId {
        let settings = crate::tournaments::tests::settings(name);
        storage.create_tournament(&settings).await.unwrap().id()
    }

    #[tokio::test]
    async fn saves_marathons_and_their_stages() {
        let storage = Storage::in_memory().await.unwrap();
        let m = storage
            .create_marathon(&settings(
                "Žiemos maratonas",
                MarathonScoring::PlacePoints,
                MarathonSettings::default_place_points(),
            ))
            .await
            .unwrap();
        assert_eq!(m.settings.name(), "Žiemos maratonas");
        assert_eq!(m.settings.place_points()[..3], [25, 20, 16]);
        assert!(m.stages.is_empty());

        let a = tournament(&storage, "1 etapas").await;
        let b = tournament(&storage, "2 etapas").await;
        storage.add_marathon_stage(m.id, b).await.unwrap();
        storage.add_marathon_stage(m.id, a).await.unwrap();
        // Adding it again changes nothing.
        let m2 = storage.add_marathon_stage(m.id, b).await.unwrap();
        assert_eq!(m2.stages, [b, a]);
        assert_eq!(
            storage
                .add_marathon_stage(m.id, TournamentId(999))
                .await
                .unwrap_err()
                .to_string(),
            StorageError::TournamentNotFound.to_string()
        );

        // A tournament can be in a second marathon too.
        let other = storage
            .create_marathon(&settings("Metai", MarathonScoring::Points, Vec::new()))
            .await
            .unwrap();
        storage.add_marathon_stage(other.id, a).await.unwrap();

        let updated = storage
            .update_marathon(
                m.id,
                &settings("Žiemos taurė", MarathonScoring::PlacePoints, vec![10, 5]),
            )
            .await
            .unwrap();
        assert_eq!(updated.settings.name(), "Žiemos taurė");
        assert_eq!(updated.settings.place_points(), [10, 5]);
        assert_eq!(updated.stages, [b, a]);

        // Deleting a tournament takes it out of every marathon.
        storage.delete_tournament(a).await.unwrap();
        assert_eq!(storage.marathon(m.id).await.unwrap().stages, [b]);
        assert!(storage.marathon(other.id).await.unwrap().stages.is_empty());

        let removed = storage.remove_marathon_stage(m.id, b).await.unwrap();
        assert!(removed.stages.is_empty());
        assert!(storage.tournament(b).await.is_ok());

        let all = storage.marathons().await.unwrap();
        assert_eq!(
            all.iter().map(|m| m.id).collect::<Vec<_>>(),
            [other.id, m.id]
        );
        storage.delete_marathon(m.id).await.unwrap();
        assert!(matches!(
            storage.marathon(m.id).await,
            Err(StorageError::MarathonNotFound)
        ));
        assert!(storage.tournament(b).await.is_ok());
    }
}
