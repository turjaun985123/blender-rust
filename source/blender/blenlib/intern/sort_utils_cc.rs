//! Rust port of upstream Blender file `source/blender/blenlib/intern/sort_utils.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/sort_utils.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 83;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! qsort comparators reading the leading sort value of each element.

#[derive(Debug, Clone, Copy)]
pub struct SortAnyByFloat { pub sort_value: f32 }
#[derive(Debug, Clone, Copy)]
pub struct SortAnyByInt { pub sort_value: i32 }
#[derive(Debug, Clone, Copy)]
pub struct SortAnyByPtr { pub sort_value: *const core::ffi::c_void }

pub fn bli_sortutil_cmp_float(a: &SortAnyByFloat, b: &SortAnyByFloat) -> i32 {
    if a.sort_value > b.sort_value { 1 }
    else if a.sort_value < b.sort_value { -1 }
    else { 0 }
}
pub fn bli_sortutil_cmp_float_reverse(a: &SortAnyByFloat, b: &SortAnyByFloat) -> i32 {
    bli_sortutil_cmp_float(b, a)
}
pub fn bli_sortutil_cmp_int(a: &SortAnyByInt, b: &SortAnyByInt) -> i32 {
    a.sort_value.cmp(&b.sort_value) as i32
}
pub fn bli_sortutil_cmp_int_reverse(a: &SortAnyByInt, b: &SortAnyByInt) -> i32 {
    bli_sortutil_cmp_int(b, a)
}

/// Raw-pointer forms for C `qsort` interop.
///
/// # Safety
/// Both pointers must point to a live struct whose first field is an
/// `f32` (float forms) or `i32` (int forms) sort value.
pub unsafe fn bli_sortutil_cmp_float_raw(a: *const core::ffi::c_void,
                                         b: *const core::ffi::c_void) -> i32 {
    // SAFETY: caller guarantees the leading-field layout above.
    unsafe {
        bli_sortutil_cmp_float(&*a.cast::<SortAnyByFloat>(),
                               &*b.cast::<SortAnyByFloat>())
    }
}
/// # Safety
/// See `bli_sortutil_cmp_float_raw`.
pub unsafe fn bli_sortutil_cmp_int_raw(a: *const core::ffi::c_void,
                                       b: *const core::ffi::c_void) -> i32 {
    // SAFETY: caller guarantees the leading-field layout above.
    unsafe {
        bli_sortutil_cmp_int(&*a.cast::<SortAnyByInt>(), &*b.cast::<SortAnyByInt>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordering() {
        let (a, b) = (SortAnyByFloat { sort_value: 1.5 }, SortAnyByFloat { sort_value: 2.5 });
        assert_eq!(bli_sortutil_cmp_float(&a, &b), -1);
        assert_eq!(bli_sortutil_cmp_float_reverse(&a, &b), 1);
        let (x, y) = (SortAnyByInt { sort_value: 7 }, SortAnyByInt { sort_value: 7 });
        assert_eq!(bli_sortutil_cmp_int(&x, &y), 0);
    }
}
