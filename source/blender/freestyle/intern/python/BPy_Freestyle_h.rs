//! Header declarations for BPy_Freestyle.h as descriptor tables over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_Freestyle.h";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written";

/// The `_freestyle` module created by `Freestyle_Init`.
pub const MODULE_NAME: &str = "_freestyle";
pub const DECLARATIONS: &[&str] = &["Freestyle_Init"];
/// Module creation stand-in: fails only when creation itself fails upstream.
pub fn freestyle_init(module_created: bool) -> Result<&'static str, String> {
    if module_created { Ok(MODULE_NAME) } else { Err("module creation failed".to_string()) } }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn freestyle_header_logic() {
        assert_eq!(freestyle_init(true).unwrap(), "_freestyle");
        assert!(freestyle_init(false).is_err());
    }
}
