//! Conversion of upstream Blender file `source/blender/python/intern/bpy_driver.hh` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_driver.hh";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting) (declarations only, as in the header)";

/// Shared driver namespace dict (`bpy_pydriver_Dict`), kept for speed.
pub const DRIVER_DICT_NAME: &str = "bpy_pydriver_Dict";
pub const DECLARATIONS: &[&str] = &[
    "bpy_pydriver_create_dict", "BPY_driver_secure_bytecode_test" ];
pub trait DriverApi {
    /// 0 on success, -1 when the dict already exists / creation fails.
    fn create_dict(&mut self) -> i32;
    fn secure_bytecode_test(&self, verbose: bool) -> bool;
}
#[cfg(test)]
mod tests { #[test] fn names() { assert_eq!(super::DECLARATIONS.len(), 2); } }
