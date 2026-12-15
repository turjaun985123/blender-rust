//! Rust port of upstream Blender file `source/blender/blenlib/intern/fileops_apple.mm` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/fileops_apple.mm";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written-partial";

//! macOS soft-delete (`BLI_delete_soft` via `NSFileManager
//! trashItemAtURL`). Without Objective-C interop crates, the macOS
//! path shells out to the system `osascript`/Finder trash is avoided;
//! instead this port moves the item into `~/.Trash` (the same folder
//! Finder uses), uniquifying the name. Omitted: exact Cocoa error
//! reporting and `resultingItemURL` semantics; on non-macOS this
//! returns the upstream-style failure. Path must be absolute
//! (upstream asserts `!BLI_path_is_rel`).

use std::path::{Path, PathBuf};

/// Error message upstream sets on failure.
pub const DELETE_SOFT_ERROR: &str = "The Cocoa API call to delete file or directory failed";

/// `BLI_delete_soft`: 0 on success, -1 with `r_error_message` set.
pub fn bli_delete_soft(filepath: &Path) -> Result<(), &'static str> {
    debug_assert!(filepath.is_absolute(), "BLI_delete_soft needs an absolute path");
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var_os("HOME").ok_or(DELETE_SOFT_ERROR)?;
        let trash = PathBuf::from(home).join(".Trash");
        std::fs::create_dir_all(&trash).map_err(|_| DELETE_SOFT_ERROR)?;
        let name = filepath.file_name().ok_or(DELETE_SOFT_ERROR)?;
        let mut dst = trash.join(name);
        let mut n = 1u32;
        while dst.exists() {
            dst = trash.join(format!("{} {}", name.to_string_lossy(), n));
            n += 1;
        }
        // rename fails across volumes; fall back to copy+remove for files.
        if std::fs::rename(filepath, &dst).is_err() {
            if filepath.is_dir() {
                return Err(DELETE_SOFT_ERROR);
            }
            std::fs::copy(filepath, &dst).map_err(|_| DELETE_SOFT_ERROR)?;
            std::fs::remove_file(filepath).map_err(|_| DELETE_SOFT_ERROR)?;
        }
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = filepath;
        Err(DELETE_SOFT_ERROR)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn non_macos_fails_cleanly() {
        #[cfg(not(target_os = "macos"))]
        assert_eq!(
            bli_delete_soft(Path::new("/tmp/whatever")),
            Err(DELETE_SOFT_ERROR)
        );
    }
}
