//! BPy_ContextFunctions.h: init prototype descriptor, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_ContextFunctions.h";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written";
pub const INIT_FN: &str = "ContextFunctions_Init";
pub const MODULE_NAME: &str = "Freestyle.ContextFunctions";
pub fn context_functions_init(module_present: bool) -> i32 {
    if module_present { 0 } else { -1 } }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { assert_eq!(context_functions_init(true), 0);
        assert_eq!(context_functions_init(false), -1); } }
