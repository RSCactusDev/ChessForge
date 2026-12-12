-- The shared player database (spec §3). Names are stored exactly as entered.
CREATE TABLE players (
    id              INTEGER PRIMARY KEY NOT NULL,
    surname         TEXT NOT NULL,
    first_name      TEXT NOT NULL,
    -- Unique when present (SQLite allows several NULLs).
    fide_id         INTEGER UNIQUE,
    standard_rating INTEGER,
    rapid_rating    INTEGER,
    blitz_rating    INTEGER,
    title           TEXT CHECK (title IN ('GM', 'IM', 'FM', 'CM', 'WGM', 'WIM', 'WFM', 'WCM')),
    club            TEXT,
    birth_year      INTEGER,
    sex             TEXT CHECK (sex IN ('male', 'female')),
    -- UTC, ISO 8601 with milliseconds, e.g. 2026-12-12T09:30:00.000Z
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
) STRICT;
