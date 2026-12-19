-- What was entered as a player's "club" is their city; club is now its own field.
-- Both the player list and each tournament's copy of its players change alike.
ALTER TABLE players RENAME COLUMN club TO city;
ALTER TABLE players ADD COLUMN club TEXT;

ALTER TABLE tournament_players RENAME COLUMN club TO city;
ALTER TABLE tournament_players ADD COLUMN club TEXT;
