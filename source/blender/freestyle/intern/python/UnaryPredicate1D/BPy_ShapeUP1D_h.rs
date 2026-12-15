//! Python wrapper declaration for ShapeUP1D: shape Id equality (second=0 default).
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryPredicate1D/BPy_ShapeUP1D.h";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written";


/// Stand-in for the wrapped base predicate object (no CPython object layout).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BPy_UnaryPredicate1D { pub type_name: &'static str }
impl BPy_UnaryPredicate1D { pub fn new() -> Self { Self { type_name: "UnaryPredicate1D" } } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base: &'static str, pub flags: u32, pub has_init: bool }
/// Py_TPFLAGS_BASETYPE (1 << 10); Py_TPFLAGS_DEFAULT is 0.
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;
pub const SHAPEUP1D_TYPE: PyTypeDescriptor = PyTypeDescriptor { name: "ShapeUP1D", base: "UnaryPredicate1D", flags: PY_TPFLAGS_BASETYPE, has_init: true };

/// Wrapper struct mirroring the original single-member layout.
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_ShapeUP1D { pub py_up1d: BPy_UnaryPredicate1D }
impl Default for BPy_ShapeUP1D { fn default() -> Self { Self { py_up1d: BPy_UnaryPredicate1D::new() } } }
impl BPy_ShapeUP1D {
    pub fn new() -> Self { Self::default() }
    pub fn type_descriptor() -> PyTypeDescriptor { SHAPEUP1D_TYPE }
}
/// Equivalent of the original type-check macro, over descriptor names.
pub fn is_shapeup1d(type_name: &str) -> bool { type_name == SHAPEUP1D_TYPE.name }
pub fn check_shapeup1d(type_name: &str) -> bool { is_shapeup1d(type_name) }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor() { assert_eq!(BPy_ShapeUP1D::type_descriptor().base, "UnaryPredicate1D"); assert!(is_shapeup1d("ShapeUP1D")); assert!(!check_shapeup1d("Other")); }
}
