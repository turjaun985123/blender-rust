//! Rust port of upstream Blender file `source/blender/blenlib/BLI_compiler_compat.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_compiler_compat.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 70;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Cross-platform compiler compatibility shims. In Rust these collapse
//! to native attributes; macros keep the upstream names usable.
//! Omissions: `alloca` (no stable Rust equivalent; use a `Vec` or a
//! fixed array) and `typeof` (type inference / generics instead).

/// Identity helper behind upstream `typeof` (strips references there;
/// here it simply pins the inferred type).
pub fn decltype_helper<T>(x: T) -> T { x }

/// `BLI_INLINE` -> `#[inline(always)]`.
#[macro_export]
macro_rules! bli_inline { ($item:item) => { #[inline(always)] $item }; }
/// `BLI_INLINE_METHOD` -> `#[inline(always)]` on a method.
#[macro_export]
macro_rules! bli_inline_method { ($item:item) => { #[inline(always)] $item }; }
/// `BLI_INLINE_LAMBDA`: closures have no inline attribute; no-op wrapper
/// for an expression.
#[macro_export]
macro_rules! bli_inline_lambda { ($e:expr) => { $e }; }
/// `BLI_NOINLINE` / `BLI_NOINLINE_NOCLONE` -> `#[inline(never)]`
/// (Rust has no clone-suppression attribute; that part is omitted).
#[macro_export]
macro_rules! bli_noinline { ($item:item) => { #[inline(never)] $item }; }
#[macro_export]
macro_rules! bli_noinline_noclone { ($item:item) => { #[inline(never)] $item }; }

#[cfg(test)]
mod tests {
    use super::*;
    crate::bli_inline! { fn inc(x: i32) -> i32 { x + 1 } }
    crate::bli_noinline! { fn dec(x: i32) -> i32 { x - 1 } }
    #[test]
    fn helpers() {
        assert_eq!(decltype_helper(3), 3);
        assert_eq!(inc(1), 2);
        assert_eq!(dec(1), 0);
        let f = crate::bli_inline_lambda!(|x: i32| x * 2);
        assert_eq!(f(4), 8);
    }
}
