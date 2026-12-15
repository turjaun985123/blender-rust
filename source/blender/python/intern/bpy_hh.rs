//! Conversion of upstream Blender file `source/blender/python/intern/bpy.hh` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy.hh";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting) (declarations only, as in the header)";

pub const DECLARATIONS: &[&str] = &[
    "BPy_init_modules", "BPY_atexit_register", "BPY_atexit_unregister" ];
/// Global package object name and log references declared extern.
pub const PACKAGE_NAME: &str = "bpy_package_py";
pub const LOG_REFS: &[&str] = &["BPY_LOG_RNA", "BPY_LOG_INTERFACE"];
pub trait BpyApi {
    /// Creates the `bpy` module and adds it to `sys.modules`.
    fn init_modules(&mut self, has_context: bool);
    fn atexit_register(&mut self);
    fn atexit_unregister(&mut self);
}
#[cfg(test)]
mod tests { #[test] fn names() { assert_eq!(super::LOG_REFS.len(), 2); } }
