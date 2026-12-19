# Changelog

Each release's notes. The release build copies the section for its tag (`## v…`)
into the GitHub release, under "What's Changed".

## v2.0.4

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
