-- no-transaction
-- Swiss tournaments (Dutch system, paired by bbpPairings).
--
-- SQLite can't change a CHECK constraint in place, so `tournaments` and
-- `tournament_tiebreaks` are rebuilt (sqlite.org/lang_altertable.html, "other kinds
-- of table schema changes"). Foreign keys are off while the old tables are
-- dropped, so nothing cascades; legacy_alter_table keeps the RENAME from
-- rewriting the triggers that refer to `tournaments` by name. Every row and ID is
-- copied unchanged.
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
    time_control             TEXT NOT NULL CHECK (time_control IN ('standard', 'rapid', 'blitz')),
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
    updated_at               TEXT NOT NULL
) STRICT;

INSERT INTO tournaments_new (
    id, name, place, start_date, end_date, time_control, time_control_text,
    pairing_system, double_round_robin_order, bye_points, status, seeding_method,
    seeding_seed, created_at, updated_at
)
SELECT
    id, name, place, start_date, end_date, time_control, time_control_text,
    pairing_system, double_round_robin_order, bye_points, status, seeding_method,
    seeding_seed, created_at, updated_at
FROM tournaments;

DROP TABLE tournaments;
ALTER TABLE tournaments_new RENAME TO tournaments;

-- The tiebreak order, one row per tiebreak; now with Buchholz.
CREATE TABLE tournament_tiebreaks_new (
    tournament_id INTEGER NOT NULL REFERENCES tournaments (id) ON DELETE CASCADE,
    position      INTEGER NOT NULL,
    tiebreak      TEXT NOT NULL CHECK (tiebreak IN
        ('directEncounter', 'sonnebornBerger', 'wins', 'gamesWon', 'koya',
         'buchholz', 'buchholzCut1')),
    PRIMARY KEY (tournament_id, position),
    UNIQUE (tournament_id, tiebreak)
) STRICT;

INSERT INTO tournament_tiebreaks_new (tournament_id, position, tiebreak)
SELECT tournament_id, position, tiebreak FROM tournament_tiebreaks;

DROP TABLE tournament_tiebreaks;
ALTER TABLE tournament_tiebreaks_new RENAME TO tournament_tiebreaks;

COMMIT;

PRAGMA legacy_alter_table = OFF;
PRAGMA foreign_keys = ON;
