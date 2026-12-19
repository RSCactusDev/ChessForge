-- no-transaction
-- Checkers (draughts) as a time control, with its own local rating.
--
-- SQLite can't change a CHECK constraint in place, so `tournaments` is rebuilt
-- the same way as in the Swiss migration: foreign keys are off while the old
-- table is dropped, so nothing cascades, and legacy_alter_table keeps the RENAME
-- from rewriting the triggers that refer to `tournaments` by name. Every row and
-- ID is copied unchanged.
PRAGMA foreign_keys = OFF;
PRAGMA legacy_alter_table = ON;

BEGIN;

CREATE TABLE tournaments_new (
    id                       INTEGER PRIMARY KEY NOT NULL,
    name                     TEXT NOT NULL,
    place                    TEXT,
    -- YYYY-MM-DD
    start_date               TEXT NOT NULL,
    end_date                 TEXT NOT NULL,
    time_control             TEXT NOT NULL
        CHECK (time_control IN ('standard', 'rapid', 'blitz', 'checkers')),
    time_control_text        TEXT,
    pairing_system           TEXT NOT NULL
        CHECK (pairing_system IN ('singleRoundRobin', 'doubleRoundRobin', 'swissDutch')),
    double_round_robin_order TEXT NOT NULL
        CHECK (double_round_robin_order IN ('fideRecommended', 'plainBerger')),
    bye_points               TEXT NOT NULL CHECK (bye_points IN ('zero', 'half', 'one')),
    -- Swiss settings (ignored for round-robin).
    swiss_rounds             INTEGER NOT NULL DEFAULT 7 CHECK (swiss_rounds BETWEEN 1 AND 99),
    swiss_first_color        TEXT NOT NULL DEFAULT 'lot'
        CHECK (swiss_first_color IN ('lot', 'white', 'black')),
    swiss_max_half_byes      INTEGER NOT NULL DEFAULT 1 CHECK (swiss_max_half_byes >= 0),
    swiss_no_half_byes_last  INTEGER NOT NULL DEFAULT 2 CHECK (swiss_no_half_byes_last >= 0),
    -- Swiss: the top seed's color in round 1, once decided. Never changes after.
    first_color              TEXT CHECK (first_color IN ('white', 'black')),
    status                   TEXT NOT NULL CHECK (status IN ('draft', 'started', 'finished')),
    -- How start numbers were assigned; NULL while they aren't.
    seeding_method           TEXT CHECK (seeding_method IN ('byRating', 'random', 'manual')),
    -- The random draw's seed (seeding_method = 'random' only).
    seeding_seed             INTEGER,
    -- UTC, ISO 8601 with milliseconds
    created_at               TEXT NOT NULL,
    updated_at               TEXT NOT NULL,
    rated_locally            INTEGER NOT NULL DEFAULT 1 CHECK (rated_locally IN (0, 1))
) STRICT;

INSERT INTO tournaments_new (
    id, name, place, start_date, end_date, time_control, time_control_text,
    pairing_system, double_round_robin_order, bye_points, swiss_rounds,
    swiss_first_color, swiss_max_half_byes, swiss_no_half_byes_last, first_color,
    status, seeding_method, seeding_seed, created_at, updated_at, rated_locally
)
SELECT
    id, name, place, start_date, end_date, time_control, time_control_text,
    pairing_system, double_round_robin_order, bye_points, swiss_rounds,
    swiss_first_color, swiss_max_half_byes, swiss_no_half_byes_last, first_color,
    status, seeding_method, seeding_seed, created_at, updated_at, rated_locally
FROM tournaments;

DROP TABLE tournaments;
ALTER TABLE tournaments_new RENAME TO tournaments;

COMMIT;

PRAGMA legacy_alter_table = OFF;
PRAGMA foreign_keys = ON;
