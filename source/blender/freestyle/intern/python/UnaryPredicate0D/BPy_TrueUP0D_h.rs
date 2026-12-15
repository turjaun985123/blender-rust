//! Python wrapper declaration for TrueUP0D: always true.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryPredicate0D/BPy_TrueUP0D.h";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written";


/// Stand-in for the wrapped base predicate object (no CPython object layout).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BPy_UnaryPredicate0D { pub type_name: &'static str }
impl BPy_UnaryPredicate0D { pub fn new() -> Self { Self { type_name: "UnaryPredicate0D" } } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base: &'static str, pub flags: u32, pub has_init: bool }
/// Py_TPFLAGS_BASETYPE (1 << 10); Py_TPFLAGS_DEFAULT is 0.
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;
pub const TRUEUP0D_TYPE: PyTypeDescriptor = PyTypeDescriptor { name: "TrueUP0D", base: "UnaryPredicate0D", flags: PY_TPFLAGS_BASETYPE, has_init: true };

/// Wrapper struct mirroring the original single-member layout.
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_TrueUP0D { pub py_up0d: BPy_UnaryPredicate0D }
impl Default for BPy_TrueUP0D { fn default() -> Self { Self { py_up0d: BPy_UnaryPredicate0D::new() } } }
impl BPy_TrueUP0D {
    pub fn new() -> Self { Self::default() }
    pub fn type_descriptor() -> PyTypeDescriptor { TRUEUP0D_TYPE }
}
/// Equivalent of the original type-check macro, over descriptor names.
pub fn is_trueup0d(type_name: &str) -> bool { type_name == TRUEUP0D_TYPE.name }
pub fn check_trueup0d(type_name: &str) -> bool { is_trueup0d(type_name) }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor() { assert_eq!(BPy_TrueUP0D::type_descriptor().base, "UnaryPredicate0D"); assert!(is_trueup0d("TrueUP0D")); assert!(!check_trueup0d("Other")); }
}
