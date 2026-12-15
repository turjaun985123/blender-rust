//! Python wrapper declaration for DensityLowerThanUP1D: density below threshold (sigma=2.0 default).
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryPredicate1D/BPy_DensityLowerThanUP1D.h";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";


/// Stand-in for the wrapped base predicate object (no CPython object layout).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BPy_UnaryPredicate1D { pub type_name: &'static str }
impl BPy_UnaryPredicate1D { pub fn new() -> Self { Self { type_name: "UnaryPredicate1D" } } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base: &'static str, pub flags: u32, pub has_init: bool }
/// Py_TPFLAGS_BASETYPE (1 << 10); Py_TPFLAGS_DEFAULT is 0.
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;
pub const DENSITYLOWERTHANUP1D_TYPE: PyTypeDescriptor = PyTypeDescriptor { name: "DensityLowerThanUP1D", base: "UnaryPredicate1D", flags: PY_TPFLAGS_BASETYPE, has_init: true };

/// Wrapper struct mirroring the original single-member layout.
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_DensityLowerThanUP1D { pub py_up1d: BPy_UnaryPredicate1D }
impl Default for BPy_DensityLowerThanUP1D { fn default() -> Self { Self { py_up1d: BPy_UnaryPredicate1D::new() } } }
impl BPy_DensityLowerThanUP1D {
    pub fn new() -> Self { Self::default() }
    pub fn type_descriptor() -> PyTypeDescriptor { DENSITYLOWERTHANUP1D_TYPE }
}
/// Equivalent of the original type-check macro, over descriptor names.
pub fn is_densitylowerthanup1d(type_name: &str) -> bool { type_name == DENSITYLOWERTHANUP1D_TYPE.name }
pub fn check_densitylowerthanup1d(type_name: &str) -> bool { is_densitylowerthanup1d(type_name) }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor() { assert_eq!(BPy_DensityLowerThanUP1D::type_descriptor().base, "UnaryPredicate1D"); assert!(is_densitylowerthanup1d("DensityLowerThanUP1D")); assert!(!check_densitylowerthanup1d("Other")); }
}
