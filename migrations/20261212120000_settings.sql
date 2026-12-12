-- App-wide settings as key/value pairs (e.g. key 'language', value 'lt').
CREATE TABLE settings (
    key        TEXT PRIMARY KEY NOT NULL,
    value      TEXT NOT NULL,
    -- UTC, ISO 8601 with milliseconds, e.g. 2026-12-12T09:30:00.000Z
    updated_at TEXT NOT NULL
) STRICT;
