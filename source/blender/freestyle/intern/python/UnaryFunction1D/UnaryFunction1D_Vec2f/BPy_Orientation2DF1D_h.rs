//! Python wrapper declaration for Orientation2DF1D: descriptor + wrapper layout stand-in.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryFunction1D/UnaryFunction1D_Vec2f/BPy_Orientation2DF1D.h";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";

/// Upstream includes of the declaration.
pub const INCLUDES: &[&str] = &["../BPy_UnaryFunction1DVec2f.h"];
/// Module-init prototype declared here, if any.
pub const MODULE_INIT: Option<&str> = None;
/// Wrapped functor pointer type declared here, if any.
pub const FUNCTOR_TYPE: Option<&str> = None;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BPy_UnaryFunction1DVec2f { pub type_name: &'static str }
impl BPy_UnaryFunction1DVec2f { pub fn new() -> Self { Self { type_name: "UnaryFunction1DVec2f" } } }
impl Default for BPy_UnaryFunction1DVec2f { fn default() -> Self { Self::new() } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base_wrapper: &'static str, pub flags: u32, pub has_module_init: bool }
/// Py_TPFLAGS_BASETYPE (1 << 10); Py_TPFLAGS_DEFAULT is 0.
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;
pub const ORIENTATION2_D_F1_D_TYPE: PyTypeDescriptor = PyTypeDescriptor {
    name: "Orientation2DF1D", base_wrapper: "BPy_UnaryFunction1DVec2f", flags: PY_TPFLAGS_BASETYPE,
    has_module_init: false };

/// Wrapper struct mirroring the original member layout; the functor pointer
/// becomes an owned optional stand-in value (no CPython object layout).
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_Orientation2DF1D {
    pub py_uf1D_vec2f: BPy_UnaryFunction1DVec2f,
}
impl Default for BPy_Orientation2DF1D {
    fn default() -> Self { Self { py_uf1D_vec2f: BPy_UnaryFunction1DVec2f::new() } }
}
impl BPy_Orientation2DF1D {
    pub fn new() -> Self { Self::default() }
    pub fn type_descriptor() -> PyTypeDescriptor { ORIENTATION2_D_F1_D_TYPE }
}
/// Exact type-name check.
pub fn is_orientation2_d_f1_d(type_name: &str) -> bool { type_name == "Orientation2DF1D" }
/// Equivalent of the original Check macro (instance check: subclasses pass,
/// modelled by the candidate type's MRO names).
pub fn check_orientation2_d_f1_d(mro: &[&str]) -> bool { mro.iter().any(|t| is_orientation2_d_f1_d(t)) }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor_and_check() {
        assert_eq!(BPy_Orientation2DF1D::type_descriptor().name, "Orientation2DF1D");
        assert_eq!(BPy_Orientation2DF1D::type_descriptor().flags, 1 << 10);
        assert!(is_orientation2_d_f1_d("Orientation2DF1D"));
        assert!(check_orientation2_d_f1_d(&["Sub", "Orientation2DF1D"]));
        assert!(!check_orientation2_d_f1_d(&["Other"]));
        assert_eq!(MODULE_INIT.is_some(), false);
    }
}
