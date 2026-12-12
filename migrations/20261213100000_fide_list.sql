-- FIDE's monthly rating list, for looking players up when adding them.
-- Replaced as a whole by each import; separate from the club's own `players`.
CREATE TABLE fide_players (
    fide_id          INTEGER PRIMARY KEY CHECK (fide_id BETWEEN 1 AND 999999999),
    surname          TEXT NOT NULL,
    first_name       TEXT NOT NULL,
    -- Lower-case "surname first name" without accents (chessforge_domain::search_key).
    search_key       TEXT NOT NULL,
    federation       TEXT NOT NULL,
    sex              TEXT CHECK (sex IN ('male', 'female')),
    title            TEXT CHECK (title IN ('GM', 'IM', 'FM', 'CM', 'WGM', 'WIM', 'WFM', 'WCM')),
    standard_rating  INTEGER CHECK (standard_rating BETWEEN 1 AND 3500),
    rapid_rating     INTEGER CHECK (rapid_rating BETWEEN 1 AND 3500),
    blitz_rating     INTEGER CHECK (blitz_rating BETWEEN 1 AND 3500),
    birth_year       INTEGER,
    inactive         INTEGER NOT NULL CHECK (inactive IN (0, 1))
) STRICT;

CREATE INDEX fide_players_search ON fide_players (search_key);

-- The imported list: one row at most.
CREATE TABLE fide_list_info (
    id           INTEGER PRIMARY KEY CHECK (id = 1),
    file_name    TEXT NOT NULL,
    -- UTC, ISO 8601.
    imported_at  TEXT NOT NULL,
    players      INTEGER NOT NULL CHECK (players >= 0),
    -- Lines that couldn't be read.
    skipped      INTEGER NOT NULL CHECK (skipped >= 0)
) STRICT;
