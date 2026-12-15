//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_binary_search_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (binary_search::first_if/last_if)
//! below the header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_binary_search_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 52;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

/// Index of the first element where `predicate` is true (predicate must stay
/// true afterwards); length when false everywhere.
pub fn first_if<T, F: FnMut(&T) -> bool>(range: &[T], mut predicate: F) -> i64 {
    let mut lo = 0usize;
    let mut hi = range.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if predicate(&range[mid]) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo as i64
}

/// Index of the last element where `predicate` is true (predicate must be
/// true for all previous elements); -1 when false everywhere.
pub fn last_if<T, F: FnMut(&T) -> bool>(range: &[T], mut predicate: F) -> i64 {
    let mut lo = 0usize;
    let mut hi = range.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if predicate(&range[mid]) {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo as i64 - 1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value_pass(value: &bool) -> bool {
        *value
    }

    #[test]
    fn empty() {
        assert_eq!(first_if(&[] as &[bool], value_pass), 0);
        assert_eq!(last_if(&[] as &[bool], value_pass), -1);
    }

    #[test]
    fn one() {
        assert_eq!(first_if(&[true], value_pass), 0);
        assert_eq!(last_if(&[true], value_pass), 0);

        assert_eq!(first_if(&[false], value_pass), 1);
        assert_eq!(last_if(&[false], value_pass), -1);
    }

    #[test]
    fn multiple() {
        assert_eq!(first_if(&[true, true, true, true, true, true], value_pass), 0);
        assert_eq!(first_if(&[false, true, true, true, true, true], value_pass), 1);
        assert_eq!(first_if(&[false, false, true, true, true, true], value_pass), 2);
        assert_eq!(first_if(&[false, false, false, true, true, true], value_pass), 3);
        assert_eq!(first_if(&[false, false, false, false, true, true], value_pass), 4);
        assert_eq!(first_if(&[false, false, false, false, false, true], value_pass), 5);
        assert_eq!(first_if(&[false, false, false, false, false, false], value_pass), 6);

        assert_eq!(last_if(&[false, false, false, false, false, false], value_pass), -1);
        assert_eq!(last_if(&[true, false, false, false, false, false], value_pass), 0);
        assert_eq!(last_if(&[true, true, false, false, false, false], value_pass), 1);
        assert_eq!(last_if(&[true, true, true, false, false, false], value_pass), 2);
        assert_eq!(last_if(&[true, true, true, true, false, false], value_pass), 3);
        assert_eq!(last_if(&[true, true, true, true, true, false], value_pass), 4);
        assert_eq!(last_if(&[true, true, true, true, true, true], value_pass), 5);
    }
}
