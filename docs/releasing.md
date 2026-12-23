# Releasing Duelio

GitHub builds every platform from a version tag (`.github/workflows/release.yml`)
and puts the files on a **draft** release. Nothing is public until you publish it.

## Steps

1. Set the new version in all three places (a test checks they agree):
   - `Cargo.toml` → `[workspace.package] version`
   - `apps/desktop/tauri.conf.json` → `version`
   - `frontend/package.json` → `version`
2. Add a `## vX.Y.Z` section to `CHANGELOG.md` with what changed (rename
   `## Unreleased` if there is one). The release
   build copies it into the release under "What's Changed".
3. Run the checks (see `CLAUDE.md`), commit, and push `main`.
4. Tag and push the tag:

   ```bash
   git tag v2.1.0
   git push origin v2.1.0
   ```

5. Wait for the **Release** workflow on GitHub (Actions tab, about 15–25 minutes).
6. On GitHub → Releases, open the draft **Duelio v2.1.0**, check the files
   and the notes, and click **Publish release**.

If a build fails, fix it, delete the draft release and the tag
(`git push --delete origin v2.1.0`, `git tag -d v2.1.0`), and tag again.

## What the release contains

| Platform | Install | Portable |
|---|---|---|
| macOS (Apple Silicon, Intel) | `.dmg` | `…_macos_…_portable.zip` |
| Windows (x64) | `…_x64-setup.exe`, `.msi` | `…_windows_x64_portable.zip` |
| Linux (x64) | `.deb`, `.rpm` | `.AppImage` |

## Portable mode

When a file named `portable` (or a folder named `data`) is next to the app, the
database is kept in that `data` folder instead of the system's app-data folder.
"Next to the app" means beside `Duelio.exe` (Windows), beside `Duelio.app`
(macOS), or beside the `.AppImage` file (Linux). The portable zips include the
`portable` file; for the AppImage, create an empty `portable` file beside it.

## Unsigned builds

The builds are not code-signed, so the first start shows a warning:

- **macOS:** the app is signed ad hoc (`bundle.macOS.signingIdentity: "-"`), so
  macOS says it "can't be verified" → System Settings → Privacy & Security →
  **Open Anyway**. If a copy still says it "is damaged", run
  `xattr -dr com.apple.quarantine <path to the app or its folder>`. Removing the
  warning entirely needs an Apple Developer account (99 USD a year) for signing
  and notarization.
- **Windows:** "Windows protected your PC" → **More info** → **Run anyway**.
  Removing it needs a code-signing certificate.

## bbpPairings

The Swiss pairing program is bundled with the app. The macOS builds are committed
in `apps/desktop/binaries/` (`scripts/build-bbppairings.sh`). The Windows and
Linux builds are bbpPairings' official 6.0.0 releases, downloaded during the
release and checked by SHA-256 (`scripts/fetch-bbppairings.sh`). The Linux one
needs the system's C++ library (`libstdc++`), present on usual desktop distributions.
