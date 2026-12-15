//! Python wrapper declaration for FalseUP0D: descriptor + wrapper layout stand-in.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryPredicate0D/BPy_FalseUP0D.h";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written";

/// Upstream includes of the declaration.
pub const INCLUDES: &[&str] = &["../BPy_UnaryPredicate0D.h"];
/// Module-init prototype declared here, if any.
pub const MODULE_INIT: Option<&str> = None;
/// Wrapped functor pointer type declared here, if any.
pub const FUNCTOR_TYPE: Option<&str> = None;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BPy_UnaryPredicate0D { pub type_name: &'static str }
impl BPy_UnaryPredicate0D { pub fn new() -> Self { Self { type_name: "UnaryPredicate0D" } } }
impl Default for BPy_UnaryPredicate0D { fn default() -> Self { Self::new() } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base_wrapper: &'static str, pub flags: u32, pub has_module_init: bool }
/// Py_TPFLAGS_BASETYPE (1 << 10); Py_TPFLAGS_DEFAULT is 0.
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;
pub const FALSE_U_P0_D_TYPE: PyTypeDescriptor = PyTypeDescriptor {
    name: "FalseUP0D", base_wrapper: "BPy_UnaryPredicate0D", flags: PY_TPFLAGS_BASETYPE,
    has_module_init: false };

/// Wrapper struct mirroring the original member layout; the functor pointer
/// becomes an owned optional stand-in value (no CPython object layout).
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_FalseUP0D {
    pub py_up0D: BPy_UnaryPredicate0D,
}
impl Default for BPy_FalseUP0D {
    fn default() -> Self { Self { py_up0D: BPy_UnaryPredicate0D::new() } }
}
impl BPy_FalseUP0D {
    pub fn new() -> Self { Self::default() }
    pub fn type_descriptor() -> PyTypeDescriptor { FALSE_U_P0_D_TYPE }
}
/// Exact type-name check.
pub fn is_false_u_p0_d(type_name: &str) -> bool { type_name == "FalseUP0D" }
/// Equivalent of the original Check macro (instance check: subclasses pass,
/// modelled by the candidate type's MRO names).
pub fn check_false_u_p0_d(mro: &[&str]) -> bool { mro.iter().any(|t| is_false_u_p0_d(t)) }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor_and_check() {
        assert_eq!(BPy_FalseUP0D::type_descriptor().name, "FalseUP0D");
        assert_eq!(BPy_FalseUP0D::type_descriptor().flags, 1 << 10);
        assert!(is_false_u_p0_d("FalseUP0D"));
        assert!(check_false_u_p0_d(&["Sub", "FalseUP0D"]));
        assert!(!check_false_u_p0_d(&["Other"]));
        assert_eq!(MODULE_INIT.is_some(), false);
    }
}
