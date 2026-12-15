//! Conversion of upstream Blender file `source/blender/python/intern/bpy_driver_bytecode.hh` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_driver_bytecode.hh";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting) (declaration only, as in the header)";

/// `USE_BYTECODE_SECURE` is defined unconditionally; without it all driver
/// expressions would be disabled unless script execution is enabled.
pub const USE_BYTECODE_SECURE: bool = true;
pub const DECLARATION: &str =
    "BPY_driver_secure_bytecode_test_ex(expr_code, py_namespace_array, verbose, error_prefix)";
#[cfg(test)]
mod tests { #[test] fn secure() { assert!(super::USE_BYTECODE_SECURE); } }
