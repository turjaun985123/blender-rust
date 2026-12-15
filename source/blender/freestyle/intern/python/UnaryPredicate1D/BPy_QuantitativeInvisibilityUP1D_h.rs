//! Python wrapper declaration for QuantitativeInvisibilityUP1D: quantitative invisibility equality (qi=0 default).
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryPredicate1D/BPy_QuantitativeInvisibilityUP1D.h";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";


/// Stand-in for the wrapped base predicate object (no CPython object layout).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BPy_UnaryPredicate1D { pub type_name: &'static str }
impl BPy_UnaryPredicate1D { pub fn new() -> Self { Self { type_name: "UnaryPredicate1D" } } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base: &'static str, pub flags: u32, pub has_init: bool }
/// Py_TPFLAGS_BASETYPE (1 << 10); Py_TPFLAGS_DEFAULT is 0.
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;
pub const QUANTITATIVEINVISIBILITYUP1D_TYPE: PyTypeDescriptor = PyTypeDescriptor { name: "QuantitativeInvisibilityUP1D", base: "UnaryPredicate1D", flags: PY_TPFLAGS_BASETYPE, has_init: true };

/// Wrapper struct mirroring the original single-member layout.
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_QuantitativeInvisibilityUP1D { pub py_up1d: BPy_UnaryPredicate1D }
impl Default for BPy_QuantitativeInvisibilityUP1D { fn default() -> Self { Self { py_up1d: BPy_UnaryPredicate1D::new() } } }
impl BPy_QuantitativeInvisibilityUP1D {
    pub fn new() -> Self { Self::default() }
    pub fn type_descriptor() -> PyTypeDescriptor { QUANTITATIVEINVISIBILITYUP1D_TYPE }
}
/// Equivalent of the original type-check macro, over descriptor names.
pub fn is_quantitativeinvisibilityup1d(type_name: &str) -> bool { type_name == QUANTITATIVEINVISIBILITYUP1D_TYPE.name }
pub fn check_quantitativeinvisibilityup1d(type_name: &str) -> bool { is_quantitativeinvisibilityup1d(type_name) }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor() { assert_eq!(BPy_QuantitativeInvisibilityUP1D::type_descriptor().base, "UnaryPredicate1D"); assert!(is_quantitativeinvisibilityup1d("QuantitativeInvisibilityUP1D")); assert!(!check_quantitativeinvisibilityup1d("Other")); }
}
