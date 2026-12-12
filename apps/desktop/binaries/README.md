# Sidecar programs

`bbpPairings` 6.0.0 (FIDE Dutch Swiss pairing, 2025 rules effective February 2026),
from https://github.com/BieremaBoyzProgramming/bbpPairings. Apache License 2.0:
see `bbpPairings-LICENSE.txt` and `bbpPairings-Apache-2.0.txt`.

One build per platform, named with its Rust target triple as Tauri's `externalBin`
expects. Tauri copies the right one next to the app's executable as `bbpPairings`
(`bbpPairings.exe` on Windows).

- `bbpPairings-aarch64-apple-darwin`: Apple Silicon Macs
- `bbpPairings-x86_64-apple-darwin`: Intel Macs
- `bbpPairings-x86_64-pc-windows-msvc.exe`, `bbpPairings-x86_64-unknown-linux-gnu`:
  not committed; the release workflow downloads bbpPairings' official builds with
  `scripts/fetch-bbppairings.sh` (pinned, checked by SHA-256).

Rebuild with `scripts/build-bbppairings.sh` (pinned version, checked by SHA-256;
the builds are tested against upstream's Dutch test cases).
