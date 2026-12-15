//! Python wrapper declaration for UnaryFunction0DViewShape: descriptor + wrapper layout stand-in.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryFunction0D/BPy_UnaryFunction0DViewShape.h";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written";

/// Upstream includes of the declaration.
pub const INCLUDES: &[&str] = &["../BPy_UnaryFunction0D.h", "../../view_map/ViewMap.h"];
/// Module-init prototype declared here, if any.
pub const MODULE_INIT: Option<&str> = Some("UnaryFunction0DViewShape_Init");
/// Wrapped functor pointer type declared here, if any.
pub const FUNCTOR_TYPE: Option<&str> = Some("Freestyle::UnaryFunction0D<Freestyle::ViewShape *> *");

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BPy_UnaryFunction0D { pub type_name: &'static str }
impl BPy_UnaryFunction0D { pub fn new() -> Self { Self { type_name: "UnaryFunction0D" } } }
impl Default for BPy_UnaryFunction0D { fn default() -> Self { Self::new() } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base_wrapper: &'static str, pub flags: u32, pub has_module_init: bool }
/// Py_TPFLAGS_BASETYPE (1 << 10); Py_TPFLAGS_DEFAULT is 0.
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;
pub const UNARY_FUNCTION0_D_VIEW_SHAPE_TYPE: PyTypeDescriptor = PyTypeDescriptor {
    name: "UnaryFunction0DViewShape", base_wrapper: "BPy_UnaryFunction0D", flags: PY_TPFLAGS_BASETYPE,
    has_module_init: true };

/// Wrapper struct mirroring the original member layout; the functor pointer
/// becomes an owned optional stand-in value (no CPython object layout).
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_UnaryFunction0DViewShape {
    pub py_uf0D: BPy_UnaryFunction0D,
    pub uf0D_viewshape: Option<String>,}
impl Default for BPy_UnaryFunction0DViewShape {
    fn default() -> Self { Self { py_uf0D: BPy_UnaryFunction0D::new(), uf0D_viewshape: None } }
}
impl BPy_UnaryFunction0DViewShape {
    pub fn new() -> Self { Self::default() }
    pub fn type_descriptor() -> PyTypeDescriptor { UNARY_FUNCTION0_D_VIEW_SHAPE_TYPE }
}
/// Exact type-name check.
pub fn is_unary_function0_d_view_shape(type_name: &str) -> bool { type_name == "UnaryFunction0DViewShape" }
/// Equivalent of the original Check macro (instance check: subclasses pass,
/// modelled by the candidate type's MRO names).
pub fn check_unary_function0_d_view_shape(mro: &[&str]) -> bool { mro.iter().any(|t| is_unary_function0_d_view_shape(t)) }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor_and_check() {
        assert_eq!(BPy_UnaryFunction0DViewShape::type_descriptor().name, "UnaryFunction0DViewShape");
        assert_eq!(BPy_UnaryFunction0DViewShape::type_descriptor().flags, 1 << 10);
        assert!(is_unary_function0_d_view_shape("UnaryFunction0DViewShape"));
        assert!(check_unary_function0_d_view_shape(&["Sub", "UnaryFunction0DViewShape"]));
        assert!(!check_unary_function0_d_view_shape(&["Other"]));
        assert_eq!(MODULE_INIT.is_some(), true);
    }
}
