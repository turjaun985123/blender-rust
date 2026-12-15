//! Header declarations for StrokeShader: type/wrapper descriptors over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_StrokeShader.h";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written";

/// Extern type object name declared here.
pub const TYPE_NAME: &str = "StrokeShader_Type";
/// Wrapped struct declared here and its non-header fields, verbatim as descriptors.
pub const STRUCT_NAME: &str = "BPy_StrokeShader";
pub const STRUCT_FIELDS: &[&str] = &["Freestyle::StrokeShader *ss;"];
pub const DECLARATIONS: &[&str] = &["StrokeShader_Type", "StrokeShader_Init"];
/// Stand-in wrapper holding an optional wrapped-object id (borrowed or owned upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BPy_StrokeShader { pub inner: Option<u64>, pub borrowed: bool }
impl BPy_StrokeShader {
    pub fn new(inner: u64) -> Self { Self { inner: Some(inner), borrowed: false } }
    pub fn borrowed(inner: u64) -> Self { Self { inner: Some(inner), borrowed: true } }
    pub fn is_initialized(&self) -> bool { self.inner.is_some() }
}
/// Mirrors the `BPy_StrokeShader_Check` isinstance macro by type name.
pub fn check_type(type_name: &str) -> bool { type_name == "StrokeShader" }

/// `StrokeShader_Init(module)`: fails on a null module upstream.
pub fn module_init(module_present: bool) -> Result<&'static str, String> {
    if module_present { Ok("StrokeShader") } else { Err("module is null".to_string()) } }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn header_logic() {
        assert_eq!(TYPE_NAME, "StrokeShader_Type");
        assert!(check_type("StrokeShader")); assert!(!check_type("Other"));
        assert!(BPy_StrokeShader::new(1).is_initialized());
        assert!(!BPy_StrokeShader::default().is_initialized());
    }
}
