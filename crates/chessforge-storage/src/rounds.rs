//! Rounds, games, corrections and withdrawals of one tournament.
//!
//! Closed rounds are never rewritten: only open rounds' games are saved, and
//! corrections and withdrawals are only ever added. Database triggers back this up.

use std::collections::HashMap;

use chessforge_domain::{
    Absence, Correction, Game, Round, RoundStatus, Tournament, TournamentId, TournamentPlayerId,
    UtcTimestamp, Withdrawal,
};
use sqlx::SqliteConnection;

use crate::StorageError;
use crate::codes::{
    absence_kind_code, absence_kind_from_code, result_code, result_from_code, round_status_code,
    round_status_from_code, treatment_code, treatment_from_code,
};

/// Reads a tournament's rounds (in order) and withdrawals.
pub(crate) async fn load(
    conn: &mut SqliteConnection,
    id: TournamentId,
) -> Result<(Vec<Round>, Vec<Withdrawal>), StorageError> {
    let invalid = || StorageError::InvalidTournament { id: id.0 };
    let round_rows = sqlx::query!(
        "SELECT id, number, status, bye_player_id FROM rounds WHERE tournament_id = ? ORDER BY number",
        id.0
    )
    .fetch_all(&mut *conn)
    .await?;

    let mut rounds = Vec::with_capacity(round_rows.len());
    for row in round_rows {
        let games = sqlx::query!(
            "SELECT board, white_id, black_id, result FROM games WHERE round_id = ? ORDER BY board",
            row.id
        )
        .fetch_all(&mut *conn)
        .await?;
        // Boards must be 1, 2, 3…: a game's board is its position.
        if games.iter().zip(1i64..).any(|(g, n)| g.board != n) {
            return Err(invalid());
        }
        let games = games
            .into_iter()
            .map(|g| {
                Ok(Game {
                    white: TournamentPlayerId(g.white_id),
                    black: TournamentPlayerId(g.black_id),
                    result: g
                        .result
                        .map(|r| result_from_code(&r).ok_or_else(invalid))
                        .transpose()?,
                })
            })
            .collect::<Result<Vec<_>, StorageError>>()?;

        let corrections = sqlx::query!(
            "SELECT board, previous, corrected, reason, at FROM corrections WHERE round_id = ? ORDER BY id",
            row.id
        )
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .map(|c| {
            Ok(Correction {
                board: u16::try_from(c.board).map_err(|_| invalid())?,
                previous: result_from_code(&c.previous).ok_or_else(invalid)?,
                corrected: result_from_code(&c.corrected).ok_or_else(invalid)?,
                reason: c.reason,
                at: c.at.parse().map_err(|_| invalid())?,
            })
        })
        .collect::<Result<Vec<_>, StorageError>>()?;

        let absences = sqlx::query!(
            "SELECT player_id, kind FROM round_absences WHERE round_id = ? ORDER BY rowid",
            row.id
        )
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .map(|a| {
            Ok(Absence {
                player: TournamentPlayerId(a.player_id),
                kind: absence_kind_from_code(&a.kind).ok_or_else(invalid)?,
            })
        })
        .collect::<Result<Vec<_>, StorageError>>()?;

        rounds.push(
            Round::from_parts(
                u16::try_from(row.number).map_err(|_| invalid())?,
                round_status_from_code(&row.status).ok_or_else(invalid)?,
                games,
                row.bye_player_id.map(TournamentPlayerId),
                corrections,
            )
            .with_absences(absences),
        );
    }

    let withdrawals = sqlx::query!(
        "SELECT player_id, treatment, from_round FROM withdrawals WHERE tournament_id = ? ORDER BY rowid",
        id.0
    )
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .map(|w| {
        Ok(Withdrawal {
            player: TournamentPlayerId(w.player_id),
            treatment: treatment_from_code(&w.treatment).ok_or_else(invalid)?,
            from_round: u16::try_from(w.from_round).map_err(|_| invalid())?,
        })
    })
    .collect::<Result<Vec<_>, StorageError>>()?;

    Ok((rounds, withdrawals))
}

/// Saves what may have changed: open rounds (games, absences, status, bye), new
/// corrections and new withdrawals.
pub(crate) async fn save(conn: &mut SqliteConnection, t: &Tournament) -> Result<(), StorageError> {
    let tournament_id = t.id().0;

    // Withdrawals never change once recorded.
    for w in t.withdrawals() {
        let treatment = treatment_code(w.treatment);
        sqlx::query!(
            r#"
            INSERT INTO withdrawals (tournament_id, player_id, treatment, from_round)
            VALUES (?, ?, ?, ?)
            ON CONFLICT (tournament_id, player_id) DO NOTHING
            "#,
            tournament_id,
            w.player.0,
            treatment,
            w.from_round
        )
        .execute(&mut *conn)
        .await?;
    }

    let stored: HashMap<i64, (i64, String)> = sqlx::query!(
        "SELECT id, number, status FROM rounds WHERE tournament_id = ?",
        tournament_id
    )
    .fetch_all(&mut *conn)
    .await?
    .into_iter()
    .map(|r| (r.number, (r.id, r.status)))
    .collect();

    for round in t.rounds() {
        let number = i64::from(round.number());
        let bye = round.bye().map(|b| b.0);
        let status = round_status_code(round.status());
        let (round_id, was_closed) = match stored.get(&number) {
            Some((id, status)) => (*id, status == round_status_code(RoundStatus::Closed)),
            None => {
                // New rounds start pending; the status is set after the games.
                let pending = round_status_code(RoundStatus::Pending);
                let id = sqlx::query_scalar!(
                    r#"
                    INSERT INTO rounds (tournament_id, number, status, bye_player_id)
                    VALUES (?, ?, ?, ?)
                    RETURNING id AS "id!: i64"
                    "#,
                    tournament_id,
                    number,
                    pending,
                    bye
                )
                .fetch_one(&mut *conn)
                .await?;
                (id, false)
            }
        };

        if !was_closed {
            sqlx::query!("DELETE FROM games WHERE round_id = ?", round_id)
                .execute(&mut *conn)
                .await?;
            for (board, game) in (1i64..).zip(round.games()) {
                let result = game.result.map(result_code);
                sqlx::query!(
                    r#"
                    INSERT INTO games (round_id, board, white_id, black_id, result)
                    VALUES (?, ?, ?, ?, ?)
                    "#,
                    round_id,
                    board,
                    game.white.0,
                    game.black.0,
                    result
                )
                .execute(&mut *conn)
                .await?;
            }
            sqlx::query!("DELETE FROM round_absences WHERE round_id = ?", round_id)
                .execute(&mut *conn)
                .await?;
            for absence in round.absences() {
                let kind = absence_kind_code(absence.kind);
                sqlx::query!(
                    "INSERT INTO round_absences (round_id, player_id, kind) VALUES (?, ?, ?)",
                    round_id,
                    absence.player.0,
                    kind
                )
                .execute(&mut *conn)
                .await?;
            }
            sqlx::query!(
                "UPDATE rounds SET status = ?, bye_player_id = ? WHERE id = ?",
                status,
                bye,
                round_id
            )
            .execute(&mut *conn)
            .await?;
        }

        // Corrections are only added: write the ones past those stored.
        let saved = sqlx::query_scalar!(
            r#"SELECT COUNT(*) AS "count!: i64" FROM corrections WHERE round_id = ?"#,
            round_id
        )
        .fetch_one(&mut *conn)
        .await?;
        let saved = usize::try_from(saved).unwrap_or(usize::MAX);
        for c in round.corrections().iter().skip(saved) {
            let (previous, corrected) = (result_code(c.previous), result_code(c.corrected));
            let at = c.at.as_str();
            sqlx::query!(
                r#"
                INSERT INTO corrections (round_id, board, previous, corrected, reason, at)
                VALUES (?, ?, ?, ?, ?, ?)
                "#,
                round_id,
                c.board,
                previous,
                corrected,
                c.reason,
                at
            )
            .execute(&mut *conn)
            .await?;
        }
    }
    Ok(())
}

/// The current time in UTC, from SQLite's clock (the domain never reads one).
pub(crate) async fn now(conn: &mut SqliteConnection) -> Result<UtcTimestamp, StorageError> {
    let now =
        sqlx::query_scalar!(r#"SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now') AS "now!: String""#)
            .fetch_one(&mut *conn)
            .await?;
    now.parse()
        .map_err(|_| StorageError::InvalidTournament { id: 0 })
}

#[cfg(test)]
mod tests {
    use chessforge_domain::{
        BoardPairing, ByePoints, DoubleRoundRobinOrder, GameResult, PairingSystem, PlayerDetails,
        PlayerInput, RoundPairings, SeedingRequest, SettingsInput, SwissSettings, TimeControl,
        TournamentError, TournamentSettings, TournamentStatus, WithdrawalTreatment,
    };

    use crate::{ChangeContext, Storage};

    use super::*;

    #[derive(Debug)]
    #[allow(dead_code)] // the payloads are only read through Debug
    enum Error {
        Storage(StorageError),
        Domain(TournamentError),
    }
    impl From<StorageError> for Error {
        fn from(e: StorageError) -> Self {
            Self::Storage(e)
        }
    }
    impl From<TournamentError> for Error {
        fn from(e: TournamentError) -> Self {
            Self::Domain(e)
        }
    }

    /// A started 5-player round-robin, plus its start-numbered entry IDs.
    async fn started(storage: &Storage) -> (Tournament, Vec<TournamentPlayerId>) {
        started_with(storage, PairingSystem::SingleRoundRobin).await
    }

    /// A started 5-player tournament (5 rounds if Swiss), plus its entry IDs.
    async fn started_with(
        storage: &Storage,
        system: PairingSystem,
    ) -> (Tournament, Vec<TournamentPlayerId>) {
        let settings = TournamentSettings::new(SettingsInput {
            name: "Rudens turnyras".into(),
            place: None,
            start_date: "2026-12-05".parse().unwrap(),
            end_date: "2026-12-06".parse().unwrap(),
            time_control: TimeControl::Rapid,
            time_control_text: None,
            pairing_system: system,
            double_round_robin_order: DoubleRoundRobinOrder::FideRecommended,
            bye_points: ByePoints::One,
            tiebreaks: vec![],
            swiss: SwissSettings {
                rounds: 5,
                ..Default::default()
            },
            rated_locally: true,
        })
        .unwrap();
        let t = storage.create_tournament(&settings).await.unwrap();
        let mut players = Vec::new();
        for n in 1..=5u16 {
            let details = PlayerDetails::new(PlayerInput {
                surname: format!("Žaidėjas {n}"),
                first_name: "Ąžuolas".into(),
                rapid_rating: Some(2000 - n * 10),
                ..Default::default()
            })
            .unwrap();
            players.push(storage.create_player(&details).await.unwrap());
        }
        let (_, t) = storage
            .update_tournament(t.id(), |t, ctx: &mut ChangeContext| {
                for p in &players {
                    t.add_player(ctx.allocate(), p)?;
                }
                t.assign_start_numbers(SeedingRequest::ByRating)?;
                t.start()?;
                Ok::<_, Error>(())
            })
            .await
            .unwrap();
        let mut ids: Vec<_> = t.players().to_vec();
        ids.sort_by_key(|p| p.start_number);
        (t, ids.into_iter().map(|p| p.id).collect())
    }

    /// Round `r` (0-based) of a 5-player round-robin by the circle method; slot 5 is the bye.
    fn pairings(ids: &[TournamentPlayerId], r: usize) -> RoundPairings {
        let slots = 6;
        let at = |i: usize| {
            if i == 0 {
                0
            } else {
                (i - 1 + r) % (slots - 1) + 1
            }
        };
        let mut games = Vec::new();
        let mut bye = None;
        for i in 0..slots / 2 {
            let (a, b) = (at(i), at(slots - 1 - i));
            match (ids.get(a), ids.get(b)) {
                (Some(&white), Some(&black)) => games.push(BoardPairing { white, black }),
                (Some(&p), None) | (None, Some(&p)) => bye = Some(p),
                (None, None) => {}
            }
        }
        RoundPairings { games, bye }
    }

    /// Applies `change` in memory and through storage; the stored tournament must
    /// equal the one changed in memory.
    async fn step(
        storage: &Storage,
        mirror: &mut Tournament,
        change: impl Fn(&mut Tournament, &mut ChangeContext) -> Result<(), Error>,
    ) {
        let (now, _) = storage
            .update_tournament(mirror.id(), |t, ctx| {
                let now = ctx.now();
                change(t, ctx)?;
                Ok::<_, Error>(now)
            })
            .await
            .unwrap();
        let mut ctx = ChangeContext {
            next: 1_000_000,
            now,
        };
        change(mirror, &mut ctx).unwrap();
        assert_eq!(&storage.tournament(mirror.id()).await.unwrap(), mirror);
    }

    #[tokio::test]
    async fn a_whole_tournament_round_trips_through_storage() {
        use GameResult::*;
        let storage = Storage::in_memory().await.unwrap();
        let (mut t, ids) = started(&storage).await;
        let results = [WhiteWin, Draw, BlackWin, WhiteForfeitWin];
        for r in 0..5u16 {
            let round = r + 1;
            let p = pairings(&ids, usize::from(r));
            step(&storage, &mut t, |t, _| {
                Ok(t.add_round(p.clone()).map(|_| ())?)
            })
            .await;
            if round == 1 {
                step(&storage, &mut t, |t, _| {
                    t.move_board(1, 2, 1)?;
                    Ok(t.swap_colors(1, 1)?)
                })
                .await;
            }
            step(&storage, &mut t, |t, _| Ok(t.publish_round(round)?)).await;
            if round == 3 {
                // The last start number withdraws; the rest of their games are forfeited.
                let last = ids[4];
                step(&storage, &mut t, |t, _| {
                    Ok(t.withdraw(last, WithdrawalTreatment::ForfeitRemaining)
                        .map(|_| ())?)
                })
                .await;
            }
            let boards = t.round(round).unwrap().games().len();
            for board in 1..=boards as u16 {
                if t.round(round)
                    .unwrap()
                    .game(board)
                    .unwrap()
                    .result
                    .is_none()
                {
                    let result = results[usize::from(board + r) % results.len()];
                    step(&storage, &mut t, |t, _| {
                        Ok(t.set_result(round, board, Some(result))?)
                    })
                    .await;
                }
            }
            step(&storage, &mut t, |t, _| Ok(t.close_round(round)?)).await;
            if round == 2 {
                step(&storage, &mut t, |t, ctx| {
                    let current = t.round(1).unwrap().result(1).unwrap();
                    let corrected = if current == Draw { WhiteWin } else { Draw };
                    Ok(t.correct_result(1, 1, corrected, "Wrong slip", ctx.now())
                        .map(|_| ())?)
                })
                .await;
            }
        }
        let read = storage.tournament(t.id()).await.unwrap();
        assert_eq!(read.status(), TournamentStatus::Finished);
        assert_eq!(read.rounds().len(), 5);
        assert_eq!(read.withdrawals().len(), 1);
        assert_eq!(read.round(1).unwrap().corrections().len(), 1);
        assert_eq!(read.standings().unwrap(), t.standings().unwrap());
    }

    #[tokio::test]
    async fn closed_rounds_cannot_be_changed_in_the_database() {
        let storage = Storage::in_memory().await.unwrap();
        let (mut t, ids) = started(&storage).await;
        let p = pairings(&ids, 0);
        step(&storage, &mut t, |t, _| {
            Ok(t.add_round(p.clone()).map(|_| ())?)
        })
        .await;
        step(&storage, &mut t, |t, _| {
            t.publish_round(1)?;
            t.set_result(1, 1, Some(GameResult::Draw))?;
            t.set_result(1, 2, Some(GameResult::WhiteWin))?;
            t.close_round(1)?;
            let at = "2026-12-05T12:00:00Z".parse().unwrap();
            Ok(t.correct_result(1, 1, GameResult::BlackWin, "Slip", at)
                .map(|_| ())?)
        })
        .await;

        let pool = &storage.pool;
        let refused = [
            "UPDATE games SET result = 'blackWin' WHERE board = 2",
            "DELETE FROM games WHERE board = 2",
            "INSERT INTO games (round_id, board, white_id, black_id) \
             SELECT id, 9, bye_player_id, bye_player_id FROM rounds",
            "UPDATE rounds SET status = 'published'",
            "UPDATE corrections SET reason = 'Other'",
            "DELETE FROM corrections",
        ];
        for sql in refused {
            let err = sqlx::query(sql).execute(pool).await.unwrap_err();
            assert!(err.to_string().contains("immutable"), "{sql}: {err}");
        }
        assert_eq!(storage.tournament(t.id()).await.unwrap(), t);
    }

    #[tokio::test]
    async fn a_started_tournament_with_closed_rounds_can_be_deleted_whole() {
        let storage = Storage::in_memory().await.unwrap();
        let (mut t, ids) = started(&storage).await;
        let other = started(&storage).await.0;
        let p = pairings(&ids, 0);
        step(&storage, &mut t, |t, _| {
            t.add_round(p.clone())?;
            t.publish_round(1)?;
            t.set_result(1, 1, Some(GameResult::Draw))?;
            t.set_result(1, 2, Some(GameResult::WhiteWin))?;
            t.close_round(1)?;
            let at = "2026-12-05T12:00:00Z".parse().unwrap();
            t.correct_result(1, 1, GameResult::BlackWin, "Slip", at)?;
            Ok(t.withdraw(ids[0], WithdrawalTreatment::ForfeitRemaining)
                .map(|_| ())?)
        })
        .await;

        storage.delete_tournament(t.id()).await.unwrap();
        assert!(matches!(
            storage.tournament(t.id()).await,
            Err(StorageError::TournamentNotFound)
        ));
        let pool = &storage.pool;
        // Nothing of the deleted tournament is left behind.
        for sql in [
            "SELECT COUNT(*) FROM rounds WHERE tournament_id NOT IN (SELECT id FROM tournaments)",
            "SELECT COUNT(*) FROM games WHERE round_id NOT IN (SELECT id FROM rounds)",
            "SELECT COUNT(*) FROM corrections WHERE round_id NOT IN (SELECT id FROM rounds)",
            "SELECT COUNT(*) FROM withdrawals \
             WHERE tournament_id NOT IN (SELECT id FROM tournaments)",
            "SELECT COUNT(*) FROM tournament_players \
             WHERE tournament_id NOT IN (SELECT id FROM tournaments)",
        ] {
            let left: i64 = sqlx::query_scalar(sql).fetch_one(pool).await.unwrap();
            assert_eq!(left, 0, "{sql}");
        }
        // The other tournament is untouched, and the players are free again.
        assert_eq!(storage.tournament(other.id()).await.unwrap(), other);
        assert_eq!(
            storage.tournament_summaries().await.unwrap().len(),
            1,
            "only the other tournament is left"
        );
    }

    #[tokio::test]
    async fn closed_rounds_stay_protected_outside_a_tournament_delete() {
        let storage = Storage::in_memory().await.unwrap();
        let (mut t, ids) = started(&storage).await;
        let p = pairings(&ids, 0);
        step(&storage, &mut t, |t, _| {
            t.add_round(p.clone())?;
            t.publish_round(1)?;
            t.set_result(1, 1, Some(GameResult::Draw))?;
            t.set_result(1, 2, Some(GameResult::WhiteWin))?;
            t.close_round(1)?;
            let at = "2026-12-05T12:00:00Z".parse().unwrap();
            Ok(t.correct_result(1, 1, GameResult::BlackWin, "Slip", at)
                .map(|_| ())?)
        })
        .await;
        // Deleting another tournament leaves this one's closed round protected.
        let other = started(&storage).await.0;
        storage.delete_tournament(other.id()).await.unwrap();
        let pool = &storage.pool;
        for sql in ["DELETE FROM games", "DELETE FROM corrections"] {
            let err = sqlx::query(sql).execute(pool).await.unwrap_err();
            assert!(err.to_string().contains("immutable"), "{sql}: {err}");
        }
        assert_eq!(storage.tournament(t.id()).await.unwrap(), t);
    }

    #[tokio::test]
    async fn absences_round_trip_and_are_protected_once_closed() {
        use chessforge_domain::{Absence, AbsenceKind};
        let storage = Storage::in_memory().await.unwrap();
        let (mut t, ids) = started_with(&storage, PairingSystem::SwissDutch).await;
        let pairings = RoundPairings {
            games: vec![
                BoardPairing {
                    white: ids[0],
                    black: ids[3],
                },
                BoardPairing {
                    white: ids[1],
                    black: ids[2],
                },
            ],
            bye: None,
        };
        let absences = vec![Absence {
            player: ids[4],
            kind: AbsenceKind::HalfPointBye,
        }];
        step(&storage, &mut t, |t, _| {
            Ok(
                t.add_round_with_absences(pairings.clone(), absences.clone())
                    .map(|_| ())?,
            )
        })
        .await;
        assert_eq!(
            storage
                .tournament(t.id())
                .await
                .unwrap()
                .round(1)
                .unwrap()
                .absences(),
            absences
        );
        step(&storage, &mut t, |t, _| {
            t.publish_round(1)?;
            t.set_result(1, 1, Some(GameResult::Draw))?;
            t.set_result(1, 2, Some(GameResult::WhiteWin))?;
            Ok(t.close_round(1)?)
        })
        .await;

        let pool = &storage.pool;
        for sql in [
            "UPDATE round_absences SET kind = 'zeroPointBye'",
            "DELETE FROM round_absences",
            "INSERT INTO round_absences (round_id, player_id, kind) \
             SELECT id, (SELECT MIN(id) FROM tournament_players), 'zeroPointBye' FROM rounds",
        ] {
            let err = sqlx::query(sql).execute(pool).await.unwrap_err();
            assert!(err.to_string().contains("immutable"), "{sql}: {err}");
        }
        assert_eq!(storage.tournament(t.id()).await.unwrap(), t);

        // Deleting the tournament removes them with it.
        storage.delete_tournament(t.id()).await.unwrap();
        let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM round_absences")
            .fetch_one(pool)
            .await
            .unwrap();
        assert_eq!(left, 0);
    }

    #[tokio::test]
    async fn the_change_context_gives_the_current_utc_time() {
        let storage = Storage::in_memory().await.unwrap();
        let (t, _) = started(&storage).await;
        let (now, _) = storage
            .update_tournament(t.id(), |_, ctx| Ok::<_, Error>(ctx.now()))
            .await
            .unwrap();
        assert!(now.as_str().ends_with('Z') && now.as_str().starts_with("20"));
    }
}
