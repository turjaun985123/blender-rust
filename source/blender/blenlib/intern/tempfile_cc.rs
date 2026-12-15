//! Rust port of upstream Blender file `source/blender/blenlib/intern/tempfile.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/tempfile.cc";
pub const ORIGINAL_LINES: u32 = 76;
pub const STATUS: &str = "written";

//! Temporary-directory resolution. Validation only checks the path
//! is non-empty and an existing directory (writability is the
//! caller's problem, per upstream's note); the result is made
//! absolute with a trailing slash so it never depends on the CWD.

use std::path::{Path, PathBuf};

/// `BLI_temp_directory_path_copy_if_valid`.
pub fn bli_temp_directory_path_copy_if_valid(dirpath: &str) -> Option<PathBuf> {
    // Collapse leading `//` (treated as relative elsewhere in Blender).
    let mut p = dirpath;
    while p.starts_with("//") {
        p = &p[1..];
    }
    if p.is_empty() || !Path::new(p).is_dir() {
        return None;
    }
    let abs = if Path::new(p).is_absolute() {
        PathBuf::from(p)
    } else {
        std::env::current_dir().ok()?.join(p)
    };
    // `BLI_path_slash_ensure`.
    let mut s = abs.into_os_string();
    if !s.to_string_lossy().ends_with('/') {
        s.push("/");
    }
    Some(PathBuf::from(s))
}

/// `BLI_temp_directory_path_get`: `$TEMP`/`$TMPDIR`, else `/tmp/`.
pub fn bli_temp_directory_path_get() -> PathBuf {
    let var = if cfg!(windows) { "TEMP" } else { "TMPDIR" };
    if let Ok(v) = std::env::var(var) {
        if let Some(p) = bli_temp_directory_path_copy_if_valid(&v) {
            return p;
        }
    }
    PathBuf::from("/tmp/")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relative_becomes_absolute() {
        let cwd = std::env::current_dir().unwrap();
        let p = bli_temp_directory_path_copy_if_valid(".").unwrap();
        assert!(p.is_absolute());
        assert!(p.starts_with(&cwd));
        assert!(bli_temp_directory_path_copy_if_valid("").is_none());
    }
}
