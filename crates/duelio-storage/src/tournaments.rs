//! Tournaments: settings, tiebreak order, player entries and start numbers.
//!
//! A tournament is read and written as a whole, inside one transaction, and always
//! rebuilt through the domain's own checks ([`Tournament::from_parts`]).

use duelio_domain::{
    Chess960Settings, EntryNameDifference, EntryRef, FideId, LocalStart, Player, PlayerId, Rating,
    RatingPool, Ratings, Seeding, SettingsInput, StartNumber, SwissSettings, Tournament,
    TournamentId, TournamentParts, TournamentPlayer, TournamentPlayerId, TournamentSettings,
    TournamentSummary, local_ratings_before,
};
use sqlx::SqliteConnection;
use std::collections::HashMap;

use crate::codes::{
    bye_points_code, bye_points_from_code, color_code, color_from_code, first_color_setting_code,
    first_color_setting_from_code, order_code, order_from_code, pairing_system_code,
    pairing_system_from_code, sex_code, sex_from_code, status_code, status_from_code,
    tiebreak_code, tiebreak_from_code, time_control_code, time_control_from_code, title_code,
    title_from_code,
};
use crate::{Storage, StorageError, rounds};

/// What a change to a tournament may need: IDs for new player entries and the
/// current time.
pub struct ChangeContext {
    pub(crate) next: i64,
    pub(crate) now: duelio_domain::UtcTimestamp,
}

impl ChangeContext {
    pub fn allocate(&mut self) -> TournamentPlayerId {
        let id = TournamentPlayerId(self.next);
        self.next += 1;
        id
    }

    /// The time of this change, in UTC (e.g. for a correction).
    pub fn now(&self) -> duelio_domain::UtcTimestamp {
        self.now.clone()
    }
}

struct TournamentRow {
    id: i64,
    name: String,
    place: Option<String>,
    start_date: String,
    end_date: String,
    time_control: String,
    time_control_text: Option<String>,
    pairing_system: String,
    double_round_robin_order: String,
    bye_points: String,
    swiss_rounds: i64,
    swiss_first_color: String,
    swiss_max_half_byes: i64,
    swiss_no_half_byes_last: i64,
    first_color: Option<String>,
    status: String,
    seeding_method: Option<String>,
    seeding_seed: Option<i64>,
    rated_locally: bool,
    mixed_games: bool,
    chess960: bool,
    chess960_position: Option<i64>,
}

struct EntryRow {
    id: i64,
    player_id: i64,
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
    start_number: Option<i64>,
    k_factor: Option<i64>,
}

impl EntryRow {
    fn into_entry(
        self,
        invalid: impl Fn() -> StorageError,
    ) -> Result<TournamentPlayer, StorageError> {
        let small = |n: Option<i64>| n.map(u16::try_from).transpose().map_err(|_| invalid());
        let rating = |n: Option<i64>| {
            small(n)?
                .map(Rating::new)
                .transpose()
                .map_err(|_| invalid())
        };
        Ok(TournamentPlayer {
            id: TournamentPlayerId(self.id),
            player_id: PlayerId(self.player_id),
            surname: self.surname,
            first_name: self.first_name,
            fide_id: self
                .fide_id
                .map(|f| u32::try_from(f).ok().and_then(|f| FideId::new(f).ok()))
                .map(|f| f.ok_or_else(&invalid))
                .transpose()?,
            ratings: Ratings {
                standard: rating(self.standard_rating)?,
                rapid: rating(self.rapid_rating)?,
                blitz: rating(self.blitz_rating)?,
            },
            title: self
                .title
                .map(|t| title_from_code(&t).ok_or_else(&invalid))
                .transpose()?,
            city: self.city,
            club: self.club,
            birth_year: small(self.birth_year)?,
            sex: self
                .sex
                .map(|s| sex_from_code(&s).ok_or_else(&invalid))
                .transpose()?,
            start_number: small(self.start_number)?
                .map(|n| StartNumber::new(n).ok_or_else(&invalid))
                .transpose()?,
            k_factor: small(self.k_factor)?
                .map(|k| {
                    u8::try_from(k)
                        .ok()
                        .and_then(|k| duelio_domain::KFactor::new(k).ok())
                        .ok_or_else(&invalid)
                })
                .transpose()?,
        })
    }
}

/// Reads a whole tournament.
pub(crate) async fn load(
    conn: &mut SqliteConnection,
    id: TournamentId,
) -> Result<Tournament, StorageError> {
    let row = sqlx::query_as!(
        TournamentRow,
        r#"
        SELECT id, name, place, start_date, end_date, time_control, time_control_text,
               pairing_system, double_round_robin_order, bye_points, swiss_rounds,
               swiss_first_color, swiss_max_half_byes, swiss_no_half_byes_last, first_color,
               status, seeding_method, seeding_seed, rated_locally AS "rated_locally: bool",
               mixed_games AS "mixed_games: bool", chess960 AS "chess960: bool",
               chess960_position
        FROM tournaments
        WHERE id = ?
        "#,
        id.0
    )
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(StorageError::TournamentNotFound)?;
    let invalid = || StorageError::InvalidTournament { id: row.id };

    let tiebreaks = sqlx::query_scalar!(
        "SELECT tiebreak FROM tournament_tiebreaks WHERE tournament_id = ? ORDER BY position",
        id.0
    )
    .fetch_all(&mut *conn)
    .await?
    .iter()
    .map(|t| tiebreak_from_code(t).ok_or_else(invalid))
    .collect::<Result<Vec<_>, _>>()?;

    let settings = TournamentSettings::new(SettingsInput {
        mixed_games: row.mixed_games,
        chess960: if row.chess960 {
            Some(Chess960Settings {
                same_position: rounds::start_position(row.chess960_position)
                    .map_err(|()| invalid())?,
            })
        } else {
            None
        },
        name: row.name.clone(),
        place: row.place.clone(),
        start_date: row.start_date.parse().map_err(|_| invalid())?,
        end_date: row.end_date.parse().map_err(|_| invalid())?,
        time_control: time_control_from_code(&row.time_control).ok_or_else(invalid)?,
        time_control_text: row.time_control_text.clone(),
        pairing_system: pairing_system_from_code(&row.pairing_system).ok_or_else(invalid)?,
        double_round_robin_order: order_from_code(&row.double_round_robin_order)
            .ok_or_else(invalid)?,
        bye_points: bye_points_from_code(&row.bye_points).ok_or_else(invalid)?,
        tiebreaks,
        swiss: SwissSettings {
            rounds: u16::try_from(row.swiss_rounds).map_err(|_| invalid())?,
            first_color: first_color_setting_from_code(&row.swiss_first_color)
                .ok_or_else(invalid)?,
            max_half_byes: u16::try_from(row.swiss_max_half_byes).map_err(|_| invalid())?,
            no_half_byes_last: u16::try_from(row.swiss_no_half_byes_last).map_err(|_| invalid())?,
        },
        rated_locally: row.rated_locally,
    })
    .map_err(|_| invalid())?;
    let first_color = row
        .first_color
        .as_deref()
        .map(|c| color_from_code(c).ok_or_else(invalid))
        .transpose()?;

    let seeding = match (row.seeding_method.as_deref(), row.seeding_seed) {
        (None, None) => None,
        (Some("byRating"), None) => Some(Seeding::ByRating),
        (Some("manual"), None) => Some(Seeding::Manual),
        (Some("random"), Some(seed)) => Some(Seeding::Random {
            seed: u32::try_from(seed).map_err(|_| invalid())?,
        }),
        _ => return Err(invalid()),
    };

    let players = sqlx::query_as!(
        EntryRow,
        r#"
        SELECT id, player_id, surname, first_name, fide_id, standard_rating, rapid_rating,
               blitz_rating, title, city, club, birth_year, sex, start_number, k_factor
        FROM tournament_players
        WHERE tournament_id = ?
        ORDER BY id
        "#,
        id.0
    )
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .map(|e| e.into_entry(invalid))
    .collect::<Result<Vec<_>, _>>()?;

    let (rounds, withdrawals) = rounds::load(conn, id).await?;

    Tournament::from_parts(TournamentParts {
        id,
        settings,
        status: status_from_code(&row.status).ok_or_else(invalid)?,
        players,
        seeding,
        rounds,
        withdrawals,
        first_color,
    })
    .map_err(|_| invalid())
}

/// Writes a whole tournament over its stored version.
pub(crate) async fn save(conn: &mut SqliteConnection, t: &Tournament) -> Result<(), StorageError> {
    let id = t.id().0;
    let s = t.settings();
    let start_date = s.start_date().to_string();
    let end_date = s.end_date().to_string();
    let (seeding_method, seeding_seed) = match t.seeding() {
        None => (None, None),
        Some(Seeding::ByRating) => (Some("byRating"), None),
        Some(Seeding::Manual) => (Some("manual"), None),
        Some(Seeding::Random { seed }) => (Some("random"), Some(i64::from(seed))),
    };
    let (time_control, pairing_system, order, bye_points, status) = (
        time_control_code(s.time_control()),
        pairing_system_code(s.pairing_system()),
        order_code(s.double_round_robin_order()),
        bye_points_code(s.bye_points()),
        status_code(t.status()),
    );
    let (name, place, time_control_text) = (s.name(), s.place(), s.time_control_text());
    let swiss = s.swiss();
    let (swiss_rounds, swiss_max_half_byes, swiss_no_half_byes_last) = (
        i64::from(swiss.rounds),
        i64::from(swiss.max_half_byes),
        i64::from(swiss.no_half_byes_last),
    );
    let swiss_first_color = first_color_setting_code(swiss.first_color);
    let first_color = t.first_color().map(color_code);
    let rated_locally = s.rated_locally();
    let mixed_games = s.mixed_games();
    let chess960 = s.chess960().is_some();
    let chess960_position = s
        .chess960()
        .and_then(|c| c.same_position)
        .map(|p| i64::from(p.get()));
    sqlx::query!(
        r#"
        UPDATE tournaments
        SET name = ?2, place = ?3, start_date = ?4, end_date = ?5, time_control = ?6,
            time_control_text = ?7, pairing_system = ?8, double_round_robin_order = ?9,
            bye_points = ?10, status = ?11, seeding_method = ?12, seeding_seed = ?13,
            swiss_rounds = ?14, swiss_first_color = ?15, swiss_max_half_byes = ?16,
            swiss_no_half_byes_last = ?17, first_color = ?18, rated_locally = ?19,
            mixed_games = ?20, chess960 = ?21, chess960_position = ?22,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        WHERE id = ?1
        "#,
        id,
        name,
        place,
        start_date,
        end_date,
        time_control,
        time_control_text,
        pairing_system,
        order,
        bye_points,
        status,
        seeding_method,
        seeding_seed,
        swiss_rounds,
        swiss_first_color,
        swiss_max_half_byes,
        swiss_no_half_byes_last,
        first_color,
        rated_locally,
        mixed_games,
        chess960,
        chess960_position,
    )
    .execute(&mut *conn)
    .await?;

    sqlx::query!(
        "DELETE FROM tournament_tiebreaks WHERE tournament_id = ?",
        id
    )
    .execute(&mut *conn)
    .await?;
    for (position, &tiebreak) in (0i64..).zip(s.tiebreaks().as_slice()) {
        let code = tiebreak_code(tiebreak);
        sqlx::query!(
            "INSERT INTO tournament_tiebreaks (tournament_id, position, tiebreak) VALUES (?, ?, ?)",
            id,
            position,
            code
        )
        .execute(&mut *conn)
        .await?;
    }

    // Entries: remove the ones that left, clear start numbers (so renumbering can't
    // collide with the unique constraint), then write every entry.
    let kept: Vec<i64> = t.players().iter().map(|p| p.id.0).collect();
    let stored = sqlx::query_scalar!(
        "SELECT id FROM tournament_players WHERE tournament_id = ?",
        id
    )
    .fetch_all(&mut *conn)
    .await?;
    for gone in stored.into_iter().filter(|e| !kept.contains(e)) {
        sqlx::query!("DELETE FROM tournament_players WHERE id = ?", gone)
            .execute(&mut *conn)
            .await?;
    }
    sqlx::query!(
        "UPDATE tournament_players SET start_number = NULL WHERE tournament_id = ?",
        id
    )
    .execute(&mut *conn)
    .await?;
    for p in t.players() {
        let rating = |r: Option<Rating>| r.map(|r| i64::from(r.get()));
        let (standard, rapid, blitz) = (
            rating(p.ratings.standard),
            rating(p.ratings.rapid),
            rating(p.ratings.blitz),
        );
        let fide_id = p.fide_id.map(|f| i64::from(f.get()));
        let title = p.title.map(title_code);
        let sex = p.sex.map(sex_code);
        let birth_year = p.birth_year.map(i64::from);
        let start_number = p.start_number.map(|n| i64::from(n.get()));
        let k_factor = p.k_factor.map(|k| i64::from(k.get()));
        sqlx::query!(
            r#"
            INSERT INTO tournament_players
                (id, tournament_id, player_id, surname, first_name, fide_id, standard_rating,
                 rapid_rating, blitz_rating, title, city, birth_year, sex, start_number, k_factor,
                 club)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
            ON CONFLICT (id) DO UPDATE
                SET surname = excluded.surname,
                    first_name = excluded.first_name,
                    fide_id = excluded.fide_id,
                    standard_rating = excluded.standard_rating,
                    rapid_rating = excluded.rapid_rating,
                    blitz_rating = excluded.blitz_rating,
                    title = excluded.title,
                    city = excluded.city,
                    club = excluded.club,
                    birth_year = excluded.birth_year,
                    sex = excluded.sex,
                    start_number = excluded.start_number,
                    k_factor = excluded.k_factor
            "#,
            p.id.0,
            id,
            p.player_id.0,
            p.surname,
            p.first_name,
            fide_id,
            standard,
            rapid,
            blitz,
            title,
            p.city,
            birth_year,
            sex,
            start_number,
            k_factor,
            p.club,
        )
        .execute(&mut *conn)
        .await
        .map_err(|err| match err.as_database_error() {
            // The shared player was deleted meanwhile.
            Some(db) if db.is_foreign_key_violation() => StorageError::PlayerNotFound,
            _ => StorageError::Database(err),
        })?;
    }
    rounds::save(conn, t).await
}

/// Inserts a new draft tournament with no players (inside the caller's transaction).
pub(crate) async fn insert(
    conn: &mut SqliteConnection,
    settings: &TournamentSettings,
) -> Result<Tournament, StorageError> {
    let draft = "draft";
    let placeholder = "";
    let id = sqlx::query_scalar!(
        r#"
        INSERT INTO tournaments (name, start_date, end_date, time_control, pairing_system,
                                 double_round_robin_order, bye_points, status,
                                 created_at, updated_at)
        VALUES (?1, ?1, ?1, 'standard', 'singleRoundRobin', 'fideRecommended', 'zero', ?2,
                strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
        RETURNING id
        "#,
        placeholder,
        draft
    )
    .fetch_one(&mut *conn)
    .await?;
    let tournament = Tournament::new(TournamentId(id), settings.clone());
    save(conn, &tournament).await?;
    Ok(tournament)
}

/// Before the start a tournament follows the player list: copies `player` into
/// every draft tournament they're in (run inside the player's update transaction).
pub(crate) async fn refresh_drafts(
    conn: &mut SqliteConnection,
    player: &Player,
) -> Result<(), StorageError> {
    let ids = sqlx::query_scalar!(
        r#"
        SELECT DISTINCT tp.tournament_id AS "id!: i64"
        FROM tournament_players tp JOIN tournaments t ON t.id = tp.tournament_id
        WHERE tp.player_id = ? AND t.status = 'draft'
        "#,
        player.id.0
    )
    .fetch_all(&mut *conn)
    .await?;
    for id in ids {
        let mut t = load(conn, TournamentId(id)).await?;
        t.refresh_entry(player)
            .map_err(|_| StorageError::InvalidTournament { id })?;
        save(conn, &t).await?;
    }
    Ok(())
}

impl Storage {
    /// Players whose name, city, club, birth year or sex in a tournament differs from the player list, optionally
    /// only for one player or one tournament. Newest tournaments first.
    pub async fn entry_name_differences(
        &self,
        player: Option<PlayerId>,
        tournament: Option<TournamentId>,
    ) -> Result<Vec<EntryNameDifference>, StorageError> {
        let (player, tournament) = (player.map(|p| p.0), tournament.map(|t| t.0));
        let rows = sqlx::query!(
            r#"
            SELECT t.id AS "tournament!: i64", t.name AS tournament_name, t.status,
                   tp.player_id AS "player!: i64",
                   tp.surname AS entry_surname, tp.first_name AS entry_first_name,
                   tp.city AS entry_city, tp.club AS entry_club,
                   tp.birth_year AS entry_birth_year, tp.sex AS entry_sex,
                   p.surname, p.first_name, p.city, p.club, p.birth_year, p.sex
            FROM tournament_players tp
            JOIN tournaments t ON t.id = tp.tournament_id
            JOIN players p ON p.id = tp.player_id
            WHERE (?1 IS NULL OR tp.player_id = ?1)
              AND (?2 IS NULL OR tp.tournament_id = ?2)
              AND (tp.surname <> p.surname OR tp.first_name <> p.first_name
                   OR tp.city IS NOT p.city OR tp.club IS NOT p.club
                   OR tp.birth_year IS NOT p.birth_year OR tp.sex IS NOT p.sex)
            ORDER BY t.start_date DESC, t.id DESC, tp.surname, tp.first_name
            "#,
            player,
            tournament
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|r| {
                let invalid = || StorageError::InvalidTournament { id: r.tournament };
                let year = |y: Option<i64>| {
                    y.map(|y| u16::try_from(y).map_err(|_| invalid()))
                        .transpose()
                };
                let sex = |s: Option<String>| {
                    s.map(|s| sex_from_code(&s).ok_or_else(invalid)).transpose()
                };
                Ok(EntryNameDifference {
                    tournament: TournamentId(r.tournament),
                    tournament_name: r.tournament_name,
                    status: status_from_code(&r.status).ok_or_else(invalid)?,
                    entry_birth_year: year(r.entry_birth_year)?,
                    entry_sex: sex(r.entry_sex)?,
                    birth_year: year(r.birth_year)?,
                    sex: sex(r.sex)?,
                    player: PlayerId(r.player),
                    entry_surname: r.entry_surname,
                    entry_first_name: r.entry_first_name,
                    entry_city: r.entry_city,
                    entry_club: r.entry_club,
                    surname: r.surname,
                    first_name: r.first_name,
                    city: r.city,
                    club: r.club,
                })
            })
            .collect()
    }

    /// Takes the player list's current name, city, club, birth year and sex into each given
    /// tournament entry (in any status; nothing else changes), all in one transaction. Returns how many
    /// entries were updated.
    pub async fn sync_entry_names(&self, entries: &[EntryRef]) -> Result<u32, StorageError> {
        let mut by_tournament: std::collections::BTreeMap<i64, Vec<PlayerId>> =
            std::collections::BTreeMap::new();
        for e in entries {
            by_tournament
                .entry(e.tournament.0)
                .or_default()
                .push(e.player);
        }
        let mut tx = self.pool.begin().await?;
        let mut count = 0;
        for (id, players) in by_tournament {
            let mut t = load(&mut tx, TournamentId(id)).await?;
            for player in players {
                let player = crate::players::load_player(&mut *tx, player)
                    .await?
                    .ok_or(StorageError::PlayerNotFound)?;
                t.correct_entry(&player)
                    .map_err(|_| StorageError::PlayerNotFound)?;
                count += 1;
            }
            save(&mut tx, &t).await?;
        }
        tx.commit().await?;
        Ok(count)
    }

    /// All tournaments, newest first (by start date, then by creation).
    pub async fn tournament_summaries(&self) -> Result<Vec<TournamentSummary>, StorageError> {
        let rows = sqlx::query!(
            r#"
            SELECT t.id, t.name, t.place, t.start_date, t.end_date, t.status,
                   (SELECT COUNT(*) FROM tournament_players p WHERE p.tournament_id = t.id)
                       AS "player_count!: i64"
            FROM tournaments t
            ORDER BY t.start_date DESC, t.id DESC
            "#
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|r| {
                let invalid = || StorageError::InvalidTournament { id: r.id };
                Ok(TournamentSummary {
                    id: TournamentId(r.id),
                    name: r.name,
                    place: r.place,
                    start_date: r.start_date.parse().map_err(|_| invalid())?,
                    end_date: r.end_date.parse().map_err(|_| invalid())?,
                    status: status_from_code(&r.status).ok_or_else(invalid)?,
                    player_count: u16::try_from(r.player_count).map_err(|_| invalid())?,
                })
            })
            .collect()
    }

    /// Every tournament, in full (for the local ratings).
    pub async fn all_tournaments(&self) -> Result<Vec<Tournament>, StorageError> {
        let mut conn = self.pool.acquire().await?;
        let ids = sqlx::query_scalar!(r#"SELECT id AS "id: i64" FROM tournaments ORDER BY id"#)
            .fetch_all(&mut *conn)
            .await?;
        let mut all = Vec::with_capacity(ids.len());
        for id in ids {
            all.push(load(&mut conn, TournamentId(id)).await?);
        }
        Ok(all)
    }

    /// One tournament.
    pub async fn tournament(&self, id: TournamentId) -> Result<Tournament, StorageError> {
        let mut tournament = {
            let mut conn = self.pool.acquire().await?;
            load(&mut conn, id).await?
        };
        if let Some(ratings) = self.local_ratings_for(&tournament).await? {
            tournament.set_local_ratings(ratings);
        }
        Ok(tournament)
    }

    /// A checkers or chess + checkers tournament's players' local checkers ratings
    /// before it (which it is rated, seeded and shown by); `None` for chess.
    async fn local_ratings_for(
        &self,
        t: &Tournament,
    ) -> Result<Option<HashMap<TournamentPlayerId, Rating>>, StorageError> {
        if !t.plays_checkers() {
            return Ok(None);
        }
        let all = self.all_tournaments().await?;
        let start = LocalStart::new(self.local_start_rating().await?, &self.players().await?);
        local_ratings_before(&all, t, &start, RatingPool::Checkers)
            .map(Some)
            .map_err(|_| StorageError::InvalidTournament { id: t.id().0 })
    }

    /// Creates a draft tournament with no players.
    pub async fn create_tournament(
        &self,
        settings: &TournamentSettings,
    ) -> Result<Tournament, StorageError> {
        let mut tx = self.pool.begin().await?;
        let tournament = insert(&mut tx, settings).await?;
        tx.commit().await?;
        Ok(tournament)
    }

    /// Changes a tournament in one transaction: loads it, applies `change` (which
    /// gets fresh IDs for new entries) and saves it if `change` succeeds.
    pub async fn update_tournament<T, E>(
        &self,
        id: TournamentId,
        change: impl FnOnce(&mut Tournament, &mut ChangeContext) -> Result<T, E>,
    ) -> Result<(T, Tournament), E>
    where
        E: From<StorageError>,
    {
        // Read before the transaction (it reads every tournament and the player list).
        let local = {
            let mut conn = self.pool.acquire().await.map_err(StorageError::from)?;
            let current = load(&mut conn, id).await?;
            drop(conn);
            self.local_ratings_for(&current).await?
        };
        let mut tx = self.pool.begin().await.map_err(StorageError::from)?;
        let mut tournament = load(&mut tx, id).await?;
        if let Some(ratings) = local {
            tournament.set_local_ratings(ratings);
        }
        let next = sqlx::query_scalar!(
            r#"SELECT COALESCE(MAX(id), 0) + 1 AS "next!: i64" FROM tournament_players"#
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(StorageError::from)?;
        let now = rounds::now(&mut tx).await?;
        let result = change(&mut tournament, &mut ChangeContext { next, now })?;
        save(&mut tx, &tournament).await?;
        tx.commit().await.map_err(StorageError::from)?;
        Ok((result, tournament))
    }

    /// Deletes a tournament with everything in it (one statement, so all or nothing).
    /// The caller checks that it may be deleted ([`Tournament::check_deletable`]).
    ///
    /// The closed-round triggers don't block this: by the time the cascade reaches a
    /// started tournament's games and corrections, the tournament row is gone, so
    /// their "tournament isn't a draft" condition no longer holds. Deleting those rows
    /// directly is still refused (see the rounds tests).
    pub async fn delete_tournament(&self, id: TournamentId) -> Result<(), StorageError> {
        let mut tx = self.pool.begin().await?;
        let event = sqlx::query_scalar!(
            "SELECT event_id FROM event_groups WHERE tournament_id = ?",
            id.0
        )
        .fetch_optional(&mut *tx)
        .await?;
        let deleted = sqlx::query!("DELETE FROM tournaments WHERE id = ?", id.0)
            .execute(&mut *tx)
            .await?;
        if deleted.rows_affected() == 0 {
            return Err(StorageError::TournamentNotFound);
        }
        // A group deleted: a single group left isn't a tournament with groups.
        if let Some(event) = event {
            crate::events::dissolve_if_single(&mut tx, duelio_domain::EventId(event)).await?;
        }
        tx.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use duelio_domain::{
        ByePoints, Color, DoubleRoundRobinOrder, FirstColor, PairingSystem, Player, PlayerDetails,
        PlayerInput, SeedingRequest, Sex, Tiebreak, TimeControl, TournamentError, TournamentStatus,
    };

    use super::*;

    pub(crate) fn settings(name: &str) -> TournamentSettings {
        TournamentSettings::new(SettingsInput {
            mixed_games: false,
            chess960: None,
            name: name.into(),
            place: Some("Vilnius".into()),
            start_date: "2026-12-05".parse().unwrap(),
            end_date: "2026-12-07".parse().unwrap(),
            time_control: TimeControl::Rapid,
            time_control_text: Some("15 min + 10 s".into()),
            pairing_system: PairingSystem::DoubleRoundRobin,
            double_round_robin_order: DoubleRoundRobinOrder::PlainBerger,
            bye_points: ByePoints::Half,
            tiebreaks: vec![
                Tiebreak::Koya,
                Tiebreak::SonnebornBerger,
                Tiebreak::GamesWon,
            ],
            swiss: Default::default(),
            rated_locally: true,
        })
        .unwrap()
    }

    async fn players(storage: &Storage, count: u16) -> Vec<Player> {
        let mut players = Vec::new();
        for n in 1..=count {
            let details = PlayerDetails::new(PlayerInput {
                surname: format!("Žaidėjas {n}"),
                first_name: "Ąžuolas".into(),
                fide_id: Some(u32::from(n)),
                rapid_rating: Some(1500 + n * 10),
                ..Default::default()
            })
            .unwrap();
            players.push(storage.create_player(&details).await.unwrap());
        }
        players
    }

    async fn add_all(storage: &Storage, id: TournamentId, players: &[Player]) {
        storage
            .update_tournament(id, |t, ids| {
                for p in players {
                    t.add_player(ids.allocate(), p)?;
                }
                Ok::<_, TournamentChangeError>(())
            })
            .await
            .unwrap();
    }

    /// Test error type: either side of a change can fail.
    #[derive(Debug)]
    #[allow(dead_code)] // the Storage payload is only read through Debug
    enum TournamentChangeError {
        Storage(StorageError),
        Domain(TournamentError),
    }
    impl From<StorageError> for TournamentChangeError {
        fn from(e: StorageError) -> Self {
            Self::Storage(e)
        }
    }
    impl From<TournamentError> for TournamentChangeError {
        fn from(e: TournamentError) -> Self {
            Self::Domain(e)
        }
    }

    #[tokio::test]
    async fn tournaments_round_trip() {
        let storage = Storage::in_memory().await.unwrap();
        let created = storage
            .create_tournament(&settings("Žiemos taurė"))
            .await
            .unwrap();
        assert_eq!(storage.tournament(created.id()).await.unwrap(), created);

        let players = players(&storage, 5).await;
        add_all(&storage, created.id(), &players).await;
        let (_, seeded) = storage
            .update_tournament(created.id(), |t, _| {
                Ok::<_, TournamentChangeError>(
                    t.assign_start_numbers(SeedingRequest::Random { seed: 2026 })?,
                )
            })
            .await
            .unwrap();

        let read = storage.tournament(created.id()).await.unwrap();
        assert_eq!(read, seeded);
        assert_eq!(read.players().len(), 5);
        assert_eq!(read.seeding(), Some(Seeding::Random { seed: 2026 }));
        assert_eq!(
            read.settings().tiebreaks().as_slice(),
            [
                Tiebreak::Koya,
                Tiebreak::SonnebornBerger,
                Tiebreak::GamesWon
            ]
        );
        assert_eq!(read.players()[0].surname, "Žaidėjas 1");

        assert!(read.settings().rated_locally());

        // "Rated locally" can be switched off and is read back.
        let off = read.settings().clone().with_rated_locally(false);
        storage
            .update_tournament(created.id(), |t, _| {
                Ok::<_, TournamentChangeError>(t.update_settings(off)?)
            })
            .await
            .unwrap();
        let all = storage.all_tournaments().await.unwrap();
        assert_eq!(all.len(), 1);
        assert!(!all[0].settings().rated_locally());

        let summaries = storage.tournament_summaries().await.unwrap();
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0].name, "Žiemos taurė");
        assert_eq!(summaries[0].player_count, 5);
        assert_eq!(summaries[0].status, TournamentStatus::Draft);
    }

    #[tokio::test]
    async fn swiss_settings_and_first_color_round_trip() {
        let storage = Storage::in_memory().await.unwrap();
        let swiss = SwissSettings {
            rounds: 4,
            first_color: FirstColor::Black,
            max_half_byes: 2,
            no_half_byes_last: 1,
        };
        let created = storage
            .create_tournament(
                &TournamentSettings::new(SettingsInput {
                    mixed_games: false,
                    chess960: None,
                    name: "Šveicariška".into(),
                    place: None,
                    start_date: "2026-12-05".parse().unwrap(),
                    end_date: "2026-12-06".parse().unwrap(),
                    time_control: TimeControl::Rapid,
                    time_control_text: None,
                    pairing_system: PairingSystem::SwissDutch,
                    double_round_robin_order: DoubleRoundRobinOrder::default(),
                    bye_points: ByePoints::One,
                    tiebreaks: vec![],
                    swiss,
                    rated_locally: true,
                })
                .unwrap(),
            )
            .await
            .unwrap();
        let players = players(&storage, 6).await;
        add_all(&storage, created.id(), &players).await;
        let (color, _) = storage
            .update_tournament(created.id(), |t, _| {
                t.assign_start_numbers(SeedingRequest::ByRating)?;
                t.start()?;
                Ok::<_, TournamentChangeError>(t.decide_first_color(Color::White)?)
            })
            .await
            .unwrap();
        // The setting says Black; the lot is ignored.
        assert_eq!(color, Color::Black);

        let read = storage.tournament(created.id()).await.unwrap();
        assert_eq!(read.settings().pairing_system(), PairingSystem::SwissDutch);
        assert_eq!(read.settings().swiss(), swiss);
        assert_eq!(read.round_count(), 4);
        assert_eq!(read.first_color(), Some(Color::Black));
    }

    #[tokio::test]
    async fn renumbering_and_removing_players() {
        let storage = Storage::in_memory().await.unwrap();
        let t = storage.create_tournament(&settings("A")).await.unwrap();
        let players = players(&storage, 4).await;
        add_all(&storage, t.id(), &players).await;
        for request in [SeedingRequest::ByRating, SeedingRequest::Random { seed: 7 }] {
            storage
                .update_tournament(t.id(), |t, _| {
                    Ok::<_, TournamentChangeError>(t.assign_start_numbers(request)?)
                })
                .await
                .unwrap();
        }
        let first = storage.tournament(t.id()).await.unwrap().players()[0].id;
        let (_, after) = storage
            .update_tournament(t.id(), |t, _| {
                Ok::<_, TournamentChangeError>(t.remove_player(first)?)
            })
            .await
            .unwrap();
        assert_eq!(after.players().len(), 3);
        assert_eq!(after.seeding(), None);
        assert_eq!(storage.tournament(t.id()).await.unwrap(), after);
    }

    #[tokio::test]
    async fn a_failed_change_saves_nothing() {
        let storage = Storage::in_memory().await.unwrap();
        let t = storage.create_tournament(&settings("A")).await.unwrap();
        let players = players(&storage, 2).await;
        add_all(&storage, t.id(), &players).await;
        let result = storage
            .update_tournament(t.id(), |t, ids| {
                t.add_player(ids.allocate(), &players[0])?; // already entered
                Ok::<_, TournamentChangeError>(())
            })
            .await;
        assert!(matches!(
            result,
            Err(TournamentChangeError::Domain(
                TournamentError::PlayerAlreadyEntered
            ))
        ));
        assert_eq!(storage.tournament(t.id()).await.unwrap().players().len(), 2);
    }

    #[tokio::test]
    async fn started_tournaments_keep_their_status_and_fixed_settings() {
        let storage = Storage::in_memory().await.unwrap();
        let t = storage.create_tournament(&settings("A")).await.unwrap();
        let players = players(&storage, 3).await;
        add_all(&storage, t.id(), &players).await;
        storage
            .update_tournament(t.id(), |t, _| {
                t.assign_start_numbers(SeedingRequest::ByRating)?;
                Ok::<_, TournamentChangeError>(t.start()?)
            })
            .await
            .unwrap();
        let read = storage.tournament(t.id()).await.unwrap();
        assert_eq!(read.status(), TournamentStatus::Started);

        let changed = TournamentSettings::new(SettingsInput {
            bye_points: ByePoints::One,
            ..SettingsInput {
                mixed_games: false,
                chess960: None,
                name: "A".into(),
                place: None,
                start_date: "2026-12-05".parse().unwrap(),
                end_date: "2026-12-07".parse().unwrap(),
                time_control: TimeControl::Rapid,
                time_control_text: None,
                pairing_system: PairingSystem::DoubleRoundRobin,
                double_round_robin_order: DoubleRoundRobinOrder::PlainBerger,
                bye_points: ByePoints::Half,
                tiebreaks: vec![],
                swiss: Default::default(),
                rated_locally: true,
            }
        })
        .unwrap();
        let result = storage
            .update_tournament(t.id(), |t, _| {
                Ok::<_, TournamentChangeError>(t.update_settings(changed)?)
            })
            .await;
        assert!(matches!(
            result,
            Err(TournamentChangeError::Domain(
                TournamentError::SettingsFixedAfterStart
            ))
        ));
    }

    #[tokio::test]
    async fn a_started_tournament_switches_to_checkers() {
        let storage = Storage::in_memory().await.unwrap();
        let t = storage
            .create_tournament(&settings("Šaškės"))
            .await
            .unwrap();
        add_all(&storage, t.id(), &players(&storage, 3).await).await;
        storage
            .update_tournament(t.id(), |t, _| {
                t.assign_start_numbers(SeedingRequest::ByRating)?;
                Ok::<_, TournamentChangeError>(t.start()?)
            })
            .await
            .unwrap();
        let read = storage.tournament(t.id()).await.unwrap();
        let s = read.settings();
        let checkers = TournamentSettings::new(SettingsInput {
            mixed_games: false,
            chess960: None,
            name: s.name().into(),
            place: s.place().map(Into::into),
            start_date: s.start_date(),
            end_date: s.end_date(),
            time_control: TimeControl::Checkers,
            time_control_text: s.time_control_text().map(Into::into),
            pairing_system: s.pairing_system(),
            double_round_robin_order: s.double_round_robin_order(),
            bye_points: s.bye_points(),
            tiebreaks: s.tiebreaks().as_slice().to_vec(),
            swiss: s.swiss(),
            rated_locally: s.rated_locally(),
        })
        .unwrap();
        storage
            .update_tournament(t.id(), |t, _| {
                Ok::<_, TournamentChangeError>(t.update_settings(checkers)?)
            })
            .await
            .unwrap();
        let read = storage.tournament(t.id()).await.unwrap();
        assert_eq!(read.settings().time_control(), TimeControl::Checkers);
        assert_eq!(read.status(), TournamentStatus::Started);
    }

    #[tokio::test]
    async fn players_in_a_tournament_cant_be_deleted() {
        let storage = Storage::in_memory().await.unwrap();
        let t = storage.create_tournament(&settings("A")).await.unwrap();
        let players = players(&storage, 2).await;
        add_all(&storage, t.id(), &players).await;
        let err = storage.delete_player(players[0].id).await.unwrap_err();
        assert!(matches!(err, StorageError::PlayerInUse), "{err:?}");

        // Deleting the (draft) tournament frees the player.
        storage.delete_tournament(t.id()).await.unwrap();
        storage.delete_player(players[0].id).await.unwrap();
        assert!(matches!(
            storage.tournament(t.id()).await,
            Err(StorageError::TournamentNotFound)
        ));
        assert!(matches!(
            storage.delete_tournament(t.id()).await,
            Err(StorageError::TournamentNotFound)
        ));
    }

    #[tokio::test]
    async fn confirmed_k_factors_are_saved() {
        let storage = Storage::in_memory().await.unwrap();
        let t = storage.create_tournament(&settings("A")).await.unwrap();
        let players = players(&storage, 2).await;
        add_all(&storage, t.id(), &players).await;
        let entry = storage.tournament(t.id()).await.unwrap().players()[1].id;
        let k = duelio_domain::KFactor::new(40).unwrap();
        storage
            .update_tournament(t.id(), |t, _| {
                Ok::<_, TournamentChangeError>(t.set_k_factor(entry, Some(k))?)
            })
            .await
            .unwrap();
        let read = storage.tournament(t.id()).await.unwrap();
        assert_eq!(read.player(entry).unwrap().k_factor, Some(k));
        assert_eq!(read.players()[0].k_factor, None);
    }

    #[tokio::test]
    async fn checkers_tournaments_get_local_ratings_not_chess_ones() {
        let storage = Storage::in_memory().await.unwrap();
        // Rapid-rated players only: in checkers they start at the club default.
        let players = players(&storage, 2).await;
        let checkers = storage
            .create_tournament(
                &TournamentSettings::new(SettingsInput {
                    mixed_games: false,
                    chess960: None,
                    name: "Šaškės".into(),
                    place: None,
                    start_date: "2026-12-05".parse().unwrap(),
                    end_date: "2026-12-05".parse().unwrap(),
                    time_control: TimeControl::Checkers,
                    time_control_text: None,
                    pairing_system: PairingSystem::SingleRoundRobin,
                    double_round_robin_order: DoubleRoundRobinOrder::PlainBerger,
                    bye_points: ByePoints::One,
                    tiebreaks: vec![],
                    swiss: Default::default(),
                    rated_locally: true,
                })
                .unwrap(),
            )
            .await
            .unwrap();
        add_all(&storage, checkers.id(), &players).await;
        let t = storage.tournament(checkers.id()).await.unwrap();
        let shown = t.details();
        for p in shown.tournament.players() {
            assert_eq!(p.ratings.standard.map(Rating::get), Some(1200));
            assert_eq!(t.rating_of(p).map(Rating::get), Some(1200));
        }
        // Chess tournaments keep the FIDE ratings.
        let chess = storage
            .create_tournament(&settings("Greitieji"))
            .await
            .unwrap();
        add_all(&storage, chess.id(), &players).await;
        let t = storage.tournament(chess.id()).await.unwrap();
        assert_eq!(t.rating_of(&t.players()[0]).map(Rating::get), Some(1510));
    }

    #[tokio::test]
    async fn chess960_positions_are_saved_and_fixed_once_closed() {
        use duelio_domain::{BoardPairing, GameResult, RoundPairings, StartPosition};
        let storage = Storage::in_memory().await.unwrap();
        let players = players(&storage, 2).await;
        let position = |n| StartPosition::new(n).unwrap();
        let of = |same_position| {
            TournamentSettings::new(SettingsInput {
                chess960: Some(Chess960Settings { same_position }),
                pairing_system: PairingSystem::DoubleRoundRobin,
                ..settings("Fišerio šachmatai").input()
            })
            .unwrap()
        };
        let same = storage
            .create_tournament(&of(Some(position(0))))
            .await
            .unwrap();
        let read = storage.tournament(same.id()).await.unwrap();
        assert_eq!(read.settings(), &of(Some(position(0))));

        let t = storage.create_tournament(&of(None)).await.unwrap();
        add_all(&storage, t.id(), &players).await;
        storage
            .update_tournament(t.id(), |t, _| {
                t.assign_start_numbers(SeedingRequest::ByRating)?;
                t.start()?;
                let (white, black) = (t.players()[0].id, t.players()[1].id);
                t.add_round(RoundPairings {
                    games: vec![BoardPairing { white, black }],
                    bye: None,
                })?;
                t.use_drawn_position(1, position(959))?;
                t.publish_round(1)?;
                t.set_result(1, 1, Some(GameResult::Draw))?;
                t.close_round(1)?;
                Ok::<_, TournamentChangeError>(())
            })
            .await
            .unwrap();
        let read = storage.tournament(t.id()).await.unwrap();
        assert_eq!(read.settings(), &of(None));
        assert_eq!(read.round(1).unwrap().start_position(), Some(position(959)));
        // The database itself refuses to change a closed round's position.
        assert!(
            sqlx::query("UPDATE rounds SET start_position = 1 WHERE tournament_id = ?")
                .bind(t.id().0)
                .execute(&storage.pool)
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn chess_and_checkers_boards_are_saved_and_fixed_once_closed() {
        use duelio_domain::{BoardPairing, GameKind, GameResult, RoundPairings};
        let storage = Storage::in_memory().await.unwrap();
        let players = players(&storage, 2).await;
        let mixed = TournamentSettings::new(SettingsInput {
            mixed_games: true,
            chess960: None,
            pairing_system: PairingSystem::DoubleRoundRobin,
            ..settings("Šachmatai ir šaškės").input()
        })
        .unwrap();
        let t = storage.create_tournament(&mixed).await.unwrap();
        add_all(&storage, t.id(), &players).await;
        storage
            .update_tournament(t.id(), |t, _| {
                t.assign_start_numbers(SeedingRequest::ByRating)?;
                t.start()?;
                let (a, b) = (t.players()[0].id, t.players()[1].id);
                t.add_round(RoundPairings {
                    games: vec![BoardPairing { white: a, black: b }],
                    bye: None,
                })?;
                t.set_game_kind(1, 1, GameKind::Checkers)?;
                t.publish_round(1)?;
                t.set_result(1, 1, Some(GameResult::Draw))?;
                Ok::<_, TournamentChangeError>(t.close_round(1)?)
            })
            .await
            .unwrap();
        let read = storage.tournament(t.id()).await.unwrap();
        assert!(read.settings().mixed_games());
        assert_eq!(read.round(1).unwrap().games()[0].kind, GameKind::Checkers);
        // Mixed tournaments get local checkers ratings, and their average is used.
        assert!(read.checkers_rating_of(&read.players()[0]).is_some());

        // The database refuses to change a closed round's game.
        let refused = sqlx::query("UPDATE games SET game = 'chess'")
            .execute(&storage.pool)
            .await;
        assert!(refused.is_err());
    }

    #[tokio::test]
    async fn drafts_follow_player_edits_and_started_tournaments_sync_names_on_request() {
        let storage = Storage::in_memory().await.unwrap();
        let players = players(&storage, 3).await;
        let draft = storage
            .create_tournament(&settings("Juodraštis"))
            .await
            .unwrap();
        add_all(&storage, draft.id(), &players).await;
        let started = storage
            .create_tournament(&settings("Vyksta"))
            .await
            .unwrap();
        add_all(&storage, started.id(), &players).await;
        storage
            .update_tournament(started.id(), |t, _| {
                t.assign_start_numbers(SeedingRequest::ByRating)?;
                Ok::<_, TournamentChangeError>(t.start()?)
            })
            .await
            .unwrap();
        let entry = |t: &Tournament| {
            t.players()
                .iter()
                .find(|e| e.player_id == players[0].id)
                .unwrap()
                .clone()
        };
        let started_before = entry(&storage.tournament(started.id()).await.unwrap());

        // A typo fixed in the player list, with a new rating.
        let fixed = PlayerDetails::new(PlayerInput {
            surname: "Ona".into(),
            first_name: "Klauda".into(),
            fide_id: Some(1),
            rapid_rating: Some(1999),
            city: Some("Skuodas".into()),
            club: Some("ŠK Bokštas".into()),
            birth_year: Some(2012),
            sex: Some(Sex::Female),
            ..Default::default()
        })
        .unwrap();
        storage.update_player(players[0].id, &fixed).await.unwrap();

        // The draft follows: name and rating.
        let d = entry(&storage.tournament(draft.id()).await.unwrap());
        assert_eq!(
            (d.surname.as_str(), d.first_name.as_str()),
            ("Ona", "Klauda")
        );
        assert_eq!(d.ratings.rapid.map(Rating::get), Some(1999));
        // The started tournament keeps its copy...
        assert_eq!(
            entry(&storage.tournament(started.id()).await.unwrap()),
            started_before
        );

        // ...and lists the difference, only there.
        let diffs = storage.entry_name_differences(None, None).await.unwrap();
        assert_eq!(diffs.len(), 1);
        assert_eq!(diffs[0].tournament, started.id());
        assert_eq!(diffs[0].tournament_name, "Vyksta");
        assert_eq!(diffs[0].status, TournamentStatus::Started);
        assert_eq!(diffs[0].entry_surname, "Žaidėjas 1");
        assert_eq!(diffs[0].surname, "Ona");
        assert_eq!(diffs[0].entry_city, None);
        assert_eq!(diffs[0].city.as_deref(), Some("Skuodas"));
        assert_eq!(diffs[0].club.as_deref(), Some("ŠK Bokštas"));
        assert_eq!(
            (diffs[0].entry_birth_year, diffs[0].entry_sex),
            (None, None)
        );
        assert_eq!(
            (diffs[0].birth_year, diffs[0].sex),
            (Some(2012), Some(Sex::Female))
        );
        assert_eq!(
            storage
                .entry_name_differences(Some(players[1].id), None)
                .await
                .unwrap(),
            vec![]
        );
        assert_eq!(
            storage
                .entry_name_differences(None, Some(draft.id()))
                .await
                .unwrap(),
            vec![]
        );

        // Syncing takes who the player is: rating and start number stay.
        let synced = storage
            .sync_entry_names(&[EntryRef {
                tournament: started.id(),
                player: players[0].id,
            }])
            .await
            .unwrap();
        assert_eq!(synced, 1);
        let s = entry(&storage.tournament(started.id()).await.unwrap());
        assert_eq!(
            (s.surname.as_str(), s.first_name.as_str()),
            ("Ona", "Klauda")
        );
        assert_eq!(
            (s.city.as_deref(), s.club.as_deref()),
            (Some("Skuodas"), Some("ŠK Bokštas"))
        );
        assert_eq!((s.birth_year, s.sex), (Some(2012), Some(Sex::Female)));
        assert_eq!(s.ratings, started_before.ratings);
        assert_eq!(s.k_factor, started_before.k_factor);
        assert_eq!(s.start_number, started_before.start_number);
        assert_eq!(
            storage.tournament(started.id()).await.unwrap().status(),
            TournamentStatus::Started
        );
        assert_eq!(
            storage.entry_name_differences(None, None).await.unwrap(),
            vec![]
        );

        // A new club alone is a difference too.
        let d = &players[1].details;
        let club_only = PlayerDetails::new(PlayerInput {
            surname: d.surname().into(),
            first_name: d.first_name().into(),
            club: Some("ŠK Vilnius".into()),
            ..Default::default()
        })
        .unwrap();
        storage
            .update_player(players[1].id, &club_only)
            .await
            .unwrap();
        let diffs = storage.entry_name_differences(None, None).await.unwrap();
        assert_eq!(diffs.len(), 1);
        assert_eq!(diffs[0].player, players[1].id);
        assert_eq!(diffs[0].entry_club, None);
        assert_eq!(diffs[0].club.as_deref(), Some("ŠK Vilnius"));
    }
}
