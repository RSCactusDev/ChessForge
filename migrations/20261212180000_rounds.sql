-- Rounds, games, corrections and withdrawals (spec §5–6).
-- Closed rounds are immutable: triggers below refuse any change to their games,
-- and corrections can only be added, never changed or removed.

CREATE TABLE rounds (
    id             INTEGER PRIMARY KEY NOT NULL,
    tournament_id  INTEGER NOT NULL REFERENCES tournaments (id) ON DELETE CASCADE,
    number         INTEGER NOT NULL CHECK (number >= 1),
    status         TEXT NOT NULL CHECK (status IN ('pending', 'published', 'closed')),
    bye_player_id  INTEGER REFERENCES tournament_players (id),
    UNIQUE (tournament_id, number)
) STRICT;

CREATE TABLE games (
    round_id  INTEGER NOT NULL REFERENCES rounds (id) ON DELETE CASCADE,
    board     INTEGER NOT NULL CHECK (board >= 1),
    white_id  INTEGER NOT NULL REFERENCES tournament_players (id),
    black_id  INTEGER NOT NULL REFERENCES tournament_players (id),
    -- The result entered while the round was open; NULL = none yet.
    result    TEXT CHECK (result IN
        ('whiteWin', 'draw', 'blackWin', 'whiteForfeitWin', 'blackForfeitWin', 'doubleForfeit')),
    PRIMARY KEY (round_id, board)
) STRICT;

CREATE TABLE corrections (
    id         INTEGER PRIMARY KEY NOT NULL,
    round_id   INTEGER NOT NULL REFERENCES rounds (id) ON DELETE CASCADE,
    board      INTEGER NOT NULL,
    previous   TEXT NOT NULL CHECK (previous IN
        ('whiteWin', 'draw', 'blackWin', 'whiteForfeitWin', 'blackForfeitWin', 'doubleForfeit')),
    corrected  TEXT NOT NULL CHECK (corrected IN
        ('whiteWin', 'draw', 'blackWin', 'whiteForfeitWin', 'blackForfeitWin', 'doubleForfeit')),
    reason     TEXT NOT NULL,
    -- UTC, ISO 8601
    at         TEXT NOT NULL
) STRICT;

CREATE TABLE withdrawals (
    tournament_id  INTEGER NOT NULL REFERENCES tournaments (id) ON DELETE CASCADE,
    player_id      INTEGER NOT NULL REFERENCES tournament_players (id),
    treatment      TEXT NOT NULL CHECK (treatment IN ('annul', 'forfeitRemaining')),
    -- The first round the player doesn't play.
    from_round     INTEGER NOT NULL CHECK (from_round >= 1),
    PRIMARY KEY (tournament_id, player_id)
) STRICT;

CREATE INDEX corrections_by_round ON corrections (round_id);

-- A closed round stays closed.
CREATE TRIGGER rounds_closed_stay_closed
BEFORE UPDATE OF status, number, bye_player_id ON rounds
WHEN OLD.status = 'closed'
    AND (NEW.status IS NOT 'closed' OR NEW.number IS NOT OLD.number
         OR NEW.bye_player_id IS NOT OLD.bye_player_id)
BEGIN
    SELECT RAISE(ABORT, 'closed round is immutable');
END;

-- Games of a closed round can't be added, changed or removed (except when the
-- whole tournament is deleted, which the app allows only for drafts).
CREATE TRIGGER games_closed_no_insert
BEFORE INSERT ON games
WHEN (SELECT status FROM rounds WHERE id = NEW.round_id) = 'closed'
BEGIN
    SELECT RAISE(ABORT, 'closed round is immutable');
END;

CREATE TRIGGER games_closed_no_update
BEFORE UPDATE ON games
WHEN (SELECT status FROM rounds WHERE id = OLD.round_id) = 'closed'
BEGIN
    SELECT RAISE(ABORT, 'closed round is immutable');
END;

CREATE TRIGGER games_closed_no_delete
BEFORE DELETE ON games
WHEN (SELECT status FROM rounds WHERE id = OLD.round_id) = 'closed'
    AND EXISTS (SELECT 1 FROM tournaments t JOIN rounds r ON r.tournament_id = t.id
                WHERE r.id = OLD.round_id AND t.status <> 'draft')
BEGIN
    SELECT RAISE(ABORT, 'closed round is immutable');
END;

-- Corrections are a permanent record.
CREATE TRIGGER corrections_no_update
BEFORE UPDATE ON corrections
BEGIN
    SELECT RAISE(ABORT, 'corrections are immutable');
END;

CREATE TRIGGER corrections_no_delete
BEFORE DELETE ON corrections
WHEN EXISTS (SELECT 1 FROM rounds r JOIN tournaments t ON t.id = r.tournament_id
             WHERE r.id = OLD.round_id AND t.status <> 'draft')
BEGIN
    SELECT RAISE(ABORT, 'corrections are immutable');
END;
