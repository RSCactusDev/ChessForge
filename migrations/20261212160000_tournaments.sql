-- Tournaments (spec §4). Codes are the domain enums' camelCase names.
CREATE TABLE tournaments (
    id                       INTEGER PRIMARY KEY NOT NULL,
    name                     TEXT NOT NULL,
    place                    TEXT,
    -- YYYY-MM-DD
    start_date               TEXT NOT NULL,
    end_date                 TEXT NOT NULL,
    time_control             TEXT NOT NULL CHECK (time_control IN ('standard', 'rapid', 'blitz')),
    time_control_text        TEXT,
    pairing_system           TEXT NOT NULL
        CHECK (pairing_system IN ('singleRoundRobin', 'doubleRoundRobin')),
    double_round_robin_order TEXT NOT NULL
        CHECK (double_round_robin_order IN ('fideRecommended', 'plainBerger')),
    bye_points               TEXT NOT NULL CHECK (bye_points IN ('zero', 'half', 'one')),
    status                   TEXT NOT NULL CHECK (status IN ('draft', 'started', 'finished')),
    -- How start numbers were assigned; NULL while they aren't.
    seeding_method           TEXT CHECK (seeding_method IN ('byRating', 'random', 'manual')),
    -- The random draw's seed (seeding_method = 'random' only).
    seeding_seed             INTEGER,
    -- UTC, ISO 8601 with milliseconds
    created_at               TEXT NOT NULL,
    updated_at               TEXT NOT NULL
) STRICT;

-- The tiebreak order, one row per tiebreak.
CREATE TABLE tournament_tiebreaks (
    tournament_id INTEGER NOT NULL REFERENCES tournaments (id) ON DELETE CASCADE,
    position      INTEGER NOT NULL,
    tiebreak      TEXT NOT NULL CHECK (tiebreak IN
        ('directEncounter', 'sonnebornBerger', 'wins', 'gamesWon', 'koya')),
    PRIMARY KEY (tournament_id, position),
    UNIQUE (tournament_id, tiebreak)
) STRICT;

-- A player's entry in a tournament: a snapshot of their details when added.
-- ON DELETE RESTRICT: a player who is in a tournament can't be deleted.
CREATE TABLE tournament_players (
    id              INTEGER PRIMARY KEY NOT NULL,
    tournament_id   INTEGER NOT NULL REFERENCES tournaments (id) ON DELETE CASCADE,
    player_id       INTEGER NOT NULL REFERENCES players (id) ON DELETE RESTRICT,
    surname         TEXT NOT NULL,
    first_name      TEXT NOT NULL,
    fide_id         INTEGER,
    standard_rating INTEGER,
    rapid_rating    INTEGER,
    blitz_rating    INTEGER,
    title           TEXT CHECK (title IN ('GM', 'IM', 'FM', 'CM', 'WGM', 'WIM', 'WFM', 'WCM')),
    club            TEXT,
    birth_year      INTEGER,
    sex             TEXT CHECK (sex IN ('male', 'female')),
    start_number    INTEGER,
    k_factor        INTEGER,
    UNIQUE (tournament_id, player_id),
    UNIQUE (tournament_id, start_number)
) STRICT;

CREATE INDEX tournament_players_by_tournament ON tournament_players (tournament_id);
CREATE INDEX tournament_players_by_player ON tournament_players (player_id);
