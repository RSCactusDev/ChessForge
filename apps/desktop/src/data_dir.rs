//! Where the database lives: the system's app-data folder, or, in portable mode,
//! a `data` folder next to the app (so it travels with a USB stick).
//!
//! Portable mode is on when a file named `portable` or a folder named `data` sits
//! next to the app. "Next to the app" means beside the executable on Windows, beside
//! `ChessForge.app` on macOS, and beside the `.AppImage` file on Linux.

use std::path::{Path, PathBuf};

/// The marker file that turns portable mode on.
pub const PORTABLE_MARKER: &str = "portable";
/// The folder the database is kept in, in portable mode.
pub const PORTABLE_DATA: &str = "data";

/// The folder the app is "in", as the user sees it.
///
/// `exe` is the running executable; `appimage` is the `APPIMAGE` variable Linux
/// AppImages set to the `.AppImage` file (their executable runs from a temporary mount).
pub fn app_location(exe: &Path, appimage: Option<&Path>) -> Option<PathBuf> {
    if let Some(image) = appimage {
        return image.parent().map(Path::to_path_buf);
    }
    let dir = exe.parent()?;
    // macOS: …/ChessForge.app/Contents/MacOS/chessforge → the folder holding ChessForge.app.
    let bundle = dir
        .ancestors()
        .find(|a| a.extension().is_some_and(|e| e.eq_ignore_ascii_case("app")));
    match bundle {
        Some(app) => app.parent().map(Path::to_path_buf),
        None => Some(dir.to_path_buf()),
    }
}

/// The portable data folder, if portable mode is on in `location`.
///
/// `exists` tells whether a path exists (the filesystem, passed in for tests).
pub fn portable_data_dir(location: &Path, exists: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    let data = location.join(PORTABLE_DATA);
    (exists(&location.join(PORTABLE_MARKER)) || exists(&data)).then_some(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exists_in(paths: &[&str]) -> impl Fn(&Path) -> bool {
        let paths: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
        move |p| paths.iter().any(|q| q == p)
    }

    #[test]
    fn the_app_is_where_the_user_put_it() {
        // Windows / plain executable: its own folder.
        assert_eq!(
            app_location(Path::new("/usb/ChessForge/chessforge.exe"), None),
            Some(PathBuf::from("/usb/ChessForge"))
        );
        // macOS: the folder holding the .app bundle, not the bundle's insides.
        assert_eq!(
            app_location(
                Path::new("/Volumes/USB/ChessForge.app/Contents/MacOS/chessforge"),
                None
            ),
            Some(PathBuf::from("/Volumes/USB"))
        );
        // Linux AppImage: beside the .AppImage file, not its temporary mount.
        assert_eq!(
            app_location(
                Path::new("/tmp/.mount_Chess123/usr/bin/chessforge"),
                Some(Path::new("/media/usb/ChessForge.AppImage"))
            ),
            Some(PathBuf::from("/media/usb"))
        );
    }

    #[test]
    fn portable_mode_needs_the_marker_or_the_data_folder() {
        let here = Path::new("/usb/ChessForge");
        assert_eq!(portable_data_dir(here, exists_in(&[])), None);
        assert_eq!(
            portable_data_dir(here, exists_in(&["/usb/ChessForge/portable"])),
            Some(PathBuf::from("/usb/ChessForge/data"))
        );
        assert_eq!(
            portable_data_dir(here, exists_in(&["/usb/ChessForge/data"])),
            Some(PathBuf::from("/usb/ChessForge/data"))
        );
        // A marker somewhere else doesn't count.
        assert_eq!(portable_data_dir(here, exists_in(&["/usb/portable"])), None);
    }
}
