//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_tempfile_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (temp directory path) below the
//! header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_tempfile_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 29;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

/// Path separator (`SEP` upstream).
pub const SEP: char = std::path::MAIN_SEPARATOR;

/// Upstream `BLI_temp_directory_path_get`: absolute temp directory path
/// ending with a separator.
pub fn bli_temp_directory_path_get() -> String {
    let mut path = std::env::temp_dir();
    if !path.is_absolute() {
        if let Ok(cwd) = std::env::current_dir() {
            path = cwd.join(path);
        }
    }
    let mut result = path.to_string_lossy().into_owned();
    if !result.ends_with(SEP) {
        result.push(SEP);
    }
    result
}

/// Upstream `BLI_exists`.
pub fn bli_exists(path: &str) -> bool {
    std::path::Path::new(path).exists()
}

/// Upstream `BLI_is_dir`.
pub fn bli_is_dir(path: &str) -> bool {
    std::path::Path::new(path).is_dir()
}

/// Upstream `BLI_path_is_abs_from_cwd`.
pub fn bli_path_is_abs_from_cwd(path: &str) -> bool {
    std::path::Path::new(path).is_absolute()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bli_temp_directory_path_get_test() {
        let temp_dir = bli_temp_directory_path_get();

        assert_ne!(temp_dir, "");

        assert_eq!(temp_dir.chars().last(), Some(SEP));

        assert!(bli_exists(&temp_dir));
        assert!(bli_is_dir(&temp_dir));

        assert!(bli_path_is_abs_from_cwd(&temp_dir));
    }
}
