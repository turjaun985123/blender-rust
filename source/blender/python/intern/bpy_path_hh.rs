//! Conversion of upstream Blender file `source/blender/python/intern/bpy_path.hh` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_path.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting) (declaration only, as in the header)";

//! Declaration mirroring the header: creation of the `_bpy_path` module.
pub const MODULE_NAME: &str = "_bpy_path";
pub trait PathModuleApi { fn init_bpy_path(&self) -> &'static str; }
#[cfg(test)]
mod tests { #[test] fn name() { assert_eq!(super::MODULE_NAME, "_bpy_path"); } }
