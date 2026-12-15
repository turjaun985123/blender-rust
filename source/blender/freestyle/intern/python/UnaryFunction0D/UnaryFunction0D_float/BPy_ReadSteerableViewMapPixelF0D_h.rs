//! Python wrapper declaration for ReadSteerableViewMapPixelF0D: descriptor + wrapper layout stand-in.
//! Self-contained Rust port; Python surface as descriptor tables, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/UnaryFunction0D/UnaryFunction0D_float/BPy_ReadSteerableViewMapPixelF0D.h";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";

/// Upstream includes of the declaration.
pub const INCLUDES: &[&str] = &["../BPy_UnaryFunction0DFloat.h"];
/// Module-init prototype declared here, if any.
pub const MODULE_INIT: Option<&str> = None;
/// Wrapped functor pointer type declared here, if any.
pub const FUNCTOR_TYPE: Option<&str> = None;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BPy_UnaryFunction0DFloat { pub type_name: &'static str }
impl BPy_UnaryFunction0DFloat { pub fn new() -> Self { Self { type_name: "UnaryFunction0DFloat" } } }
impl Default for BPy_UnaryFunction0DFloat { fn default() -> Self { Self::new() } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base_wrapper: &'static str, pub flags: u32, pub has_module_init: bool }
/// Py_TPFLAGS_BASETYPE (1 << 10); Py_TPFLAGS_DEFAULT is 0.
pub const PY_TPFLAGS_BASETYPE: u32 = 1 << 10;
pub const READ_STEERABLE_VIEW_MAP_PIXEL_F0_D_TYPE: PyTypeDescriptor = PyTypeDescriptor {
    name: "ReadSteerableViewMapPixelF0D", base_wrapper: "BPy_UnaryFunction0DFloat", flags: PY_TPFLAGS_BASETYPE,
    has_module_init: false };

/// Wrapper struct mirroring the original member layout; the functor pointer
/// becomes an owned optional stand-in value (no CPython object layout).
#[derive(Clone, Debug, PartialEq)]
pub struct BPy_ReadSteerableViewMapPixelF0D {
    pub py_uf0D_float: BPy_UnaryFunction0DFloat,
}
impl Default for BPy_ReadSteerableViewMapPixelF0D {
    fn default() -> Self { Self { py_uf0D_float: BPy_UnaryFunction0DFloat::new() } }
}
impl BPy_ReadSteerableViewMapPixelF0D {
    pub fn new() -> Self { Self::default() }
    pub fn type_descriptor() -> PyTypeDescriptor { READ_STEERABLE_VIEW_MAP_PIXEL_F0_D_TYPE }
}
/// Exact type-name check.
pub fn is_read_steerable_view_map_pixel_f0_d(type_name: &str) -> bool { type_name == "ReadSteerableViewMapPixelF0D" }
/// Equivalent of the original Check macro (instance check: subclasses pass,
/// modelled by the candidate type's MRO names).
pub fn check_read_steerable_view_map_pixel_f0_d(mro: &[&str]) -> bool { mro.iter().any(|t| is_read_steerable_view_map_pixel_f0_d(t)) }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn descriptor_and_check() {
        assert_eq!(BPy_ReadSteerableViewMapPixelF0D::type_descriptor().name, "ReadSteerableViewMapPixelF0D");
        assert_eq!(BPy_ReadSteerableViewMapPixelF0D::type_descriptor().flags, 1 << 10);
        assert!(is_read_steerable_view_map_pixel_f0_d("ReadSteerableViewMapPixelF0D"));
        assert!(check_read_steerable_view_map_pixel_f0_d(&["Sub", "ReadSteerableViewMapPixelF0D"]));
        assert!(!check_read_steerable_view_map_pixel_f0_d(&["Other"]));
        assert_eq!(MODULE_INIT.is_some(), false);
    }
}
