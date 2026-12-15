//! Header declarations for CurvePoint: type/wrapper descriptors over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/Interface0D/BPy_CurvePoint.h";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written";

/// Extern type object name declared here.
pub const TYPE_NAME: &str = "CurvePoint_Type";
/// Wrapped struct declared here and its non-header fields, verbatim as descriptors.
pub const STRUCT_NAME: &str = "BPy_CurvePoint";
pub const STRUCT_FIELDS: &[&str] = &["BPy_Interface0D py_if0D;", "Freestyle::CurvePoint *cp;"];
pub const DECLARATIONS: &[&str] = &["CurvePoint_Type"];
/// Stand-in wrapper holding an optional wrapped-object id (borrowed or owned upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BPy_CurvePoint { pub inner: Option<u64>, pub borrowed: bool }
impl BPy_CurvePoint {
    pub fn new(inner: u64) -> Self { Self { inner: Some(inner), borrowed: false } }
    pub fn borrowed(inner: u64) -> Self { Self { inner: Some(inner), borrowed: true } }
    pub fn is_initialized(&self) -> bool { self.inner.is_some() }
}
/// Mirrors the `BPy_CurvePoint_Check` isinstance macro by type name.
pub fn check_type(type_name: &str) -> bool { type_name == "CurvePoint" }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn header_logic() {
        assert_eq!(TYPE_NAME, "CurvePoint_Type");
        assert!(check_type("CurvePoint")); assert!(!check_type("Other"));
        assert!(BPy_CurvePoint::new(1).is_initialized());
        assert!(!BPy_CurvePoint::default().is_initialized());
    }
}
