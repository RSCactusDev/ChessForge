-- Chess + checkers tournaments: each board plays chess (in the tournament's chess time
-- control) or checkers. Existing tournaments are single-game, and their games chess
-- (a checkers tournament's games are checkers by its time control, not this column).
-- The closed-round triggers on games already cover the new column.
ALTER TABLE tournaments ADD COLUMN mixed_games INTEGER NOT NULL DEFAULT 0
    CHECK (mixed_games IN (0, 1));
ALTER TABLE games ADD COLUMN game TEXT NOT NULL DEFAULT 'chess'
    CHECK (game IN ('chess', 'checkers'));
