//! Conversion of upstream Blender file `source/blender/python/intern/bpy_operator.hh` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_operator.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting) (declaration only, as in the header)";

//! Declaration mirroring the header: creation of the `_bpy.ops` module.
pub trait OperatorModuleApi {
    /// Returns the module descriptor, or None when type init fails.
    fn bpy_operator_module(&self) -> Option<&'static str>;
}
pub const MODULE_NAME: &str = "_bpy.ops";
#[cfg(test)]
mod tests { #[test] fn name() { assert_eq!(super::MODULE_NAME, "_bpy.ops"); } }
