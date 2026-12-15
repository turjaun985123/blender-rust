//! Header declarations for FalseBP1D: type/wrapper descriptors over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BinaryPredicate1D/BPy_FalseBP1D.h";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written";

/// Extern type object name declared here.
pub const TYPE_NAME: &str = "FalseBP1D_Type";
/// Wrapped struct declared here and its non-header fields, verbatim as descriptors.
pub const STRUCT_NAME: &str = "BPy_FalseBP1D";
pub const STRUCT_FIELDS: &[&str] = &["BPy_BinaryPredicate1D py_bp1D;"];
pub const DECLARATIONS: &[&str] = &["FalseBP1D_Type"];
/// Stand-in wrapper holding an optional wrapped-object id (borrowed or owned upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BPy_FalseBP1D { pub inner: Option<u64>, pub borrowed: bool }
impl BPy_FalseBP1D {
    pub fn new(inner: u64) -> Self { Self { inner: Some(inner), borrowed: false } }
    pub fn borrowed(inner: u64) -> Self { Self { inner: Some(inner), borrowed: true } }
    pub fn is_initialized(&self) -> bool { self.inner.is_some() }
}
/// Mirrors the `BPy_FalseBP1D_Check` isinstance macro by type name.
pub fn check_type(type_name: &str) -> bool { type_name == "FalseBP1D" }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn header_logic() {
        assert_eq!(TYPE_NAME, "FalseBP1D_Type");
        assert!(check_type("FalseBP1D")); assert!(!check_type("Other"));
        assert!(BPy_FalseBP1D::new(1).is_initialized());
        assert!(!BPy_FalseBP1D::default().is_initialized());
    }
}
