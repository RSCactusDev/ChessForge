# ChessForge — Specification (v1)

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
- Category standings (women, juniors, seniors, rating groups).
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
their rating (for the tournament's time control), title and club at that moment. Later edits to the
shared player don't change an existing tournament.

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
    `fixtures/candidates-2026/`), so ChessForge can match pairings published elsewhere. With an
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

Available tiebreaks (arbiter picks which and in what order, per tournament):
- **Direct encounter**
- **Sonneborn-Berger**
- **Number of wins**
- **Koya system**

Definitions follow the FIDE Tiebreak Regulations (Handbook C.07), including how forfeits and byes
are treated. Each tiebreak gets a reference test.

**Default order (proposal):** Direct encounter → Sonneborn-Berger → Number of wins → Koya.
*Open question Q2.*

**Remaining ties:** players still tied after all tiebreaks share the place, shown as e.g. `3–4`.

## 8. Rating changes

- Calculated with the FIDE Rating Regulations, using the rating for the tournament's time control.
- Per player: expected score, actual score, rating change (`K × (W − We)`), and
  **tournament performance rating**.
- **K-factor:** the app suggests K per FIDE rules (from age, rating and games-played history
  where known); the arbiter confirms or overrides per player. The confirmed K is stored with the
  tournament player.
- Shown on screen and on the final standings printout (toggleable).

**Unrated players (decided, Q3):** the app does **not** calculate a rating or rating estimate
for unrated players. FIDE builds an initial rating from games across several tournaments,
so one tournament isn't enough to do it correctly. Unrated players are shown with "—" for rating change.
They still get a performance rating if they played rated opponents.
How rated players' games against unrated players count must follow the current FIDE Rating
Regulations. Check the current regulations before implementing; don't code it from memory.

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
- **Q2 — Default tiebreak order** for round-robin: is the proposed order right?
- ~~Q3 — Unrated players~~ — decided, see §8.
- **Q4 — Byes and tiebreaks:** for Sonneborn-Berger and Koya, confirm we follow C.07's treatment
  of unplayed games (virtual opponent) exactly.
- **Q5 — Maximum players:** is ~20 a safe upper bound for round-robin?
