//! Conversion of upstream Blender file `source/blender/python/bmesh/bmesh_py_ops.hh` (commit 7d892b4e).
//! Python bridge logic over stand-ins; the CPython C-API runtime itself
//! is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_ops.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str =
    "written-partial: CPython C-API runtime (PyModule_Create/PyType_Ready for BPyInit_bmesh_ops)";

/// Module identity returned by `BPyInit_bmesh_ops` upstream. Not a real
/// module: it exposes module-like attribute access to operators.
pub const MODULE_NAME: &str = "bmesh.ops";
pub const MODULE_DOC: &str = "Access to BMesh operators.";

/// Dunder methods implementing the lazy operator lookup.
pub const METHODS: &[&str] = &["__getattr__", "__dir__"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_identity() {
        assert_eq!(MODULE_NAME, "bmesh.ops");
        assert!(METHODS.contains(&"__getattr__"));
    }
}
