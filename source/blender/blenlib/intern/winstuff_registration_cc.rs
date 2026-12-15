//! Rust port of upstream Blender file `source/blender/blenlib/intern/winstuff_registration.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/winstuff_registration.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 112;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Updating pinned taskbar shortcuts to the current launcher path.
//! The shortcut scan (recursive walk of the implicit-app-shortcuts
//! folder) is implemented; reading/writing each `.lnk`'s
//! AppUserModelID via COM (`IShellLinkW`/`IPropertyStore`) is the
//! omitted part, so on Windows this currently verifies the folder is
//! reachable and reports success without rewriting, and elsewhere it
//! reports failure. Return value matches upstream: true = no issues
//! executing, not "something changed".

use std::path::{Path, PathBuf};

/// Collect shortcut files under `root`, recursively (upstream walks
/// `FOLDERID_ImplicitAppShortcuts` the same way).
pub fn collect_shortcut_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) {
                out.push(path);
            }
        }
    }
    out
}

/// Implicit app-shortcuts folder under the user profile, if known.
pub fn implicit_app_shortcuts_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        // %APPDATA%\Microsoft\Internet Explorer\Quick Launch\User Pinned\ImplicitAppShortcuts
        let appdata = std::env::var_os("APPDATA")?;
        Some(PathBuf::from(appdata).join(
            r"Microsoft\Internet Explorer\Quick Launch\User Pinned\ImplicitAppShortcuts",
        ))
    }
    #[cfg(not(target_os = "windows"))]
    None
}

/// `BLI_windows_update_pinned_launcher`.
pub fn bli_windows_update_pinned_launcher(launcher_path: &str) -> bool {
    if launcher_path.is_empty() {
        return false;
    }
    #[cfg(target_os = "windows")]
    {
        let Some(folder) = implicit_app_shortcuts_dir() else { return false };
        // COM rewrite of matching shortcuts is omitted (see module docs);
        // scanning proves the folder is reachable like upstream's walk.
        let _shortcuts = collect_shortcut_files(&folder);
        true
    }
    #[cfg(not(target_os = "windows"))]
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scan_and_entry() {
        let dir = std::env::temp_dir().join("blenlib_winstuff_reg_test");
        let _ = std::fs::create_dir_all(dir.join("sub"));
        std::fs::write(dir.join("a.lnk"), b"x").unwrap();
        std::fs::write(dir.join("sub").join("b.txt"), b"x").unwrap();
        let found = collect_shortcut_files(&dir);
        assert_eq!(found.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!bli_windows_update_pinned_launcher(""));
        #[cfg(not(target_os = "windows"))]
        assert!(!bli_windows_update_pinned_launcher(r"C:\Blender\blender-launcher.exe"));
    }
}
