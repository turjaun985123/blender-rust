//! Rust port of upstream Blender file `source/blender/blenlib/BLI_binary_search.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_binary_search.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 56;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Binary search by monotone predicate over a slice.

/// Index of the first element where `predicate` is true; the predicate
/// must stay true for all following elements. Returns the length when
/// it is false everywhere.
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

/// Index of the last element where `predicate` is true; the predicate
/// must be true for all previous elements. Returns -1 when false
/// everywhere.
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
    #[test]
    fn first_and_last() {
        let v = [1, 3, 5, 7, 9];
        assert_eq!(first_if(&v, |&x| x >= 5), 2);
        assert_eq!(first_if(&v, |&x| x >= 10), 5);
        assert_eq!(first_if(&v, |&x| x >= 0), 0);
        assert_eq!(last_if(&v, |&x| x <= 5), 2);
        assert_eq!(last_if(&v, |&x| x <= 0), -1);
        assert_eq!(last_if(&v, |&x| x <= 100), 4);
        let empty: [i32; 0] = [];
        assert_eq!(first_if(&empty, |_| true), 0);
        assert_eq!(last_if(&empty, |_| true), -1);
    }
}
