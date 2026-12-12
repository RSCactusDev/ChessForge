#!/usr/bin/env bash
# Builds the bbpPairings sidecar (FIDE Dutch Swiss pairing) for macOS and puts it in
# apps/desktop/binaries/, where Tauri bundles it with the app.
#
# Pinned to one release, checked by SHA-256. Needs Xcode's command-line tools
# (clang++ with C++20). Run from anywhere: scripts/build-bbppairings.sh
#
# Upstream's Makefile turns every warning into an error with a flag set made for
# older Clang, so the sources are compiled directly with its release settings
# (C++20, -O3, -DNDEBUG, LTO). Burstein stays compiled in: leaving it out doesn't
# build in 6.0.0. ChessForge only ever runs it with --dutch.
set -euo pipefail

VERSION="6.0.0"
SHA256="b7f95c0803131e38a56e8829bd062d9ad51908322dd6fef01380b2f612f58227"
URL="https://codeload.github.com/BieremaBoyzProgramming/bbpPairings/tar.gz/refs/tags/v${VERSION}"
MACOS_MIN="11.0"

root="$(cd "$(dirname "$0")/.." && pwd)"
out="$root/apps/desktop/binaries"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

echo "Downloading bbpPairings v${VERSION}…"
curl -fsSL -o "$work/source.tar.gz" "$URL"
echo "${SHA256}  $work/source.tar.gz" | shasum -a 256 -c - >/dev/null
mkdir "$work/src"
tar -xzf "$work/source.tar.gz" -C "$work/src" --strip-components 1

sources=()
while IFS= read -r file; do sources+=("$file"); done < <(find "$work/src/src" -name '*.cpp' | sort)

build() { # <clang arch> <Rust target triple>
  echo "Building for $2…"
  clang++ -std=c++20 -O3 -DNDEBUG -flto \
    -DVERSION_INFO="\"v${VERSION}\"" \
    -Wno-deprecated-declarations \
    -I "$work/src/src" \
    -arch "$1" -mmacosx-version-min="$MACOS_MIN" \
    "${sources[@]}" -o "$out/bbpPairings-$2"
}
build arm64 aarch64-apple-darwin
build x86_64 x86_64-apple-darwin

# Check each build against upstream's Dutch test cases.
for triple in aarch64-apple-darwin x86_64-apple-darwin; do
  run=("$out/bbpPairings-$triple")
  [[ "$triple" == x86_64-* && "$(uname -m)" == arm64 ]] && run=(arch -x86_64 "${run[@]}")
  if [[ "$triple" == x86_64-* && "$(uname -m)" == arm64 ]] && ! arch -x86_64 /usr/bin/true 2>/dev/null; then
    echo "Skipping the x86_64 test run (Rosetta isn't installed)."
    continue
  fi
  for t in dutch_2025_C5 dutch_2025_C9 issue_7; do
    "${run[@]}" --dutch "$work/src/test/tests/$t.input" -p "$work/$t.out"
    cmp -s "$work/$t.out" "$work/src/test/tests/$t.output.expected" ||
      { echo "bbpPairings test $t failed for $triple" >&2; exit 1; }
  done
done

cp "$work/src/LICENSE.txt" "$out/bbpPairings-LICENSE.txt"
cp "$work/src/Apache-2.0.txt" "$out/bbpPairings-Apache-2.0.txt"
echo "Done: $(ls "$out" | grep -c '^bbpPairings-.*-apple-darwin$') programs in apps/desktop/binaries/."
