//! Rust port of upstream Blender file `source/blender/blenlib/BLI_fnmatch.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_fnmatch.hh";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written";

//! `fnmatch` flags. On POSIX upstream just includes `<fnmatch.h>`;
//! on Windows it declares the glibc-compatible constants below and
//! the implementation in `intern/fnmatch.cc` (ported there, where
//! the matcher itself lives).

/// No wildcard can ever match `/`.
pub const FNM_PATHNAME: i32 = 1 << 0;
/// Backslashes don't quote special chars.
pub const FNM_NOESCAPE: i32 = 1 << 1;
/// Leading `.` is matched only explicitly.
pub const FNM_PERIOD: i32 = 1 << 2;
/// Preferred GNU name for [`FNM_PATHNAME`].
pub const FNM_FILE_NAME: i32 = FNM_PATHNAME;
/// Ignore `/...` after a match.
pub const FNM_LEADING_DIR: i32 = 1 << 3;
/// Compare without regard to case.
pub const FNM_CASEFOLD: i32 = 1 << 4;
/// Return value when the pattern does not match.
pub const FNM_NOMATCH: i32 = 1;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flag_values() {
        assert_eq!((FNM_PATHNAME, FNM_NOESCAPE, FNM_PERIOD), (1, 2, 4));
        assert_eq!((FNM_LEADING_DIR, FNM_CASEFOLD, FNM_NOMATCH), (8, 16, 1));
    }
}
