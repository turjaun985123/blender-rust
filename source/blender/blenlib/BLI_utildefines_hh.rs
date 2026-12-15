//! Rust port of upstream Blender file `source/blender/blenlib/BLI_utildefines.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_utildefines.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 635;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! General utility macros/functions. Most C macros become `macro_rules`
//! or plain functions. Omissions: struct-after byte surgery
//! (`MEMCPY_STRUCT_AFTER` etc. — no safe Rust equivalent; the byte-level
//! helpers `memory_is_zero`/`value_is_zero_memory` are kept),
//! `UNPACK*_EX` token pasting, and `UNUSED_FUNCTION` naming.

use std::cmp::Ordering;

pub const INIT_MINMAX_VALUE: f32 = 1.0e30;

/// `INIT_MINMAX`: min = +1e30, max = -1e30 per component (3D).
pub fn init_minmax(min: &mut [f32; 3], max: &mut [f32; 3]) {
    *min = [INIT_MINMAX_VALUE; 3];
    *max = [-INIT_MINMAX_VALUE; 3];
}
/// `INIT_MINMAX2` (2D).
pub fn init_minmax2(min: &mut [f32; 2], max: &mut [f32; 2]) {
    *min = [INIT_MINMAX_VALUE; 2];
    *max = [-INIT_MINMAX_VALUE; 2];
}

/// `SWAP` is `core::mem::swap`; `SHIFT3`/`SHIFT4` rotate values:
/// shift3: a<-c, c<-b, b<-old a. shift4: a<-d, d<-c, c<-b, b<-old a.
pub fn shift3<T>(a: &mut T, b: &mut T, c: &mut T) {
    core::mem::swap(a, b);
    core::mem::swap(a, c);
}
pub fn shift4<T>(a: &mut T, b: &mut T, c: &mut T, d: &mut T) {
    core::mem::swap(a, b);
    core::mem::swap(a, c);
    core::mem::swap(a, d);
}

/// `ELEM(v, a, b, ...)`: is `v` equal to any of the rest?
#[macro_export]
macro_rules! elem {
    ($v:expr $(, $a:expr)+) => {{ let v = &$v; false $(|| *v == $a)+ }};
}

/// `IS_EQ` (double) / `IS_EQF` (float): within `FLT_EPSILON`.
pub fn is_eq(a: f64, b: f64) -> bool { (a - b).abs() < f64::from(f32::EPSILON) }
pub fn is_eqf(a: f32, b: f32) -> bool { (a - b).abs() < f32::EPSILON }
/// `IS_EQT`: |a-b| <= c.
pub fn is_eqt<T: PartialOrd + core::ops::Sub<Output = T>>(a: T, b: T, c: T) -> bool
where T: Copy {
    if a > b { a - b <= c } else { b - a <= c }
}
/// `IN_RANGE` / `IN_RANGE_INCL`: a strictly/weakly between b and c,
/// in either order.
pub fn in_range<T: PartialOrd>(a: T, b: T, c: T) -> bool {
    if b < c { b < a && a < c } else { c < a && a < b }
}
pub fn in_range_incl<T: PartialOrd>(a: T, b: T, c: T) -> bool {
    if b < c { b <= a && a <= c } else { c <= a && a <= b }
}
/// `DECIMAL_DIGITS_BOUND(t)`: upper bound on decimal digits.
pub const fn decimal_digits_bound(byte_size: usize) -> usize {
    241 * byte_size / 100 + 1
}

pub const fn is_power_of_2(x: i64) -> bool {
    debug_assert!(x >= 0);
    x & (x - 1) == 0
}
pub const fn log2_floor(x: i64) -> i64 {
    debug_assert!(x >= 0);
    if x <= 1 { 0 } else { 1 + log2_floor(x >> 1) }
}
pub const fn log2_ceil(x: i64) -> i64 {
    debug_assert!(x >= 0);
    if is_power_of_2(x) { log2_floor(x) } else { log2_floor(x) + 1 }
}
pub const fn power_of_2_max(x: i64) -> i64 {
    debug_assert!(x >= 0);
    1i64 << log2_ceil(x)
}

/// `CLAMP`/`CLAMP_MAX`/`CLAMP_MIN` mutate in place upstream.
pub fn clamp<T: PartialOrd>(a: &mut T, b: T, c: T) {
    if *a < b { *a = b; } else if *a > c { *a = c; }
}
pub fn clamp_max<T: PartialOrd>(a: &mut T, c: T) {
    if *a > c { *a = c; }
}
pub fn clamp_min<T: PartialOrd>(a: &mut T, b: T) {
    if *a < b { *a = b; }
}

/// `UNPACK2/3/4`: array as tuple.
pub fn unpack2<T: Copy>(a: [T; 2]) -> (T, T) { (a[0], a[1]) }
pub fn unpack3<T: Copy>(a: [T; 3]) -> (T, T, T) { (a[0], a[1], a[2]) }
pub fn unpack4<T: Copy>(a: [T; 4]) -> (T, T, T, T) { (a[0], a[1], a[2], a[3]) }

/// `ARRAY_HAS_ITEM`: pointer lies within `[start, start+len)`.
pub fn array_has_item<T>(item: *const T, start: *const T, len: usize) -> bool {
    let offset = (item as usize).wrapping_sub(start as usize);
    offset < len.wrapping_mul(core::mem::size_of::<T>())
        && offset % core::mem::size_of::<T>().max(1) == 0
}

/// `ARRAY_SET_ITEMS(v, a, b, ...)`.
#[macro_export]
macro_rules! array_set_items {
    ($v:expr $(, $a:expr)+) => {{
        let mut _i = 0usize;
        $( $v[_i] = $a; _i += 1; )+
        let _ = _i;
    }};
}

/// `POINTER_OFFSET`: byte-offset a pointer, keeping its type.
///
/// # Safety
/// Result must stay within (or one past) the same allocation.
pub unsafe fn pointer_offset<T>(v: *const T, ofs: isize) -> *const T {
    // SAFETY: caller guarantees the offset stays in bounds.
    unsafe { v.cast::<u8>().offset(ofs).cast::<T>() }
}
/// `POINTER_FROM_INT`/`POINTER_AS_INT` (int stored in a pointer).
pub fn pointer_from_int(i: i32) -> *mut core::ffi::c_void {
    i as isize as *mut core::ffi::c_void
}
pub fn pointer_as_int(p: *const core::ffi::c_void) -> i32 { p as isize as i32 }
pub fn pointer_from_uint(i: u32) -> *mut core::ffi::c_void {
    i as usize as *mut core::ffi::c_void
}
pub fn pointer_as_uint(p: *const core::ffi::c_void) -> u32 { p as usize as u32 }

/// `memory_is_zero`: every byte zero (padding included upstream).
pub fn memory_is_zero(data: &[u8]) -> bool { data.iter().all(|&b| b == 0) }
/// `value_is_zero_memory` for the scalar cases upstream special-cases.
pub trait ValueIsZeroMemory { fn value_is_zero_memory(&self) -> bool; }
macro_rules! zero_impl {
    ($($t:ty),*) => { $( impl ValueIsZeroMemory for $t {
        fn value_is_zero_memory(&self) -> bool { *self == 0 }
    } )* };
}
zero_impl!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);
impl ValueIsZeroMemory for f32 {
    fn value_is_zero_memory(&self) -> bool { self.to_bits() == 0 }
}
impl ValueIsZeroMemory for f64 {
    fn value_is_zero_memory(&self) -> bool { self.to_bits() == 0 }
}
impl<T> ValueIsZeroMemory for *const T {
    fn value_is_zero_memory(&self) -> bool { self.is_null() }
}

/// `STRINGIFY` is `stringify!`. String compare macros:
pub fn streq(a: &str, b: &str) -> bool { a == b }
pub fn strcaseeq(a: &str, b: &str) -> bool { a.eq_ignore_ascii_case(b) }
pub fn streqlen(a: &str, b: &str, n: usize) -> bool {
    a.as_bytes().iter().take(n).eq(b.as_bytes().iter().take(n))
        && a.len().min(n) == b.len().min(n)
}
pub fn strcaseeqlen(a: &str, b: &str, n: usize) -> bool {
    a.as_bytes().iter().take(n).map(u8::to_ascii_lowercase)
        .eq(b.as_bytes().iter().take(n).map(u8::to_ascii_lowercase))
        && a.len().min(n) == b.len().min(n)
}
pub fn strprefix(a: &str, b: &str) -> bool { a.starts_with(b) }
pub fn strcmp_order(a: &str, b: &str) -> Ordering { a.cmp(b) }

/// `UNUSED_VARS(...)`: silence unused warnings.
#[macro_export]
macro_rules! unused_vars {
    ($($v:expr),* $(,)?) => {{ $( let _ = &$v; )* }};
}
/// `LIKELY`/`UNLIKELY`: no stable branch hint; identity.
pub fn likely(x: bool) -> bool { x }
pub fn unlikely(x: bool) -> bool { x }

/// `SET_FLAG_FROM_TEST(value, test, flag)` for integer flag words.
pub fn set_flag_from_test<T>(value: &mut T, test: bool, flag: T)
where
    T: Copy + core::ops::BitOrAssign + core::ops::BitAndAssign + core::ops::Not<Output = T>,
{
    if test { *value |= flag; } else { *value &= !flag; }
}

/// `EXPR_NOP`: type-check an expression without evaluating it.
#[macro_export]
macro_rules! expr_nop {
    ($e:expr) => {{ if false { let _ = $e; } }};
}

/// `ARRAY_SIZE` / `BOUNDED_ARRAY_TYPE_SIZE`.
pub const fn array_size<T, const N: usize>(_arg: &[T; N]) -> usize { N }
pub const fn bounded_array_type_size<T, const N: usize>() -> usize { N }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn math_helpers() {
        assert!(is_power_of_2(16) && !is_power_of_2(15));
        assert_eq!(log2_floor(17), 4);
        assert_eq!(log2_ceil(17), 5);
        assert_eq!(power_of_2_max(17), 32);
        assert_eq!(decimal_digits_bound(1), 3);
        assert!(in_range(5, 10, 0) && !in_range(10, 0, 10));
        assert!(in_range_incl(10, 0, 10));
        assert!(is_eqf(1.0, 1.0) && is_eq(1.0, 1.0) && is_eqt(1.0f32, 1.1, 0.2));
    }
    #[test]
    fn macros_and_misc() {
        assert!(crate::elem!(2, 1, 2, 3));
        assert!(!crate::elem!(4, 1, 2, 3));
        let mut v = [0; 3];
        crate::array_set_items!(v, 7, 8, 9);
        assert_eq!(v, [7, 8, 9]);
        let (mut a, mut b, mut c) = (1, 2, 3);
        shift3(&mut a, &mut b, &mut c);
        assert_eq!((a, b, c), (3, 1, 2));
        let mut x = 5;
        clamp(&mut x, 0, 3);
        assert_eq!(x, 3);
        assert!(strcaseeq("AbC", "aBc") && strprefix("blender", "blend"));
        assert!(memory_is_zero(&[0, 0]) && !memory_is_zero(&[0, 1]));
        assert_eq!(array_size(&[1, 2, 3]), 3);
        let mut flags = 0u32;
        set_flag_from_test(&mut flags, true, 0b100);
        assert_eq!(flags, 0b100);
        crate::unused_vars!(x, flags);
        crate::expr_nop!(x + 1);
    }
}
