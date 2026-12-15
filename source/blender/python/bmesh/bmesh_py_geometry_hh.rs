//! Conversion of upstream Blender file `source/blender/python/bmesh/bmesh_py_geometry.hh` (commit 7d892b4e).
//! Python bridge logic over stand-ins; the CPython C-API runtime itself
//! is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_geometry.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str =
    "written-partial: CPython C-API runtime (PyModule_Create for BPyInit_bmesh_geometry)";

/// Module identity returned by `BPyInit_bmesh_geometry` upstream.
pub const MODULE_NAME: &str = "bmesh.geometry";
pub const MODULE_DOC: &str =
    "This module provides access to bmesh geometry evaluation functions.\n";

/// Methods exposed by the module.
pub const METHODS: &[&str] = &["intersect_face_point"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_identity() {
        assert_eq!(MODULE_NAME, "bmesh.geometry");
        assert_eq!(METHODS, &["intersect_face_point"]);
    }
}
