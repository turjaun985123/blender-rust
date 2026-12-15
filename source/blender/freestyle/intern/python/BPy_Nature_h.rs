//! Header declarations for Nature: type/wrapper descriptors over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_Nature.h";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written";

/// Extern type object name declared here.
pub const TYPE_NAME: &str = "Nature_Type";
/// Wrapped struct declared here and its non-header fields, verbatim as descriptors.
pub const STRUCT_NAME: &str = "BPy_Nature";
pub const STRUCT_FIELDS: &[&str] = &["PyLongObject i;"];
pub const DECLARATIONS: &[&str] = &["Nature_Type", "Nature_Init"];
/// Stand-in wrapper holding an optional wrapped-object id (borrowed or owned upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BPy_Nature { pub inner: Option<u64>, pub borrowed: bool }
impl BPy_Nature {
    pub fn new(inner: u64) -> Self { Self { inner: Some(inner), borrowed: false } }
    pub fn borrowed(inner: u64) -> Self { Self { inner: Some(inner), borrowed: true } }
    pub fn is_initialized(&self) -> bool { self.inner.is_some() }
}
/// Mirrors the `BPy_Nature_Check` isinstance macro by type name.
pub fn check_type(type_name: &str) -> bool { type_name == "Nature" }

/// `Nature_Init(module)`: fails on a null module upstream.
pub fn module_init(module_present: bool) -> Result<&'static str, String> {
    if module_present { Ok("Nature") } else { Err("module is null".to_string()) } }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn header_logic() {
        assert_eq!(TYPE_NAME, "Nature_Type");
        assert!(check_type("Nature")); assert!(!check_type("Other"));
        assert!(BPy_Nature::new(1).is_initialized());
        assert!(!BPy_Nature::default().is_initialized());
    }
}
