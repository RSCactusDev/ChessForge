-- Local club ratings (spec §8a): whether a tournament counts. Computed, never stored.
ALTER TABLE tournaments ADD COLUMN rated_locally INTEGER NOT NULL DEFAULT 1
    CHECK (rated_locally IN (0, 1));
