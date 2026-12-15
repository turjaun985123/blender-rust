//! Conversion of upstream Blender file `source/blender/python/bmesh/bmesh_py_api.hh` (commit 7d892b4e).
//! Python bridge logic over stand-ins; the CPython C-API runtime itself
//! is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_api.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str =
    "written-partial: CPython C-API runtime (PyModule_Create for BPyInit_bmesh)";

/// Module identity returned by `BPyInit_bmesh` upstream.
pub const MODULE_NAME: &str = "bmesh";

/// Submodules registered on the `bmesh` module, in upstream order.
pub const SUBMODULES: &[&str] = &["types", "ops", "utils", "geometry"];

/// Fully-qualified submodule names as added to `sys.modules`.
pub fn qualified_submodules() -> Vec<String> {
    SUBMODULES.iter().map(|name| format!("{MODULE_NAME}.{name}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn submodule_names() {
        assert_eq!(
            qualified_submodules(),
            vec!["bmesh.types", "bmesh.ops", "bmesh.utils", "bmesh.geometry"]
        );
    }
}
