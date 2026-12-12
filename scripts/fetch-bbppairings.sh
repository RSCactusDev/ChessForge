#!/usr/bin/env bash
# Puts bbpPairings' official 6.0.0 build for Windows or Linux (x86_64) into
# apps/desktop/binaries/, named as Tauri's `externalBin` expects. Used by the
# release workflow; the macOS builds are committed (scripts/build-bbppairings.sh).
#
# Usage: scripts/fetch-bbppairings.sh x86_64-pc-windows-msvc | x86_64-unknown-linux-gnu
# Each download is checked against a pinned SHA-256.
set -euo pipefail

VERSION="6.0.0"
BASE="https://github.com/BieremaBoyzProgramming/bbpPairings/releases/download/v${VERSION}"

target="${1:?usage: fetch-bbppairings.sh <rust target triple>}"
case "$target" in
  x86_64-pc-windows-msvc)
    file="bbpPairings-v${VERSION}-x86_64-pc-windows.zip"
    sha="d2bfc61cbd291a5458f18adccb43b19b6f1be40a9c0cc86a5142b605298dc0d7"
    out_name="bbpPairings-${target}.exe"
    ;;
  x86_64-unknown-linux-gnu)
    file="bbpPairings-v${VERSION}-x86_64-pc-linux.tar.gz"
    sha="bffd2d5a4dc9d86eb3d9886339e8ca446d88683f77559f0889ea0d2040e7d827"
    out_name="bbpPairings-${target}"
    ;;
  *apple-darwin)
    echo "macOS builds are committed in apps/desktop/binaries/; nothing to fetch."
    exit 0
    ;;
  *)
    echo "No official bbpPairings build for $target" >&2
    exit 1
    ;;
esac

root="$(cd "$(dirname "$0")/.." && pwd)"
out="$root/apps/desktop/binaries"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

echo "Downloading $file…"
curl -fsSL -o "$work/$file" "$BASE/$file"

if command -v sha256sum >/dev/null; then
  actual="$(sha256sum "$work/$file" | cut -d' ' -f1)"
else
  actual="$(shasum -a 256 "$work/$file" | cut -d' ' -f1)"
fi
if [ "$actual" != "$sha" ]; then
  echo "Checksum mismatch for $file: $actual" >&2
  exit 1
fi

mkdir "$work/x"
case "$file" in
  *.zip)
    # Git Bash on Windows has no unzip; GitHub's Windows machines have 7-Zip and PowerShell.
    if command -v unzip >/dev/null; then
      unzip -q "$work/$file" -d "$work/x"
    elif command -v 7z >/dev/null; then
      7z x -y -o"$work/x" "$work/$file" >/dev/null
    else
      powershell -NoProfile -Command "Expand-Archive -LiteralPath '$(cygpath -w "$work/$file")' -DestinationPath '$(cygpath -w "$work/x")'"
    fi
    ;;
  *.tar.gz) tar -xzf "$work/$file" -C "$work/x" ;;
esac

# Both archives name the program bbpPairings.exe (the Linux one too).
cp "$work/x/bbpPairings-v${VERSION}/bbpPairings.exe" "$out/$out_name"
chmod +x "$out/$out_name"
echo "Wrote apps/desktop/binaries/$out_name"
