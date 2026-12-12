-- Players left out of a round's pairing before it is paired (Swiss): a bye they
-- asked for (½ point) or a known absence (0). The pairing-allocated bye stays in
-- rounds.bye_player_id. Like games, a closed round's absences are immutable.

CREATE TABLE round_absences (
    round_id   INTEGER NOT NULL REFERENCES rounds (id) ON DELETE CASCADE,
    player_id  INTEGER NOT NULL REFERENCES tournament_players (id),
    kind       TEXT NOT NULL CHECK (kind IN ('halfPointBye', 'zeroPointBye')),
    PRIMARY KEY (round_id, player_id)
) STRICT;

CREATE TRIGGER round_absences_closed_no_insert
BEFORE INSERT ON round_absences
WHEN (SELECT status FROM rounds WHERE id = NEW.round_id) = 'closed'
BEGIN
    SELECT RAISE(ABORT, 'closed round is immutable');
END;

CREATE TRIGGER round_absences_closed_no_update
BEFORE UPDATE ON round_absences
WHEN (SELECT status FROM rounds WHERE id = OLD.round_id) = 'closed'
BEGIN
    SELECT RAISE(ABORT, 'closed round is immutable');
END;

-- Allowed only when the whole tournament is being deleted.
CREATE TRIGGER round_absences_closed_no_delete
BEFORE DELETE ON round_absences
WHEN (SELECT status FROM rounds WHERE id = OLD.round_id) = 'closed'
    AND EXISTS (SELECT 1 FROM tournaments t JOIN rounds r ON r.tournament_id = t.id
                WHERE r.id = OLD.round_id AND t.status <> 'draft')
BEGIN
    SELECT RAISE(ABORT, 'closed round is immutable');
END;
