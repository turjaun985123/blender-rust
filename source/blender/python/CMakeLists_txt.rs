//! Conversion of upstream Blender file `source/blender/python/CMakeLists.txt` (commit 7d892b4e).
//! Build-description data only; no CPython C-API surface.

pub const ORIGINAL_PATH: &str = "source/blender/python/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written";

/// Subdirectories added unconditionally, in upstream order.
pub const SUBDIRECTORIES: &[&str] = &["intern", "generic", "gpu", "mathutils", "bmesh"];

/// Compile definitions from this file: `Py_ENABLE_SHARED` only when
/// building Blender as a Python module.
pub fn compile_definitions(with_python_module: bool) -> Vec<&'static str> {
    if with_python_module {
        vec!["Py_ENABLE_SHARED"]
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subdirs_and_definitions() {
        assert_eq!(SUBDIRECTORIES.len(), 5);
        assert_eq!(SUBDIRECTORIES[0], "intern");
        assert_eq!(compile_definitions(true), vec!["Py_ENABLE_SHARED"]);
        assert!(compile_definitions(false).is_empty());
    }
}
