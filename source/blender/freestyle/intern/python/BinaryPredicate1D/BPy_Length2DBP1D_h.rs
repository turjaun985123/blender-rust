//! Header declarations for Length2DBP1D: type/wrapper descriptors over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BinaryPredicate1D/BPy_Length2DBP1D.h";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";

/// Extern type object name declared here.
pub const TYPE_NAME: &str = "Length2DBP1D_Type";
/// Wrapped struct declared here and its non-header fields, verbatim as descriptors.
pub const STRUCT_NAME: &str = "BPy_Length2DBP1D";
pub const STRUCT_FIELDS: &[&str] = &["BPy_BinaryPredicate1D py_bp1D;"];
pub const DECLARATIONS: &[&str] = &["Length2DBP1D_Type"];
/// Stand-in wrapper holding an optional wrapped-object id (borrowed or owned upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BPy_Length2DBP1D { pub inner: Option<u64>, pub borrowed: bool }
impl BPy_Length2DBP1D {
    pub fn new(inner: u64) -> Self { Self { inner: Some(inner), borrowed: false } }
    pub fn borrowed(inner: u64) -> Self { Self { inner: Some(inner), borrowed: true } }
    pub fn is_initialized(&self) -> bool { self.inner.is_some() }
}
/// Mirrors the `BPy_Length2DBP1D_Check` isinstance macro by type name.
pub fn check_type(type_name: &str) -> bool { type_name == "Length2DBP1D" }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn header_logic() {
        assert_eq!(TYPE_NAME, "Length2DBP1D_Type");
        assert!(check_type("Length2DBP1D")); assert!(!check_type("Other"));
        assert!(BPy_Length2DBP1D::new(1).is_initialized());
        assert!(!BPy_Length2DBP1D::default().is_initialized());
    }
}
