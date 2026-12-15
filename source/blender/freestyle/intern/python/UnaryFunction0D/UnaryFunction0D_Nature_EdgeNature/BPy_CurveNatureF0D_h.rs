//! Python wrapper declaration for CurveNatureF0D: descriptor + wrapper layout stand-in.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryFunction0D/UnaryFunction0D_Nature_EdgeNature/BPy_CurveNatureF0D.h";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";

/// Upstream includes of the declaration.
pub const INCLUDES: &[&str] = &["../BPy_UnaryFunction0DEdgeNature.h"];
/// Module-init prototype declared here, if any.
pub const MODULE_INIT: Option<&str> = None;
/// Wrapped functor pointer type declared here, if any.
pub const FUNCTOR_TYPE: Option<&str> = None;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BPy_UnaryFunction0DEdgeNature { pub type_name: &'static str }
impl BPy_UnaryFunction0DEdgeNature { pub fn new() -> Self { Self { type_name: "UnaryFunction0DEdgeNature" } } }
impl Default for BPy_UnaryFunction0DEdgeNature { fn default() -> Self { Self::new() } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base_wrapper: &'static str, pub flags: u32, pub has_module_init: bool }
/// Py_TPFLAGS_BASETYPE (1 << 10); Py_TPFLAGS_DEFAULT is 0.
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;
pub const CURVE_NATURE_F0_D_TYPE: PyTypeDescriptor = PyTypeDescriptor {
    name: "CurveNatureF0D", base_wrapper: "BPy_UnaryFunction0DEdgeNature", flags: PY_TPFLAGS_BASETYPE,
    has_module_init: false };

/// Wrapper struct mirroring the original member layout; the functor pointer
/// becomes an owned optional stand-in value (no CPython object layout).
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_CurveNatureF0D {
    pub py_uf0D_edgenature: BPy_UnaryFunction0DEdgeNature,
}
impl Default for BPy_CurveNatureF0D {
    fn default() -> Self { Self { py_uf0D_edgenature: BPy_UnaryFunction0DEdgeNature::new() } }
}
impl BPy_CurveNatureF0D {
    pub fn new() -> Self { Self::default() }
    pub fn type_descriptor() -> PyTypeDescriptor { CURVE_NATURE_F0_D_TYPE }
}
/// Exact type-name check.
pub fn is_curve_nature_f0_d(type_name: &str) -> bool { type_name == "CurveNatureF0D" }
/// Equivalent of the original Check macro (instance check: subclasses pass,
/// modelled by the candidate type's MRO names).
pub fn check_curve_nature_f0_d(mro: &[&str]) -> bool { mro.iter().any(|t| is_curve_nature_f0_d(t)) }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor_and_check() {
        assert_eq!(BPy_CurveNatureF0D::type_descriptor().name, "CurveNatureF0D");
        assert_eq!(BPy_CurveNatureF0D::type_descriptor().flags, 1 << 10);
        assert!(is_curve_nature_f0_d("CurveNatureF0D"));
        assert!(check_curve_nature_f0_d(&["Sub", "CurveNatureF0D"]));
        assert!(!check_curve_nature_f0_d(&["Other"]));
        assert_eq!(MODULE_INIT.is_some(), false);
    }
}
