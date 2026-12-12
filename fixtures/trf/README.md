# TRF fixtures

Tournament Report Files in the FIDE TRF16 layout, read and written back byte for byte
by `crates/chessforge-trf/tests/export.rs` (lines end with CR LF).

- `candidates-2026.trf`: the 2026 Candidates as exported by ChessForge (see `../candidates-2026/`).
- `club-event.trf`: a 5-player round-robin exported by ChessForge: byes, a correction,
  a withdrawal with games annulled and one with the remaining games forfeited.
- `swiss-example.trf`: a hand-made 3-round Swiss with every bye and forfeit code
  (U, H, F, +, -, D), a round-date line (132) and bbpPairings extension lines (XXR, XXC, BB?).
