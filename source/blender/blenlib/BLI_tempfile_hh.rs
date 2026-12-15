//! Rust port of upstream Blender file `source/blender/blenlib/BLI_tempfile.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_tempfile.hh";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written";

//! Temporary-directory lookup. The implementations live in
//! `intern/tempfile.cc`; this header only declares them, so the Rust
//! port provides the same two entry points (see that file's port for
//! the shared logic notes).

use std::path::PathBuf;

/// `BLI_temp_directory_path_copy_if_valid`: validate `dirpath` and, if
/// it names an existing directory, return it absolute with a trailing
/// slash. Leading `//` runs are collapsed (Blender treats them as
/// relative elsewhere); empty/non-directory paths are rejected.
pub fn bli_temp_directory_path_copy_if_valid(dirpath: &str) -> Option<PathBuf> {
    let mut p = dirpath;
    while p.starts_with("//") {
        p = &p[1..];
    }
    if p.is_empty() || !std::path::Path::new(p).is_dir() {
        return None;
    }
    let abs = if std::path::Path::new(p).is_absolute() {
        PathBuf::from(p)
    } else {
        std::env::current_dir().ok()?.join(p)
    };
    let mut s = abs.into_os_string();
    if !s.to_string_lossy().ends_with('/') {
        s.push("/");
    }
    Some(PathBuf::from(s))
}

/// `BLI_temp_directory_path_get`: `$TEMP` (Windows) / `$TMPDIR`
/// (elsewhere) if valid, otherwise `/tmp/`.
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
    fn validation() {
        assert!(bli_temp_directory_path_copy_if_valid("").is_none());
        assert!(bli_temp_directory_path_copy_if_valid("/nonexistent-xyz").is_none());
        let tmp = bli_temp_directory_path_copy_if_valid("//tmp").unwrap();
        assert!(tmp.to_string_lossy().ends_with('/'));
        assert!(!bli_temp_directory_path_get().as_os_str().is_empty());
    }
}
