# bbpPairings reference cases

Test cases from bbpPairings 6.0.0 (`test/tests/`), https://github.com/BieremaBoyzProgramming/bbpPairings,
Apache License 2.0 (see `apps/desktop/binaries/bbpPairings-Apache-2.0.txt`). Copied unchanged,
renamed from `.input` / `.output.expected`:

- `dutch_2025_C5.trf` / `.expected`: Dutch system (2025 rules), round 3 with a player absent.
- `dutch_2025_C9.trf` / `.expected`: Dutch system (2025 rules).

`crates/chessforge-pairing/tests/bbp.rs` pairs each one through `BbpPairer` and compares
with the expected pairings.
