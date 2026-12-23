# Duelio

Renamed from ChessForge. The old name stays on purpose in the app
identifier `lt.chessforge.app` (it decides the data folder), `chessforge.db`, the MSI
upgrade code and the Linux packages' `chess-forge` conflicts/replaces/obsoletes: changing
them would lose users' data or break updates. Exports are `.duelio`; importing old
`.chessforge` files must keep working. The crates were renamed to `duelio-*` on 2026-12-24; a
comment in an old migration keeps the old crate name, because migrations are never edited.

Desktop app for managing chess tournaments at the ChessForge club.
Primary user: the tournament arbiter, running it on a laptop, often offline at the venue.
Full requirements: see `docs/spec.md`.

## Stack

- **Desktop:** Tauri 2
- **Backend:** Rust (Cargo workspace)
- **Frontend:** React + TypeScript + Vite
- **UI:** Tailwind CSS + shadcn/ui + TanStack Table
- **Forms:** React Hook Form + Zod
- **Data fetching:** TanStack Query, calling Tauri commands
- **Rust ↔ TS types:** tauri-specta (generated, never hand-written)
- **i18n:** react-i18next — Lithuanian (default) + English, switchable in the app
- **Database:** SQLite + SQLx, migrations in `migrations/`
- **Pairing:** own crate for round-robin; bbpPairings sidecar (via TRF) for FIDE Swiss
- **Print/PDF:** HTML print views + `window.print()`
- **Testing:** cargo test + insta + proptest (Rust), Vitest (TS)
- **Quality:** clippy, rustfmt, Biome

## Project structure

```
chessforge/
├── apps/
│   └── desktop/                # Tauri app — THIN layer
│       ├── src/
│       │   ├── commands/       # validate input → call crates → return result
│       │   ├── events/         # Rust → UI push events
│       │   ├── state.rs        # app state (DB pool, settings)
│       │   └── main.rs
│       ├── binaries/           # bbpPairings sidecar binaries (per platform)
│       ├── capabilities/       # Tauri permissions
│       └── tauri.conf.json
├── crates/
│   ├── duelio-domain/      # PURE domain: players, tournaments, rounds, results,
│   │                           # standings, tiebreaks, invariants
│   ├── duelio-pairing/     # Pairer trait, RoundRobinPairer, BbpPairer (sidecar wrapper)
│   ├── duelio-trf/         # TRF (FIDE) import/export
│   ├── duelio-storage/     # SQLx/SQLite, maps DB rows <-> domain types
│   └── duelio-reports/     # data for print views / reports
├── frontend/
│   ├── src/
│   │   ├── features/           # players/, tournaments/, rounds/, standings/, settings/
│   │   │                       # each: components, hooks, schemas (Zod), queries
│   │   ├── components/         # shared UI; components/ui = shadcn (don't edit by hand)
│   │   ├── layouts/
│   │   ├── pages/              # route-level pages, compose features
│   │   ├── lib/                # helpers; bindings.ts (GENERATED)
│   │   └── locales/            # lt.json, en.json
│   └── package.json
├── migrations/                 # SQLx migrations (used by duelio-storage)
├── fixtures/                   # shared test data: TRF files, expected pairings/standings
├── docs/                       # spec.md, decisions/ (short ADRs)
├── Cargo.toml                  # workspace
└── CLAUDE.md
```

### Dependency rules (strict)

```
duelio-domain    → depends on nothing in this workspace
duelio-pairing   → domain
duelio-trf       → domain
duelio-reports   → domain
duelio-storage   → domain
apps/desktop         → all crates
```

- Crates never depend on each other sideways (e.g. pairing must not depend on storage or trf).
  If two crates need the same thing, it belongs in `domain`.
- No crate except `apps/desktop` depends on Tauri.
- `duelio-domain` has no I/O: no database, filesystem, clock, randomness or network.
  Pass these in as arguments.
- Frontend `features/` must not import from each other's internals; shared code goes to
  `components/` or `lib/`.

### Tauri config notes

The frontend lives in `frontend/`, not next to the Tauri app, so `apps/desktop/tauri.conf.json` uses:
- `build.devUrl`: `http://localhost:5173`
- `build.frontendDist`: `../../frontend/dist` (relative to `tauri.conf.json`)
- `build.beforeDevCommand`: `pnpm --dir ../frontend dev`
- `build.beforeBuildCommand`: `pnpm --dir ../frontend build`

The `before*` commands run from `apps/` (the parent of the Tauri folder), not from
`apps/desktop/`, hence `../frontend`.

Storage loads migrations with `sqlx::migrate!("../../migrations")`.

## Commands

```bash
# Frontend (run in frontend/)
pnpm install
pnpm test                      # Vitest
pnpm lint                      # Biome

# App (run in apps/desktop/)
cargo tauri dev                # run the app (needs: cargo install tauri-cli)
cargo tauri build              # production build

# Rust (run in repo root)
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo fmt --all
cargo insta review             # review snapshot changes
sqlx migrate add <name>        # new migration in migrations/
cargo sqlx prepare --workspace # refresh offline query data after changing SQL
```

## Architecture rules

1. **Domain logic lives in `duelio-domain`.** Tauri commands only validate input, call crates, and return results. No business logic in commands or React.
2. **Pairing goes through the `Pairer` trait.** Do not implement FIDE Dutch Swiss pairing ourselves unless explicitly asked; use bbpPairings.
3. **Types come from Rust.** After changing a type exposed to the frontend, regenerate bindings. Never edit `frontend/src/lib/bindings.ts` by hand.
4. **Errors:** `thiserror` in crates, typed error enums sent to the frontend. No `unwrap()`/`expect()` outside tests.
5. **All user-facing text goes through i18n.** No hard-coded strings in components. See "Languages" below.

## Languages (Lithuanian + English)

The app is fully bilingual: **Lithuanian (default)** and **English**.

- **Library:** react-i18next. Translation files: `frontend/src/locales/lt.json` and `en.json`.
- **Every key must exist in both files.** A Vitest test checks that both files have exactly the same keys. Never leave a translation missing or as a placeholder.
- **Key naming:** nested by feature, e.g. `players.addButton`, `rounds.closeConfirm`, `standings.columns.buchholz`.
- **Language switcher:** in the app header/settings. The choice is saved in the SQLite `settings` table and restored on startup. On first launch, use the system language if it's `lt` or `en`, otherwise Lithuanian.
- **Plurals:** use i18next plural forms. Lithuanian needs four keys in `lt.json`: `_one` (1, 21: žaidėjas), `_few` (2–9, 22: žaidėjai), `_other` (0, 10–20, 30: žaidėjų) and `_many` (fractions: žaidėjo). `Intl.PluralRules('lt')` picks `_other` for 0 and 10–20, so a missing `_other` shows the bare key. Always provide all four.
- **Dates and numbers:** format with `Intl` using the current language (`lt-LT` / `en-GB`). Never format dates by hand.
- **Scores:** display half-points as `½` in both languages (e.g. `3½`), not `3.5`.
- **Errors from Rust:** Rust returns error **codes** (enum variants), never user-facing text. The frontend translates them via `errors.<code>` keys.
- **Print views / PDF:** printed in the currently selected language. A print view can also take an explicit language, so pairings can be printed in English for foreign players.
- **Player names:** never translated or transliterated. Store them exactly as entered, with full Unicode (ą, č, ę, ė, į, š, ų, ū, ž). Sorting uses Lithuanian collation (`Intl.Collator('lt')`).
- **Fonts:** check that all fonts (UI and print) render Lithuanian characters.

## Domain rules (must never break)

- A player is paired at most once per round.
- A player receives at most one bye per tournament (unless the tournament settings allow more).
- Two players do not meet twice in a Swiss tournament.
- Results: `1-0`, `½-½`, `0-1`, forfeits (`+/-`, `-/+`, `-/-`), bye. Store them as an enum, never as strings or floats.
- Scores are stored as half-points (integers), never floats.
- **Once a round is closed, its results are immutable.** Corrections create a correction record with a reason and timestamp.
- Standings and tiebreaks are always computed from results, never stored as the source of truth.
- Tiebreaks follow FIDE definitions (Buchholz, Buchholz Cut-1, Sonneborn-Berger, Direct encounter, number of wins…). Add a reference test for each one.

## Database

- Schema changes go through new migrations only. Never edit an existing migration.
- Use transactions for anything that changes more than one row (e.g. saving a round's pairings).
- Store timestamps in UTC.

## Testing expectations

- Every change in `domain`, `pairing` or `trf` comes with tests.
- Pairings and standings: insta snapshot tests using realistic data from `fixtures/`.
- Invariants above: cover with proptest where practical.
- TRF: round-trip test (import → export → identical file) for every fixture.
- Run `cargo test --workspace` and `cargo clippy` before saying a task is done.

## Workflow

- For any non-trivial feature, propose a plan first and wait for approval.
- Keep changes small and focused; one feature per change.
- Don't add new dependencies or new crates without asking.
- If the spec is unclear about a chess rule, ask. Don't guess.

## Terminology (LT / EN)

| EN | LT |
|---|---|
| Tournament | Turnyras |
| Round | Ratas |
| Pairing | Poravimas |
| Bye | Laisvas ratas |
| Forfeit | Pralaimėjimas be žaidimo |
| Standings | Turnyrinė lentelė |
| Tiebreak | Papildomas rodiklis |
| Arbiter | Teisėjas |
