-- Marathons: series of tournaments with one combined standings table (spec §7a).
CREATE TABLE marathons (
    id          INTEGER PRIMARY KEY NOT NULL,
    name        TEXT NOT NULL CHECK (name <> ''),
    scoring     TEXT NOT NULL CHECK (scoring IN ('points', 'placePoints')),
    -- UTC, ISO 8601.
    created_at  TEXT NOT NULL
) STRICT;

-- Points for each final place (1 = first); places without a row get 0.
CREATE TABLE marathon_place_points (
    marathon_id  INTEGER NOT NULL REFERENCES marathons (id) ON DELETE CASCADE,
    place        INTEGER NOT NULL CHECK (place >= 1),
    points       INTEGER NOT NULL CHECK (points BETWEEN 0 AND 1000),
    PRIMARY KEY (marathon_id, place)
) STRICT;

-- The marathon's stages, in the order added. A tournament may be in several
-- marathons; deleting it removes it from them.
CREATE TABLE marathon_tournaments (
    marathon_id    INTEGER NOT NULL REFERENCES marathons (id) ON DELETE CASCADE,
    tournament_id  INTEGER NOT NULL REFERENCES tournaments (id) ON DELETE CASCADE,
    position       INTEGER NOT NULL CHECK (position >= 1),
    PRIMARY KEY (marathon_id, tournament_id)
) STRICT;

CREATE INDEX marathon_tournaments_tournament ON marathon_tournaments (tournament_id);
