//! Header declarations for SShape: type/wrapper descriptors over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_SShape.h";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";

/// Extern type object name declared here.
pub const TYPE_NAME: &str = "SShape_Type";
/// Wrapped struct declared here and its non-header fields, verbatim as descriptors.
pub const STRUCT_NAME: &str = "BPy_SShape";
pub const STRUCT_FIELDS: &[&str] = &["Freestyle::SShape *ss;", "bool borrowed;"];
pub const DECLARATIONS: &[&str] = &["SShape_Type", "SShape_Init"];
/// Stand-in wrapper holding an optional wrapped-object id (borrowed or owned upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BPy_SShape { pub inner: Option<u64>, pub borrowed: bool }
impl BPy_SShape {
    pub fn new(inner: u64) -> Self { Self { inner: Some(inner), borrowed: false } }
    pub fn borrowed(inner: u64) -> Self { Self { inner: Some(inner), borrowed: true } }
    pub fn is_initialized(&self) -> bool { self.inner.is_some() }
}
/// Mirrors the `BPy_SShape_Check` isinstance macro by type name.
pub fn check_type(type_name: &str) -> bool { type_name == "SShape" }

/// `SShape_Init(module)`: fails on a null module upstream.
pub fn module_init(module_present: bool) -> Result<&'static str, String> {
    if module_present { Ok("SShape") } else { Err("module is null".to_string()) } }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn header_logic() {
        assert_eq!(TYPE_NAME, "SShape_Type");
        assert!(check_type("SShape")); assert!(!check_type("Other"));
        assert!(BPy_SShape::new(1).is_initialized());
        assert!(!BPy_SShape::default().is_initialized());
    }
}
