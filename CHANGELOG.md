# Changelog

Each release's notes. The release build copies the section for its tag (`## v…`)
into the GitHub release, under "What's Changed".

## v2.1.0

### Added
- **Chess960 tournaments.** Choose *Chess960* when creating a tournament. The starting position is drawn anew for each round, or stays the same all tournament, and a small board shows it in the form, on the round page and on the printed pairings. A position used all tournament is also on the tournament page, where the board can be hidden. **How to castle** beside the board plays an animation of short and long castling from that exact position. Chess960 has its own local rating.
- **Statistics.** A new page in the main menu adds up all tournaments: totals, how games ended, top lists, and for each player their results by color, medals, local rating over time and record against every opponent. Filter by year and by chess, checkers or Chess960.
- **Tournament statistics.** A new view beside the standings: results by round, the biggest upset, the longest winning streak, the best performance rating, and players by city, club, age and sex.
- **Best of a city or age group.** Filter the standings by city, age (type any limit, such as under 16) and women/men. Places are counted among the players shown, with the overall place beside them, and the list can be printed or saved as PDF.
- **Sync takes birth year and sex too,** so they can be filled in after a tournament has started.
- **Black selection color** in Settings, next to green and blue.

### Changed
- **New name: ChessForge is now Duelio.** Your tournaments, players and settings are
  kept. Exported data files now end in `.duelio`; old `.chessforge` files can still be
  imported.
- **If ChessForge is already installed,** you may see both apps after updating. Open
  Duelio and check that your data is there, then remove ChessForge. Once Duelio has
  opened your data, ChessForge can no longer open it. On Windows, leave
  "Delete the application data" unticked when uninstalling: both use the same data.
- **Switching groups keeps your place:** from round 2 of one group you go to round 2 of
  the other, and the standings keep the view you were on.
- **Portable version:** copy the "data" folder from the old folder into the new one.

## v2.0.4

### Added
- **Checkers tournaments.** Choose *Chess* or *Checkers* when creating a tournament.
  Checkers tournaments have their own local checkers rating; FIDE-only parts (FIDE
  rating changes, TRF export, titles) are hidden.
- **Chess + checkers tournaments.** One tournament where each round, or any single
  board, can be played as chess or checkers. Chess games count for the local chess
  rating, checkers games for the local checkers rating. The crosstable, colors table
  and printouts mark checkers games with "š".
- **Groups in one tournament.** A tournament can have several groups (for example
  *Adults* and *Children*) shown as tabs under one name. Split a tournament into
  groups, join existing tournaments into one, add, rename, reorder, take out or
  delete groups. Each group keeps its own players, rounds and standings.
- **Fix player details during a tournament.** A typo in a name (or city, club) can be
  corrected from the tournament page with the pencil button, even after the
  tournament has started. Scores, results, start numbers and standings stay exactly
  as they were.

### Tested
- **Round robin has been used at a live event:** a real club tournament was run start
  to finish with ChessForge, including pairing, results, standings, crosstable and
  printed reports.

### Fixed
- **Save as PDF works in the installed app** (Windows and macOS). It failed with
  "Įvyko nenumatyta klaida" / "An unexpected error occurred"; it only worked when
  running from source.
- **Importing data works on Windows.** The import is loaded straight away instead
  of restarting the app, and data exported on a Mac opens on Windows (and the
  other way round). Before, the app could close and not open again.
- **Colors table:** White ○ and Black ● are the same size on Windows too.
- **macOS icon** no longer sits on a grey plate on recent macOS.

### Changed
- **Light mode and the compact sidebar** (Vertical 2: app icon and menu icons) are
  the defaults for new installs. Existing choices are kept; both can be changed in
  Settings.
- **No File / Edit / Window / Help menu bar on Windows and Linux.** macOS keeps its
  menu in the top bar.

## v2.0.0

First 2.x release: tournaments (round robin, double round robin, Swiss Dutch via
bbpPairings), groups, marathons, chess, checkers and chess + checkers tournaments,
local club ratings, FIDE list search and rating updates, TRF export, printouts and
PDFs in three templates, data export and import.
