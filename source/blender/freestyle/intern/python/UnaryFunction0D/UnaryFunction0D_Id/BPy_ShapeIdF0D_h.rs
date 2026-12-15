//! Python wrapper declaration for ShapeIdF0D: descriptor + wrapper layout stand-in.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryFunction0D/UnaryFunction0D_Id/BPy_ShapeIdF0D.h";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written";

/// Upstream includes of the declaration.
pub const INCLUDES: &[&str] = &["../BPy_UnaryFunction0DId.h"];
/// Module-init prototype declared here, if any.
pub const MODULE_INIT: Option<&str> = None;
/// Wrapped functor pointer type declared here, if any.
pub const FUNCTOR_TYPE: Option<&str> = None;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BPy_UnaryFunction0DId { pub type_name: &'static str }
impl BPy_UnaryFunction0DId { pub fn new() -> Self { Self { type_name: "UnaryFunction0DId" } } }
impl Default for BPy_UnaryFunction0DId { fn default() -> Self { Self::new() } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base_wrapper: &'static str, pub flags: u32, pub has_module_init: bool }
/// Py_TPFLAGS_BASETYPE (1 << 10); Py_TPFLAGS_DEFAULT is 0.
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;
pub const SHAPE_ID_F0_D_TYPE: PyTypeDescriptor = PyTypeDescriptor {
    name: "ShapeIdF0D", base_wrapper: "BPy_UnaryFunction0DId", flags: PY_TPFLAGS_BASETYPE,
    has_module_init: false };

/// Wrapper struct mirroring the original member layout; the functor pointer
/// becomes an owned optional stand-in value (no CPython object layout).
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_ShapeIdF0D {
    pub py_uf0D_id: BPy_UnaryFunction0DId,
}
impl Default for BPy_ShapeIdF0D {
    fn default() -> Self { Self { py_uf0D_id: BPy_UnaryFunction0DId::new() } }
}
impl BPy_ShapeIdF0D {
    pub fn new() -> Self { Self::default() }
    pub fn type_descriptor() -> PyTypeDescriptor { SHAPE_ID_F0_D_TYPE }
}
/// Exact type-name check.
pub fn is_shape_id_f0_d(type_name: &str) -> bool { type_name == "ShapeIdF0D" }
/// Equivalent of the original Check macro (instance check: subclasses pass,
/// modelled by the candidate type's MRO names).
pub fn check_shape_id_f0_d(mro: &[&str]) -> bool { mro.iter().any(|t| is_shape_id_f0_d(t)) }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor_and_check() {
        assert_eq!(BPy_ShapeIdF0D::type_descriptor().name, "ShapeIdF0D");
        assert_eq!(BPy_ShapeIdF0D::type_descriptor().flags, 1 << 10);
        assert!(is_shape_id_f0_d("ShapeIdF0D"));
        assert!(check_shape_id_f0_d(&["Sub", "ShapeIdF0D"]));
        assert!(!check_shape_id_f0_d(&["Other"]));
        assert_eq!(MODULE_INIT.is_some(), false);
    }
}
