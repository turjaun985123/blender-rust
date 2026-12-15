//! Header declarations for UnaryPredicate0D: type/wrapper descriptors over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_UnaryPredicate0D.h";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";

/// Extern type object name declared here.
pub const TYPE_NAME: &str = "UnaryPredicate0D_Type";
/// Wrapped struct declared here and its non-header fields, verbatim as descriptors.
pub const STRUCT_NAME: &str = "BPy_UnaryPredicate0D";
pub const STRUCT_FIELDS: &[&str] = &["Freestyle::UnaryPredicate0D *up0D;"];
pub const DECLARATIONS: &[&str] = &["UnaryPredicate0D_Type", "UnaryPredicate0D_Init"];
/// Stand-in wrapper holding an optional wrapped-object id (borrowed or owned upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BPy_UnaryPredicate0D { pub inner: Option<u64>, pub borrowed: bool }
impl BPy_UnaryPredicate0D {
    pub fn new(inner: u64) -> Self { Self { inner: Some(inner), borrowed: false } }
    pub fn borrowed(inner: u64) -> Self { Self { inner: Some(inner), borrowed: true } }
    pub fn is_initialized(&self) -> bool { self.inner.is_some() }
}
/// Mirrors the `BPy_UnaryPredicate0D_Check` isinstance macro by type name.
pub fn check_type(type_name: &str) -> bool { type_name == "UnaryPredicate0D" }

/// `UnaryPredicate0D_Init(module)`: fails on a null module upstream.
pub fn module_init(module_present: bool) -> Result<&'static str, String> {
    if module_present { Ok("UnaryPredicate0D") } else { Err("module is null".to_string()) } }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn header_logic() {
        assert_eq!(TYPE_NAME, "UnaryPredicate0D_Type");
        assert!(check_type("UnaryPredicate0D")); assert!(!check_type("Other"));
        assert!(BPy_UnaryPredicate0D::new(1).is_initialized());
        assert!(!BPy_UnaryPredicate0D::default().is_initialized());
    }
}
