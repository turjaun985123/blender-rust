//! Python wrapper declaration for TimeStampF1D: descriptor + wrapper layout stand-in.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryFunction1D/UnaryFunction1D_void/BPy_TimeStampF1D.h";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";

/// Upstream includes of the declaration.
pub const INCLUDES: &[&str] = &["../BPy_UnaryFunction1DVoid.h"];
/// Module-init prototype declared here, if any.
pub const MODULE_INIT: Option<&str> = None;
/// Wrapped functor pointer type declared here, if any.
pub const FUNCTOR_TYPE: Option<&str> = None;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BPy_UnaryFunction1DVoid { pub type_name: &'static str }
impl BPy_UnaryFunction1DVoid { pub fn new() -> Self { Self { type_name: "UnaryFunction1DVoid" } } }
impl Default for BPy_UnaryFunction1DVoid { fn default() -> Self { Self::new() } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base_wrapper: &'static str, pub flags: u32, pub has_module_init: bool }
/// Py_TPFLAGS_BASETYPE (1 << 10); Py_TPFLAGS_DEFAULT is 0.
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;
pub const TIME_STAMP_F1_D_TYPE: PyTypeDescriptor = PyTypeDescriptor {
    name: "TimeStampF1D", base_wrapper: "BPy_UnaryFunction1DVoid", flags: PY_TPFLAGS_BASETYPE,
    has_module_init: false };

/// Wrapper struct mirroring the original member layout; the functor pointer
/// becomes an owned optional stand-in value (no CPython object layout).
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_TimeStampF1D {
    pub py_uf1D_void: BPy_UnaryFunction1DVoid,
}
impl Default for BPy_TimeStampF1D {
    fn default() -> Self { Self { py_uf1D_void: BPy_UnaryFunction1DVoid::new() } }
}
impl BPy_TimeStampF1D {
    pub fn new() -> Self { Self::default() }
    pub fn type_descriptor() -> PyTypeDescriptor { TIME_STAMP_F1_D_TYPE }
}
/// Exact type-name check.
pub fn is_time_stamp_f1_d(type_name: &str) -> bool { type_name == "TimeStampF1D" }
/// Equivalent of the original Check macro (instance check: subclasses pass,
/// modelled by the candidate type's MRO names).
pub fn check_time_stamp_f1_d(mro: &[&str]) -> bool { mro.iter().any(|t| is_time_stamp_f1_d(t)) }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor_and_check() {
        assert_eq!(BPy_TimeStampF1D::type_descriptor().name, "TimeStampF1D");
        assert_eq!(BPy_TimeStampF1D::type_descriptor().flags, 1 << 10);
        assert!(is_time_stamp_f1_d("TimeStampF1D"));
        assert!(check_time_stamp_f1_d(&["Sub", "TimeStampF1D"]));
        assert!(!check_time_stamp_f1_d(&["Other"]));
        assert_eq!(MODULE_INIT.is_some(), false);
    }
}
