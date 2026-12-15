//! Rust equivalent of upstream Blender file `source/blender/io/common/IO_validate.hh`.
//! Validation utilities for importers; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/IO_validate.hh";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written";

/// Check if size fits in an `i32` as used by Blender geometry types.
pub fn size_fits_in_int(size: i64) -> bool {
    size >= 0 && size <= i32::MAX as i64
}

/// Check if index fits in the range.
pub fn index_in_range(index: i64, size: i64) -> bool {
    index >= 0 && index < size
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sizes() {
        assert!(size_fits_in_int(0));
        assert!(size_fits_in_int(i32::MAX as i64));
        assert!(!size_fits_in_int(i32::MAX as i64 + 1));
        assert!(!size_fits_in_int(-1));
    }
    #[test]
    fn indices() {
        assert!(index_in_range(0, 1));
        assert!(!index_in_range(1, 1));
        assert!(!index_in_range(-1, 5));
        assert!(!index_in_range(0, 0));
    }
}
