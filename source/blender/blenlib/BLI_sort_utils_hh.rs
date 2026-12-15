//! Rust port of upstream Blender file `source/blender/blenlib/BLI_sort_utils.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_sort_utils.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 43;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! Sort key/value pair structs. `sort_value` stays first so comparator
//! functions can be reused across pair types (upstream note).

use std::cmp::Ordering;
use std::ffi::c_void;

#[derive(Debug, Clone, Copy)]
pub struct SortPtrByFloat { pub sort_value: f32, pub data: *mut c_void }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SortIntByFloat { pub sort_value: f32, pub data: i32 }
#[derive(Debug, Clone, Copy)]
pub struct SortPtrByInt { pub sort_value: i32, pub data: *mut c_void }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortIntByInt { pub sort_value: i32, pub data: i32 }

/// qsort-style comparators on the leading sort value. NaN compares equal
/// to everything, matching upstream's `>`/`<` fall-through to 0.
pub fn bli_sortutil_cmp_float(a: f32, b: f32) -> i32 {
    if a > b { 1 } else if a < b { -1 } else { 0 }
}
pub fn bli_sortutil_cmp_float_reverse(a: f32, b: f32) -> i32 {
    bli_sortutil_cmp_float(b, a)
}
pub fn bli_sortutil_cmp_int(a: i32, b: i32) -> i32 {
    match a.cmp(&b) { Ordering::Less => -1, Ordering::Equal => 0, Ordering::Greater => 1 }
}
pub fn bli_sortutil_cmp_int_reverse(a: i32, b: i32) -> i32 {
    bli_sortutil_cmp_int(b, a)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn comparators() {
        assert_eq!(bli_sortutil_cmp_float(2.0, 1.0), 1);
        assert_eq!(bli_sortutil_cmp_float(f32::NAN, 1.0), 0);
        assert_eq!(bli_sortutil_cmp_int_reverse(1, 2), 1);
        let mut v = [SortIntByInt { sort_value: 3, data: 0 },
                     SortIntByInt { sort_value: 1, data: 1 }];
        v.sort_by(|a, b| bli_sortutil_cmp_int(a.sort_value, b.sort_value).cmp(&0));
        assert_eq!(v[0].sort_value, 1);
    }
}
