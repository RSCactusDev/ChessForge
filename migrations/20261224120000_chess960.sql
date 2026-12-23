-- Chess960 tournaments: a new starting position for each round, or the same one all
-- tournament (chess960_position). Positions are numbered 0-959. Existing
-- tournaments play other games, so their rounds have no position.
ALTER TABLE tournaments ADD COLUMN chess960 INTEGER NOT NULL DEFAULT 0
    CHECK (chess960 IN (0, 1));
ALTER TABLE tournaments ADD COLUMN chess960_position INTEGER
    CHECK (chess960_position BETWEEN 0 AND 959);
ALTER TABLE rounds ADD COLUMN start_position INTEGER
    CHECK (start_position BETWEEN 0 AND 959);

-- The position a closed round was played from never changes.
CREATE TRIGGER rounds_closed_keep_start_position
BEFORE UPDATE OF start_position ON rounds
WHEN OLD.status = 'closed' AND NEW.start_position IS NOT OLD.start_position
BEGIN
    SELECT RAISE(ABORT, 'closed round is immutable');
END;
