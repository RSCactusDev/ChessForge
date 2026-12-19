-- Tournaments with groups (spec §4a): an event (e.g. a Christmas cup) made of
-- several groups, each its own tournament. The event only names and orders them.
CREATE TABLE events (
    id          INTEGER PRIMARY KEY NOT NULL,
    name        TEXT NOT NULL CHECK (name <> ''),
    -- UTC, ISO 8601.
    created_at  TEXT NOT NULL
) STRICT;

-- A tournament is in at most one event; deleting it removes its group.
CREATE TABLE event_groups (
    tournament_id  INTEGER PRIMARY KEY NOT NULL REFERENCES tournaments (id) ON DELETE CASCADE,
    event_id       INTEGER NOT NULL REFERENCES events (id) ON DELETE CASCADE,
    name           TEXT NOT NULL CHECK (name <> ''),
    position       INTEGER NOT NULL CHECK (position >= 1)
) STRICT;

CREATE INDEX event_groups_event ON event_groups (event_id, position);

-- An event whose last group's tournament was deleted goes too.
CREATE TRIGGER event_groups_last_removed
AFTER DELETE ON event_groups
WHEN NOT EXISTS (SELECT 1 FROM event_groups WHERE event_id = OLD.event_id)
BEGIN
    DELETE FROM events WHERE id = OLD.event_id;
END;
