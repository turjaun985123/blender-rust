//! Python wrapper declaration for UnaryFunction1DVectorViewShape: descriptor + wrapper layout stand-in.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryFunction1D/BPy_UnaryFunction1DVectorViewShape.h";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";

/// Upstream includes of the declaration.
pub const INCLUDES: &[&str] = &["../BPy_UnaryFunction1D.h", "../../view_map/ViewMap.h"];
/// Module-init prototype declared here, if any.
pub const MODULE_INIT: Option<&str> = Some("UnaryFunction1DVectorViewShape_Init");
/// Wrapped functor pointer type declared here, if any.
pub const FUNCTOR_TYPE: Option<&str> = Some("Freestyle::UnaryFunction1D<std::vector<Freestyle::ViewShape *>> *");

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BPy_UnaryFunction1D { pub type_name: &'static str }
impl BPy_UnaryFunction1D { pub fn new() -> Self { Self { type_name: "UnaryFunction1D" } } }
impl Default for BPy_UnaryFunction1D { fn default() -> Self { Self::new() } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base_wrapper: &'static str, pub flags: u32, pub has_module_init: bool }
/// Py_TPFLAGS_BASETYPE (1 << 10); Py_TPFLAGS_DEFAULT is 0.
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;
pub const UNARY_FUNCTION1_D_VECTOR_VIEW_SHAPE_TYPE: PyTypeDescriptor = PyTypeDescriptor {
    name: "UnaryFunction1DVectorViewShape", base_wrapper: "BPy_UnaryFunction1D", flags: PY_TPFLAGS_BASETYPE,
    has_module_init: true };

/// Wrapper struct mirroring the original member layout; the functor pointer
/// becomes an owned optional stand-in value (no CPython object layout).
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_UnaryFunction1DVectorViewShape {
    pub py_uf1D: BPy_UnaryFunction1D,
    pub uf1D_vectorviewshape: Option<String>,}
impl Default for BPy_UnaryFunction1DVectorViewShape {
    fn default() -> Self { Self { py_uf1D: BPy_UnaryFunction1D::new(), uf1D_vectorviewshape: None } }
}
impl BPy_UnaryFunction1DVectorViewShape {
    pub fn new() -> Self { Self::default() }
    pub fn type_descriptor() -> PyTypeDescriptor { UNARY_FUNCTION1_D_VECTOR_VIEW_SHAPE_TYPE }
}
/// Exact type-name check.
pub fn is_unary_function1_d_vector_view_shape(type_name: &str) -> bool { type_name == "UnaryFunction1DVectorViewShape" }
/// Equivalent of the original Check macro (instance check: subclasses pass,
/// modelled by the candidate type's MRO names).
pub fn check_unary_function1_d_vector_view_shape(mro: &[&str]) -> bool { mro.iter().any(|t| is_unary_function1_d_vector_view_shape(t)) }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor_and_check() {
        assert_eq!(BPy_UnaryFunction1DVectorViewShape::type_descriptor().name, "UnaryFunction1DVectorViewShape");
        assert_eq!(BPy_UnaryFunction1DVectorViewShape::type_descriptor().flags, 1 << 10);
        assert!(is_unary_function1_d_vector_view_shape("UnaryFunction1DVectorViewShape"));
        assert!(check_unary_function1_d_vector_view_shape(&["Sub", "UnaryFunction1DVectorViewShape"]));
        assert!(!check_unary_function1_d_vector_view_shape(&["Other"]));
        assert_eq!(MODULE_INIT.is_some(), true);
    }
}
