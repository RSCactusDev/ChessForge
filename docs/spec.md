# Duelio — Specification (v1)

Status: draft, from arbiter interview on 2026-12-12.
Technical rules (stack, architecture, i18n, testing) are in `CLAUDE.md`; this file says **what** the app does.

## 1. Purpose

A desktop app for the tournament arbiter to run individual chess tournaments at the ChessForge club,
on a laptop, fully offline. The arbiter registers players, generates pairings, enters results,
and prints pairings, standings and crosstables.

## 2. Scope

### In v1
- **Round-robin tournaments only** — single and double round-robin.
- Individual tournaments only.
- Shared player database reused across tournaments.
- Several tournaments open in parallel (e.g. A and B groups at one event).
- FIDE rating-change calculation (standard, rapid, blitz).
- Printouts: pairings, standings, crosstable, result slips. PDF via print-to-PDF.
- Lithuanian (default) + English UI and printouts.

### Not in v1 (design must not block these)
- **Swiss system** (FIDE Dutch via bbpPairings) — next version.
- **Team tournaments** — later. Keep domain types open for it (e.g. don't hard-wire "participant = player" in places where a team could appear), but build nothing for teams now.
- TRF export, chess-results.com upload, database backup/restore file.
- Rating list import (FIDE rating list file).

## 3. Players (shared database)

Players are stored once and selected when building a tournament's player list.

| Field | Required | Notes |
|---|---|---|
| Surname, first name | yes | Stored exactly as entered, full Unicode; never transliterated. Sorted with Lithuanian collation. |
| FIDE ID | no | Numeric. Unique if present. |
| FIDE rating — standard, rapid, blitz | no | Three separate ratings; unrated = empty. |
| Title | no | GM, IM, FM, CM, WGM, WIM, WFM, WCM (enum). |
| Club | no | Free text. |
| Birth year | no | Used for K-factor suggestion. |
| Sex | no | M / F. Used for K-factor rules only in v1 (no category prizes yet). |

**Tournament snapshot:** when a player is added to a tournament, the tournament stores a copy of
their rating (for the tournament's time control), title and club at that moment.
**Edits afterwards (decided 2026-12-19):** while the tournament is a **draft**, it follows the player
list: editing a player refreshes their copy in every draft tournament (name, FIDE ID, ratings, title,
club, birth year, sex; start number and K-factor stay), in the same transaction. Once **started or
finished**, the copy is kept, except that a name correction can be taken in on request: after a
rename the app asks which of those tournaments should take the new name, and a tournament whose
names differ from the list shows a "Sync names" button. The name, city, club, birth year and sex
change (birth year and sex since 2026-12-24, for §7a); ratings, start numbers and results stay as
they were. A new birth year can change the K-factor (§8, §8a) where none is confirmed, and the app
says so.

**FIDE rating list (decided 2026-12-12):** the arbiter downloads FIDE's monthly list (the TXT zip
from ratings.fide.com/download) and imports it on the Players page; all federations are kept, in
their own table, replaced as a whole by each import. When adding a player, a search over it (by
surname, "first name surname" or FIDE ID; case and accents ignored) fills in the form: name, FIDE ID,
the three ratings, title (open title before the women's title), birth year and sex. Names without
a comma in the list go into the surname, and the first name is typed by hand. A FIDE ID already in
the player list can't be picked again. Editing the shared player afterwards works as before.
**Update ratings from the FIDE list:** players with a FIDE ID are matched to the imported list; a
dialog shows every rating that would change (a rating missing from the list becomes unrated) and
updates the ticked players in one transaction. Players whose FIDE ID isn't in the list are listed
and left alone. Snapshots in started and finished tournaments don't change (drafts follow, as above).

## 4. Tournaments

### Tournament details
- Name, place, start date, end date.
- Time-control type: **standard / rapid / blitz** (picks which FIDE rating is used).
- Time-control text, free form (e.g. "90 min + 30 s/move"), shown on printouts.
- System: single or double round-robin. For double: round order, FIDE-recommended (default)
  or plain Berger (see §5.2). Fixed once the tournament starts.
- Bye points (for odd player count): **0, ½ or 1** — set by the arbiter. Default: 0.
- Tiebreak order (see §7).

Scoring is always classic: win 1, draw ½, loss 0 (stored as half-points).

### Lifecycle
1. **Draft** — edit details, add/remove players, assign start numbers.
2. **Started** — pairing tables generated from start numbers; player list frozen
   (except withdrawals, §6.3).
3. **Rounds** — each round: published → results entered → closed.
4. **Finished** — all rounds closed; final standings and rating changes.

### 4a. Tournaments with groups (decided 2026-12-19)

One tournament (an event, e.g. a Christmas cup) can have several **groups** (adults, children …).
Each group stays its own tournament: its own players, settings, pairing, rounds, standings,
crosstable, printouts and TRF file. There are no combined standings across groups.

- **Join:** existing tournaments (any status) are joined from the Tournaments page. The app
  suggests the shared name and the group names from the tournaments' names ("Cup (Adults)" →
  "Cup" and "Adults"). Joining changes only names: each group's tournament is renamed
  "tournament – group", so printouts, TRF files, marathons and local ratings show both. Players,
  rounds and results don't change.
- **Groups dialog:** rename the tournament and its groups, change their order, add an empty draft
  group (copying the current group's dates, place, time control, system and tiebreaks), or
  separate the groups again (they keep their names and everything in them).
- A tournament is a group of at most one event. Group names are different (ignoring case), and
  "tournament – group" fits a tournament name (200 characters). Deleting a group's tournament
  removes the group; deleting the last one removes the event.
- **Screens:** the list shows one row per event (dates from the earliest to the latest group,
  players summed; finished when every group is, a draft when every group is, else in progress).
  Its page has one tab per group; the tabs also appear on the standings, rating and round pages.

## 5. Pairing (round-robin)

### 5.1 Start numbers
The arbiter chooses one method per tournament:
- **Random draw** in the app (randomness is passed into the domain; record the seed so the draw is reproducible/auditable).
- **By rating** (descending, for the tournament's time-control rating; ties broken by name).
- **Manual** — the arbiter types numbers (e.g. after a physical draw).

Start numbers must be a permutation of 1..n.

### 5.2 Pairing tables
- Use **FIDE Berger tables** (FIDE Handbook C.05, Annex 1) for the given player count.
- Odd n: add a dummy player n+1; whoever meets the dummy has a bye that round.
- Double round-robin (decided 2026-12-12): a per-tournament setting chooses the round order.
  - **FIDE-recommended (default):** following FIDE's recommendation (C.05 Annex 1), the last two
    rounds of the first cycle are swapped, to avoid three consecutive games with the same color.
    From 5 players up nobody gets three same colors in a row; with 3–4 players it can't be avoided.
  - **Plain Berger:** the table as printed. Used by real events (e.g. FIDE Candidates 2026,
    `fixtures/candidates-2026/`), so Duelio can match pairings published elsewhere. With an
    even player count some players get three same colors in a row.
  - Either way, the second cycle repeats the first cycle's rounds in the same order with colors
    reversed.

### 5.3 Manual edits
Before a round is published, the arbiter may swap pairings or colors.
- The app must still enforce: each player at most once per round; in a single round-robin,
  every pair meets exactly once over the tournament (twice in double, once with each color).
- A manual edit that would break this is refused with a clear error code.

**What can be edited (decided, Q1):** only the round being published, and only:
- **board order** (e.g. put the top game on board 1),
- **colors of a game** (warn that this breaks the Berger color balance).

Who meets whom, and in which round, comes only from the Berger table and the start numbers.
To change that (e.g. so players from the same club meet early), the arbiter changes start numbers
while the tournament is still in Draft. Moving games between rounds is not supported in v1.

## 6. Rounds and results

### 6.1 Results
`1-0`, `½-½`, `0-1`, forfeits `+/-`, `-/+`, `-/-`, bye. Stored as an enum.
Bye scores the tournament's configured bye points.

### 6.2 Closing and corrections
- A round can be closed only when every game has a result.
- Once closed, results are immutable. A correction creates a correction record
  (game, old result, new result, reason, UTC timestamp). Standings use the corrected result.

### 6.3 Withdrawals
When a player withdraws, **the arbiter decides per case** between:
- **Annul** — all of the player's games are removed from standings and tiebreaks
  (games already played are kept in the record but don't count).
- **Forfeit remaining** — played games stand; all remaining games become forfeits (`+/-` for the opponent).

The app shows the FIDE guideline (annul if fewer than 50% of games played, else forfeit remaining)
as a hint, but does not enforce it.

## 7. Standings and tiebreaks

Standings are always computed from results; never stored as source of truth.

Definitions follow the FIDE Tiebreak Regulations, Handbook C.07, **version effective 1 March 2026**
(https://handbook.fide.com/chapter/TieBreakRegulations032026). Each tiebreak gets a reference test.

Available tiebreaks (arbiter picks which and in what order, per tournament):
- **Direct encounter** (DE, Art. 6) — points scored in games among the tied players only.
  - Used only if all tied players have met each other; otherwise it decides nothing and the
    next tiebreak is used.
  - If it splits the group but leaves a smaller group still tied, it is applied again among
    just those players (6.2).
  - Double round-robin: a pair's games count as their average (6.1.2).
- **Sonneborn-Berger** (SB, 9.1) — for each game, the opponent's final score × points scored
  against them.
- **Number of wins** (WIN, 7.1) — rounds won with or without playing: forfeit wins and a
  1-point bye count.
- **Number of games won** (WON, 7.2) — games won over the board only.
- **Koya system** (KS, 9.2) — points scored against players with at least 50% of the maximum
  possible score.
- **Buchholz** (BH, 8.1) — Swiss only: the sum of the opponents' scores, unplayed rounds per
  Art. 16 (below).
- **Buchholz Cut-1** (BH-C1, 14.1) — Swiss only: Buchholz without the least significant value.

Ranking: by points, then each tiebreak in order, applied only within each group still tied (4.2).
Standings count closed rounds only, with corrections applied.

**Forfeits (C.07 15.2):** in round-robin, forfeit results are treated as regular games.

**Decisions where C.07 is silent (decided 2026-12-12):**
- **Byes** (odd player count) are a round with no opponent. Their points count in the score, but
  they add nothing to DE, SB or Koya. For WIN, a 1-point bye counts as a win.
- **Players withdrawn with "Annul"** are left out of the ranking entirely, as if never entered:
  their games count for no one, and they're listed below the ranking as withdrawn.
- **Koya's "maximum possible score"** is the most any ranked player could have scored in the
  counted rounds (a game is 1 point, a bye its bye points; games against annulled players don't
  count). Example: 8 players, double round-robin, 14 rounds → 14 points, threshold 7.

**Swiss (C.07 15.3, Art. 16):** forfeits are unplayed rounds, not games.
- **Opponents' scores** are adjusted (16.3): a requested bye (½-point bye, absence, or a round
  after withdrawing) in the last counted round, or followed only by voluntary unplayed rounds
  (requested byes, forfeit losses), counts as a draw. Everything else counts as scored.
- **The player's own unplayed rounds** count as a game against a dummy opponent with the
  player's own score (16.4), at most the scheduled opponent's adjusted score for a forfeit,
  otherwise at most ½ × the number of rounds.
- **Cut-1** cuts the lowest value from a voluntary unplayed round if the player has one, else
  the lowest value (16.5.1).
- **Sonneborn-Berger** in a Swiss uses the same per-round values: points scored × value.
- **Direct encounter** in a Swiss counts games played over the board only (6.1.1); so does Koya.
- Buchholz tiebreaks can't be chosen for round-robin (note to Art. 8).
- **Decided 2026-12-12 where C.07 needs reading:** "the number of rounds" in 16.4.2 and "the
  last round" in 16.2.5 are the rounds counted, so standings after round 5 of 9 treat round 5 as
  the last. Final standings are unaffected. Art. 16.6 lets tournament rules choose otherwise;
  Duelio doesn't offer that yet.

**Default order (decided 2026-12-12):** Direct encounter → Sonneborn-Berger → Number of wins → Koya.
**Swiss default order:** Buchholz Cut-1 → Buchholz → Sonneborn-Berger → Number of wins.

**Swiss rounds warning (decided 2026-12-12):** when a Swiss has more rounds than half its
players, the settings form, the tournament page (while a draft) and the Start confirmation warn
that the last rounds may have no pairing without a rematch, and suggest at most half the players
as rounds, or a round-robin. A rule of thumb, not a FIDE rule: it's a warning only.

**Remaining ties:** players still tied after all tiebreaks share the place, shown as e.g. `3–4`.

## 7a. Marathons

*Decided 2026-12-12.* A marathon is a series of tournaments (stages) with one combined
standings table.

- A tournament can be a stage of several marathons. Removing a stage or deleting a marathon
  leaves the tournaments as they are; deleting a tournament removes it from its marathons.
- Scoring, chosen per marathon:
  - **Sum of points:** each stage adds the player's game points.
  - **Place points:** each stage adds points for the final place from the marathon's table
    (default 25, 20, 16, 13, 11, 10, 9 … 1 for 15th; lower places 0). A place still shared
    after all of the stage's own tiebreaks gets the average of those places' points, to the
    nearest half.
- Every stage counts; a missed stage adds nothing. A running stage counts with its standings
  after its last closed round; a stage with no closed round isn't counted.
- Players are matched across stages by the shared player database.
- Players withdrawn with their games annulled get nothing from that stage.
- Ties: the better best single stage, then the lower sum of places, where a missed (counted)
  stage counts as one below that stage's last place. Players still tied share the place.

## 7a. Category standings

Decided 2026-12-24. The standings can be filtered by city, age and women/men, together.

- **Age:** "under 16" is whoever reaches 16 or less in the year the tournament ends (FIDE's
  youth rule); only birth years are stored.
- **Places** are renumbered among the players shown, with the overall place beside them. Players
  sharing a place still share it. Points and tiebreaks stay those of the whole tournament.
- Players whose needed detail isn't filled in are left out and counted in a note.
- The filtered standings can be printed and saved as PDF; the report always has everyone.

## 8. Rating changes

Sources: FIDE Rating Regulations (Handbook B.02, effective 1 March 2024, amended 1 October 2025;
https://handbook.fide.com/chapter/B022024) and FIDE Rapid and Blitz Rating Regulations
(effective 1 March 2024, amended 1 December 2024; https://handbook.fide.com/chapter/B02RBRegulations2024).
Shown as an **estimate**: FIDE calculates the official change over the whole rating period.

- **Rating used:** the one for the tournament's time control. For rapid and blitz, a player with
  no rapid/blitz rating but a standard rating is rated with the standard rating (R&B 7.2.1).
- **Checkers (decided 2026-12-19):** a fourth time control for checkers (draughts) tournaments.
  Players are seeded and shown by their local checkers rating before the tournament (computed
  from earlier checkers tournaments; never a chess rating, and no FIDE titles). FIDE doesn't rate it, so
  the FIDE rating changes, the rating change in standings and the TRF export are hidden; it has
  its own local club rating (standard rules: 400-point cap, every game rated). A started or
  finished tournament may switch to or from checkers (nothing stored depends on it); other
  time-control changes stay fixed after the start.
- **Rated games:** played over the board between two rated players. Forfeits and byes aren't rated
  (B.02 5.1). **Games against unrated players don't change a rated player's rating** (8.3.1).
  Played games of a player withdrawn with "Annul" are still rated (5.1). Rapid/blitz: not rated if
  the difference is 600 or more and one player is above 2600.
- **Change:** Σ (score − expected) × K, rounded once at the end, 0.5 away from zero (8.3.2, 8.3.4).
  Expected score from table 8.1.2. A difference over 400 counts as 400: in standard only for players
  rated below 2650; in rapid and blitz for everyone.
- **K-factor (decided 2026-12-12):** the app suggests K: 40 until the end of the year of the
  18th birthday while under 2300, 10 at 2400 or above, otherwise 20. The arbiter confirms or
  changes it (FIDE publishes each player's K on their profile; the app can't know about the
  30-game rule or a rating that once reached 2400). The confirmed K is stored with the tournament
  player. The 700 cap (K × games ≤ 700) is applied to this tournament's rated games.
- **Shown** after every closed round, per player and per game (K × (score − expected)).
- **Performance rating (decided 2026-12-12):** as chess-results calculates it: Ra = average rating
  of rated opponents, rounded; p = score fraction, rounded to hundredths; performance = Ra + dp(p)
  (dp from B.02 table 8.1.1). Matches chess-results for every player of the 2026 Candidates.
- Reference data: `fixtures/candidates-2026/` (Sindarov's per-game changes, all performances).

**Unrated players (decided, Q3):** the app does **not** calculate a rating or rating estimate
for unrated players. FIDE builds an initial rating from games across several tournaments,
so one tournament isn't enough to do it correctly. Unrated players are shown with "—" for rating
change. They still get a performance rating if they played rated opponents.

## 8a. Local club ratings

Decided 2026-12-12. The club's own Elo ratings, separate from FIDE.

- **One per time control:** local standard, rapid, blitz and checkers.
- **Never stored:** always recalculated from all finished tournaments marked
  "Rated locally" (a tournament setting, on by default, changeable at any time),
  in order of end date (then tournament ID). A correction, a deleted tournament or
  a changed setting updates every later rating.
- **One rating period per tournament:** every game uses the ratings the players
  had before the tournament; the change is applied after it.
- **Formula:** the FIDE one (§8): expected score from the FIDE table with the
  400-point rule, change = K × (score − expected), rounded.
- **K:** 40 for the first 30 local games, and for juniors (until the end of the
  year they turn 18) rated under 2300; 10 once the local rating has reached 2400;
  otherwise 20. Then the 700 cap (K × games ≤ 700).
- **Starting rating:** the player's FIDE rating for the time control in their
  first locally rated tournament (rapid and blitz fall back to standard, as in §8;
  checkers uses standard only); without one, the club's starting rating (a setting,
  default 1200). The rating is the tournament's copy; if that has none, the player
  list's current one (decided 2026-12-19: players linked to FIDE after joining).
- **Which games:** only games played over the board. Forfeits and byes don't
  count, nor do games annulled by a withdrawal. A player without games isn't rated
  in that tournament.
- **Range:** ratings are kept between 1 and 3500.
- **Performance:** average local rating of the opponents + dp(p), for each player
  in each tournament.
- **Running tournaments:** the tournament's Rating changes page shows an estimate
  from its closed rounds; it only counts once finished.

## 8b. Chess + checkers tournaments

Decided 2026-12-19. A tournament whose boards play chess or checkers.

- **Setting:** the Game choice "Chess + checkers" (`mixed_games`). It keeps a chess
  time control (classical, rapid or blitz) for its chess games. A started tournament
  can switch between chess and chess + checkers only while no board plays checkers
  (and to checkers only while every board does).
- **Per board, with a round default:** a new round copies the previous round
  (checkers if every board played checkers, else chess; round 1 is chess). The
  arbiter sets the whole round or a single board until the round is closed; then the
  games are fixed, and corrections keep them.
- **Ratings:** chess games count for the local rating of the tournament's chess time
  control, checkers games for the local checkers rating (§8a), so one tournament can
  change two local ratings. No FIDE rating changes and no TRF export.
- **Shown and seeded:** two rating columns, the chess FIDE rating and the local
  checkers rating before the tournament. Seeding by rating uses their average (the one
  rating a player has, if only one). The standings' local-rating column shows the
  chess change; the rating-changes page shows both.
- **Standings:** one combined score and the usual tiebreaks; pairing ignores the game.
  Checkers games are marked "š" (English "c") in the crosstable and colors table, and
  pairings and slips show each board's game.

## 8c. Chess960 tournaments

Decided 2026-12-24. A tournament whose games all start from Chess960 positions.

- **Setting:** the Game choice "Chess960", with a chess time control (classical, rapid
  or blitz). It isn't combined with checkers, and can't be switched on or off once the
  tournament has started.
- **Positions:** numbered 0–959 (518 is ordinary chess). Every board of a round plays the
  same one. Either a new position is drawn by lot when each round is paired (the
  default), or one chosen position is used all tournament.
- **Changing a round's position:** with a new one each round, it can be redrawn or typed
  until the round's first result is entered. Results set by a withdrawal don't count. A
  position used all tournament is fixed at the start.
- **Ratings:** no FIDE rating changes and no TRF export. Chess960 has one local rating of
  its own (§8a), whatever the time control; it starts from the FIDE rating for the time
  control of the player's first Chess960 tournament, else the club's starting rating.
  Seeding and tables use the FIDE rating.
- **Display:** a small board on the round page and the pairings printout, and on the
  tournament page when one position is used all tournament (it can be hidden there); the number and
  the piece letters on result slips and in the report's round headings.
- **How to castle:** beside the board on screen, an animation for that position (short and
  long): the pieces in the way leave, then the king goes to g1/c1 and the rook to f1/d1.
  The squares come from Rust (`StartPosition::castling`). Not printed.

## 8c. Statistics

Decided 2026-12-23. A main-menu page over all tournaments, always computed from results.

- **Counted:** games played over the board in closed rounds, corrections applied. Forfeits
  are only totalled; byes and annulled games aren't counted. A tournament counts for a
  player once one of their games in it does. Each group is its own tournament.
- **Filters:** the year of the tournament's end date; chess, checkers or both. In a chess +
  checkers tournament each board counts for the game it played.
- **Club:** tournaments, players, games, how games ended, and top lists (tournaments won,
  score %, games, tournaments; ten players each). Score % needs at least 5 games.
- **Medals:** places 1–3 of finished tournaments; a shared place gets the medal of its first
  place. A chess + checkers tournament's medals count only with both games shown.
- **Player:** totals, results by color, record against each opponent, tournaments, and the
  local rating (§8a) after each tournament.
- **Names** come from the player list.

**In a tournament** (a view beside the standings, crosstable and colors), by the same rules:

- **Results** in total and per closed round, with forfeits.
- **Highlights**, listing everyone who shares the best:
  - Biggest upset: the largest rating gap in a game the lower-rated player won. Chess games
    use the FIDE rating shown in the tournament, checkers games the local checkers rating
    before it. Games with an unrated player are skipped.
  - Longest winning streak, from two wins; byes and forfeits neither count nor end it.
  - Best performance rating (as on the rating changes page), from 3 rated games; only for
    chess tournaments.
- **Players** by city, club, age and sex, everyone entered, with those not filled in. Age is
  what the player reaches in the year the tournament ends: up to 10, 11–14, 15–18, 19–49,
  50–64, 65 and over (FIDE's youth and senior limits).

## 9. Printouts

All printouts are HTML print views + `window.print()` (save as PDF from the print dialog).
Each prints in the current UI language, or an explicitly chosen language.
Header: tournament name, place, dates, time control text.

1. **Round pairings** — board, white, score, result, black, score. Bye listed separately.
2. **Standings** — place, start no., title, name, rating, points, tiebreaks in configured order
   (optionally rating change).
3. **Crosstable** — n×n grid of results (two cells per opponent in double round-robin),
   points, tiebreaks, place.
4. **Result slips** — one slip per board for players to fill in and sign: round, board, names, result boxes.

Scores display half-points as `½` (e.g. `3½`).

## 10. Non-functional

- Fully offline. No network access needed for any feature.
- Data in a local SQLite database; all timestamps in UTC.
- Must handle typical club sizes comfortably (round-robin up to ~20 players).

## 11. Open questions

- ~~Q1 — Manual pairing edits~~ — decided, see §5.3.
- ~~Q2 — Default tiebreak order~~ — decided, see §7.
- ~~Q3 — Unrated players~~ — decided, see §8.
- ~~Q4 — Byes and forfeits in tiebreaks~~ — decided, see §7.
- **Q5 — Maximum players:** is ~20 a safe upper bound for round-robin?
