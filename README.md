<p align="center">
  <img src="apps/desktop/icons/128x128.png" width="96" alt="Duelio logo">
</p>

<h1 align="center">Duelio</h1>

<p align="center">
  A free, open-source desktop app for running chess tournaments.<br>
  Made for local chess clubs and hobbyists: works fully offline, in Lithuanian and English.
</p>

<p align="center">
  <a href="https://github.com/RSCactusDev/Duelio/releases/latest"><b>Download</b></a> ·
  <a href="#features">Features</a> ·
  <a href="CHANGELOG.md">What's new</a> ·
  <a href="#building-from-source">Build from source</a> ·
  <a href="LICENSE">MIT licence</a>
</p>

---

> **Tested at a live event:** a real club round-robin tournament was run start to
> finish with Duelio, including pairing, results, standings, crosstable and
> printed reports.

## Download

Get the latest version from the **[Releases page](https://github.com/RSCactusDev/Duelio/releases/latest)**.

| System | Install | Portable (no install) |
|---|---|---|
| Windows 10 / 11 | `…_x64-setup.exe` or `.msi` | `…_windows_x64_portable.zip` |
| macOS (Apple Silicon / Intel) | `…_aarch64.dmg` / `…_x64.dmg` | `…_macos_…_portable.zip` |
| Linux | `.deb` (Ubuntu, Debian), `.rpm` (Fedora, openSUSE) | `.AppImage` |

**Portable version:** unzip it anywhere, for example onto a USB stick. Your
tournaments are kept in a `data` folder next to the app, so they travel with it.

**First start:** the builds aren't signed with a paid certificate, so a warning
appears once.
- **Windows:** click **More info**, then **Run anyway**.
- **macOS:** open the app, then go to **System Settings → Privacy & Security** and
  click **Open Anyway**.

## Features

### Tournaments
- **Round-robin:** single or double. Pairings follow the FIDE Berger tables, with
  FIDE's recommended color order for the second cycle.
- **Swiss (Dutch system):** paired by
  [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), following
  FIDE C.04.3 (2025 rules). Includes requested ½-point byes and announced
  absences, and a round 1 color drawn by lot or chosen by you.
- **Chess, checkers, or both:** choose *Chess* or *Checkers* when creating a
  tournament. Checkers tournaments have their own local checkers rating, and
  FIDE-only parts (FIDE rating changes, TRF export, titles) are hidden. In a
  **chess + checkers** tournament each round, or any single board, can be played as
  chess or checkers: chess games count for the local chess rating, checkers games
  for the local checkers rating, and checkers games are marked "š".
- **Chess960:** a new starting position drawn for each round, or one for the whole
  tournament, shown on a small board on screen and on the printed pairings.
- **Groups:** one tournament can have several groups (for example *Adults* and
  *Children*) shown as tabs under one name. Split a tournament into groups, join
  existing tournaments into one, add, rename, reorder, take out or delete groups.
  Each group keeps its own players, rounds and standings.
- **Players:** keep a club player list, or search the official **FIDE rating
  list** (import the monthly TXT zip from ratings.fide.com) and update ratings
  from it.
- **Rounds:** reorder boards and swap colors before publishing. Enter results with
  a click or a key (`1`, `=`, `0`, `+`, `-`). Closed rounds are locked; changes
  are made as corrections with a reason.
- **Fix player details at any time:** a typo in a name, city or club can be
  corrected from the tournament page with the pencil button, even after the
  tournament has started. Scores, results, start numbers and standings stay exactly
  as they were.
- **Withdrawals:** remaining games forfeited, or annulled in round-robin.

### Standings
- **Standings:** after any closed round, with FIDE tiebreaks: Buchholz, Buchholz
  Cut-1, Sonneborn-Berger, direct encounter, wins, games won and Koya.
- **Crosstable:** a grid for round-robin, or round by round for Swiss.
- **Colors table:** each player's color history, with runs of three highlighted.
- **Rating changes:** FIDE rating changes with K-factors and performance ratings.

### Marathons
Combine several tournaments (stages) into one overall standings table:
- **Sum of points:** the game points from every stage are added up.
- **Place points:** each stage awards points for the final place, from a table you
  set (default 25-20-16-13-11-10-9 … 1).

Ties are broken by the best single stage, then the lowest sum of places.

### Local club ratings
The club's own Elo ratings, one each for standard, rapid, blitz, checkers and
Chess960. They are recalculated from every finished tournament marked **Rated locally**, with each
player's history and performance rating.

### Printing, PDF and TRF
- **Print or save as PDF:** round pairings, result slips (four per A4 sheet),
  standings, the crosstable, marathon standings and local ratings. Each printout
  can be in Lithuanian or English, whatever language the app is in.
- **Tournament report:** one click prints, or saves as a single PDF, the whole
  tournament: player list, every round's pairings with results, final standings,
  crosstable and colors table. Each part starts on a new page; pick which parts to
  include.
- **Templates:** *Classical* (black on white), *Modern* (blue accents) or *Charming*
  (rounded font, trophy and medals, for children's events), chosen in Settings or
  the Print window.
- **TRF export:** the **Export TRF** button on a tournament's page saves a FIDE
  TRF file, the format used for FIDE rating reports.

### Everywhere
- Lithuanian and English, switchable at any time.
- Light and dark theme.
- All data stays on your computer, in one SQLite database.

## Building from source

You need:
- [Rust](https://rustup.rs) (stable)
- [Node.js](https://nodejs.org) 22 or later and [pnpm](https://pnpm.io)
- The [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your system

```bash
git clone https://github.com/RSCactusDev/Duelio.git
cd Duelio
pnpm --dir frontend install
```

Run the app in development mode:

```bash
cd apps/desktop
pnpm dlx @tauri-apps/cli@2 dev
```

On Windows or Linux, first fetch the bbpPairings program used for Swiss pairing
(the macOS builds are already included):

```bash
scripts/fetch-bbppairings.sh x86_64-pc-windows-msvc    # or x86_64-unknown-linux-gnu
```

Tests and checks:

```bash
cargo test --workspace
cargo clippy --workspace -- -D warnings
pnpm --dir frontend test
pnpm --dir frontend lint
```

How releases are built: [docs/releasing.md](docs/releasing.md).
Full requirements and chess rules: [docs/spec.md](docs/spec.md).

### Project layout

| Folder | What's in it |
|---|---|
| `apps/desktop` | The Tauri app: commands the frontend calls |
| `crates/duelio-domain` | Chess rules: tournaments, rounds, results, standings, tiebreaks, ratings |
| `crates/duelio-pairing` | Round-robin pairing, and Swiss through bbpPairings |
| `crates/duelio-trf` | FIDE TRF import and export |
| `crates/duelio-storage` | SQLite database |
| `crates/duelio-reports` | Data for printouts |
| `frontend` | React + TypeScript user interface |
| `migrations` | Database schema |

Built with Rust, [Tauri 2](https://tauri.app), React, TypeScript and SQLite.

## Credits

- [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings) by Jeremy
  Bierema, for FIDE Dutch Swiss pairing (Apache License 2.0), bundled with the app.
- [Noto Sans](https://fonts.google.com/noto/specimen/Noto+Sans) (SIL Open Font
  License), embedded in PDF printouts.

## Licence

[MIT](LICENSE) © 2026 Rimvydas Skalisius
