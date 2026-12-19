//! Tournaments with groups: events and their groups (spec §4a). Each group stays
//! its own tournament; joining, renaming and separating only change names.

use chessforge_domain::{Event, EventGroup, EventId, TournamentId, group_tournament_name};
use sqlx::SqliteConnection;

use crate::tournaments::{insert, load, save};
use crate::{Storage, StorageError};

/// Gives a group's tournament its "event – group" name.
async fn rename_tournament(
    conn: &mut SqliteConnection,
    tournament: TournamentId,
    event: &str,
    group: &str,
) -> Result<(), StorageError> {
    let mut t = load(conn, tournament).await?;
    let invalid = || StorageError::InvalidTournament { id: tournament.0 };
    let settings = t
        .settings()
        .clone()
        .with_name(&group_tournament_name(event, group))
        .map_err(|_| invalid())?;
    t.update_settings(settings).map_err(|_| invalid())?;
    save(conn, &t).await
}

/// Deletes the tournament with groups `id` if only one group is left.
pub(crate) async fn dissolve_if_single(
    conn: &mut SqliteConnection,
    id: EventId,
) -> Result<(), StorageError> {
    let left = sqlx::query_scalar!(
        r#"SELECT COUNT(*) AS "n: i64" FROM event_groups WHERE event_id = ?"#,
        id.0
    )
    .fetch_one(&mut *conn)
    .await?;
    if left == 1 {
        sqlx::query!("DELETE FROM events WHERE id = ?", id.0)
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}

async fn load_event(conn: &mut SqliteConnection, id: EventId) -> Result<Event, StorageError> {
    let name = sqlx::query_scalar!("SELECT name FROM events WHERE id = ?", id.0)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(StorageError::EventNotFound)?;
    let groups = sqlx::query!(
        r#"SELECT tournament_id AS "tournament!: i64", name
           FROM event_groups WHERE event_id = ? ORDER BY position"#,
        id.0
    )
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .map(|g| EventGroup {
        tournament: TournamentId(g.tournament),
        name: g.name,
    })
    .collect();
    Ok(Event { id, name, groups })
}

/// Writes the event's groups in the given order (replacing the old rows).
async fn write_groups(
    conn: &mut SqliteConnection,
    id: EventId,
    groups: &[EventGroup],
) -> Result<(), StorageError> {
    // Removing every row would fire the "last group removed" trigger and delete
    // the event, so update in place instead.
    for (position, g) in (1i64..).zip(groups) {
        let tournament = g.tournament.0;
        let inserted = sqlx::query!(
            r#"
            INSERT INTO event_groups (tournament_id, event_id, name, position)
            VALUES (?1, ?2, ?3, ?4)
            ON CONFLICT (tournament_id) DO UPDATE
                SET name = excluded.name, position = excluded.position
                WHERE event_groups.event_id = excluded.event_id
            "#,
            tournament,
            id.0,
            g.name,
            position
        )
        .execute(&mut *conn)
        .await?;
        if inserted.rows_affected() == 0 {
            return Err(StorageError::TournamentInEvent);
        }
    }
    Ok(())
}

impl Storage {
    /// Every event with its groups, newest first.
    pub async fn events(&self) -> Result<Vec<Event>, StorageError> {
        let mut conn = self.pool.acquire().await?;
        let ids = sqlx::query_scalar!(r#"SELECT id AS "id!: i64" FROM events ORDER BY id DESC"#)
            .fetch_all(&mut *conn)
            .await?;
        let mut events = Vec::with_capacity(ids.len());
        for id in ids {
            events.push(load_event(&mut conn, EventId(id)).await?);
        }
        Ok(events)
    }

    /// The event a tournament is a group of, if any.
    pub async fn event_of(&self, tournament: TournamentId) -> Result<Option<Event>, StorageError> {
        let mut conn = self.pool.acquire().await?;
        let id = sqlx::query_scalar!(
            r#"SELECT event_id AS "id!: i64" FROM event_groups WHERE tournament_id = ?"#,
            tournament.0
        )
        .fetch_optional(&mut *conn)
        .await?;
        match id {
            Some(id) => Ok(Some(load_event(&mut conn, EventId(id)).await?)),
            None => Ok(None),
        }
    }

    /// Joins tournaments into one event, as its groups in the given order, and
    /// names each "event – group". Their players, rounds and results don't change.
    /// The names are checked by the caller ([`chessforge_domain::check_join`]).
    pub async fn join_into_event(
        &self,
        name: &str,
        groups: &[EventGroup],
    ) -> Result<Event, StorageError> {
        let mut tx = self.pool.begin().await?;
        let id = sqlx::query_scalar!(
            r#"INSERT INTO events (name, created_at)
               VALUES (?, strftime('%Y-%m-%dT%H:%M:%fZ', 'now')) RETURNING id"#,
            name
        )
        .fetch_one(&mut *tx)
        .await?;
        let id = EventId(id);
        for g in groups {
            let taken = sqlx::query_scalar!(
                r#"SELECT COUNT(*) AS "n!: i64" FROM event_groups WHERE tournament_id = ?"#,
                g.tournament.0
            )
            .fetch_one(&mut *tx)
            .await?;
            if taken > 0 {
                return Err(StorageError::TournamentInEvent);
            }
            rename_tournament(&mut tx, g.tournament, name, &g.name).await?;
        }
        write_groups(&mut tx, id, groups).await?;
        let event = load_event(&mut tx, id).await?;
        tx.commit().await?;
        Ok(event)
    }

    /// Makes an ordinary tournament the first group of a new tournament with groups
    /// `name`, and adds an empty second group with its settings. Its players, rounds
    /// and results don't change.
    pub async fn split_into_groups(
        &self,
        name: &str,
        tournament: TournamentId,
        this_group: &str,
        new_group: &str,
    ) -> Result<Event, StorageError> {
        let mut tx = self.pool.begin().await?;
        let taken = sqlx::query_scalar!(
            r#"SELECT COUNT(*) AS "n!: i64" FROM event_groups WHERE tournament_id = ?"#,
            tournament.0
        )
        .fetch_one(&mut *tx)
        .await?;
        if taken > 0 {
            return Err(StorageError::TournamentInEvent);
        }
        let template = load(&mut tx, tournament).await?;
        let settings = template
            .settings()
            .clone()
            .with_name(&group_tournament_name(name, new_group))
            .map_err(|_| StorageError::InvalidTournament { id: tournament.0 })?;
        let created = insert(&mut tx, &settings).await?;
        let id = sqlx::query_scalar!(
            r#"INSERT INTO events (name, created_at)
               VALUES (?, strftime('%Y-%m-%dT%H:%M:%fZ', 'now')) RETURNING id"#,
            name
        )
        .fetch_one(&mut *tx)
        .await?;
        let id = EventId(id);
        rename_tournament(&mut tx, tournament, name, this_group).await?;
        let groups = [
            EventGroup {
                tournament,
                name: this_group.to_owned(),
            },
            EventGroup {
                tournament: created.id(),
                name: new_group.to_owned(),
            },
        ];
        write_groups(&mut tx, id, &groups).await?;
        let event = load_event(&mut tx, id).await?;
        tx.commit().await?;
        Ok(event)
    }

    /// Renames the event and its groups and sets their order. `groups` must list
    /// exactly the event's groups (checked by the caller for names).
    pub async fn update_event(
        &self,
        id: EventId,
        name: &str,
        groups: &[EventGroup],
    ) -> Result<Event, StorageError> {
        let mut tx = self.pool.begin().await?;
        let current = load_event(&mut tx, id).await?;
        let mut have: Vec<i64> = current.groups.iter().map(|g| g.tournament.0).collect();
        let mut want: Vec<i64> = groups.iter().map(|g| g.tournament.0).collect();
        have.sort_unstable();
        want.sort_unstable();
        if have != want {
            return Err(StorageError::EventGroupsChanged);
        }
        sqlx::query!("UPDATE events SET name = ? WHERE id = ?", name, id.0)
            .execute(&mut *tx)
            .await?;
        for g in groups {
            rename_tournament(&mut tx, g.tournament, name, &g.name).await?;
        }
        write_groups(&mut tx, id, groups).await?;
        let event = load_event(&mut tx, id).await?;
        tx.commit().await?;
        Ok(event)
    }

    /// Adds a new, empty draft group with the settings of `like` (one of the
    /// event's groups: dates, place, time control, system, tiebreaks), last in
    /// order. The name is checked by the caller. Returns the new tournament.
    pub async fn add_event_group(
        &self,
        id: EventId,
        group: &str,
        like: TournamentId,
    ) -> Result<TournamentId, StorageError> {
        let mut tx = self.pool.begin().await?;
        let event = load_event(&mut tx, id).await?;
        if !event.groups.iter().any(|g| g.tournament == like) {
            return Err(StorageError::EventGroupsChanged);
        }
        let template = load(&mut tx, like).await?;
        let settings = template
            .settings()
            .clone()
            .with_name(&group_tournament_name(&event.name, group))
            .map_err(|_| StorageError::InvalidTournament { id: like.0 })?;
        let created = insert(&mut tx, &settings).await?;
        let mut groups = event.groups;
        groups.push(EventGroup {
            tournament: created.id(),
            name: group.to_owned(),
        });
        write_groups(&mut tx, id, &groups).await?;
        tx.commit().await?;
        Ok(created.id())
    }

    /// Separates an event's groups back into ordinary tournaments. They keep
    /// their "event – group" names, players, rounds and results.
    /// Takes one group out: it becomes an ordinary tournament, keeping its name,
    /// players and results. If one group is left, the tournament with groups is
    /// dissolved too (a single group isn't a tournament with groups).
    pub async fn remove_event_group(
        &self,
        id: EventId,
        tournament: TournamentId,
    ) -> Result<(), StorageError> {
        let mut tx = self.pool.begin().await?;
        let removed = sqlx::query!(
            "DELETE FROM event_groups WHERE event_id = ? AND tournament_id = ?",
            id.0,
            tournament.0
        )
        .execute(&mut *tx)
        .await?;
        if removed.rows_affected() == 0 {
            return Err(StorageError::EventGroupsChanged);
        }
        dissolve_if_single(&mut tx, id).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn separate_event(&self, id: EventId) -> Result<(), StorageError> {
        let deleted = sqlx::query!("DELETE FROM events WHERE id = ?", id.0)
            .execute(&self.pool)
            .await?;
        if deleted.rows_affected() == 0 {
            return Err(StorageError::EventNotFound);
        }
        Ok(())
    }
}
