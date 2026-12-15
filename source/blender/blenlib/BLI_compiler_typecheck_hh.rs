//! Rust port of upstream Blender file `source/blender/blenlib/BLI_compiler_typecheck.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_compiler_typecheck.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 682;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! Compile-time type checks. Upstream needs hundreds of lines of
//! preprocessor overloads; Rust's type system does the work, so each
//! check is a typed binding that fails to compile on mismatch and is
//! a no-op at run time.

use std::any::TypeId;

/// `CHECK_TYPE(var, type)`: assert `$var` has exactly type `$t`.
#[macro_export]
macro_rules! check_type {
    ($var:expr, $t:ty) => {{
        let _: &$t = &$var;
    }};
}
/// `CHECK_TYPE_PAIR(a, b)` / `_INLINE`: both have the same type.
#[macro_export]
macro_rules! check_type_pair {
    ($a:expr, $b:expr) => {{
        fn _same<T>(_: &T, _: &T) {}
        _same(&$a, &$b);
    }};
}
/// `CHECK_TYPE_INLINE(val, type)` and `_NONCONST`: value has type `$t`
/// (mutability is not a type property in Rust; `&mut` binding form).
#[macro_export]
macro_rules! check_type_inline {
    ($val:expr, $t:ty) => {{
        let _: $t = $val;
    }};
}
#[macro_export]
macro_rules! check_type_inline_nonconst {
    ($var:expr, $t:ty) => {{
        let _: &mut $t = &mut $var;
    }};
}
/// `CHECK_TYPE_NONCONST(var)`: `$var` is mutably borrowable.
#[macro_export]
macro_rules! check_type_nonconst {
    ($var:expr) => {{
        let _ = &mut $var;
    }};
}
/// `CHECK_TYPE_ANY(var, T1, T2, ...)`: type of `$var` is one of the
/// listed types. Checked via `TypeId` (needs `'static`); returns bool
/// so it can also be used in assertions, unlike the C macro.
#[macro_export]
macro_rules! check_type_any {
    ($var:expr $(, $t:ty)+) => {{
        fn _id<T: 'static>(_: &T) -> core::any::TypeId { core::any::TypeId::of::<T>() }
        let id = _id(&$var);
        false $(|| id == core::any::TypeId::of::<$t>())+
    }};
}
/// `GENERIC_TYPE_ANY`: same test given only a type, not a value.
pub fn generic_type_any<T: 'static>(candidates: &[TypeId]) -> bool {
    candidates.contains(&TypeId::of::<T>())
}
#[macro_export]
macro_rules! generic_type_any {
    ($t:ty $(, $c:ty)+) => {{
        let id = core::any::TypeId::of::<$t>();
        false $(|| id == core::any::TypeId::of::<$c>())+
    }};
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks_pass() {
        let mut x: i32 = 3;
        let y: i32 = 4;
        crate::check_type!(x, i32);
        crate::check_type_pair!(x, y);
        crate::check_type_inline!(x + y, i32);
        crate::check_type_inline_nonconst!(x, i32);
        crate::check_type_nonconst!(x);
        assert!(crate::check_type_any!(x, f32, i32, bool));
        assert!(!crate::check_type_any!(x, f32, bool));
        assert!(crate::generic_type_any!(i32, f32, i32));
        assert!(generic_type_any::<i32>(&[TypeId::of::<f32>(), TypeId::of::<i32>()]));
    }
}
