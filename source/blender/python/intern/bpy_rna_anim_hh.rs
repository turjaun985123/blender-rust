//! Conversion of upstream Blender file `source/blender/python/intern/bpy_rna_anim.hh` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_anim.hh";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting) (declarations only, as in the header)";

//! Declarations mirroring the header: keyframe/driver methods and their
//! docstrings, consumed by the RNA struct type.
pub const DOC_NAMES: &[&str] = &[
    "pyrna_struct_keyframe_insert_doc", "pyrna_struct_keyframe_delete_doc",
    "pyrna_struct_driver_add_doc", "pyrna_struct_driver_remove_doc",
];
pub trait RnaAnimApi {
    fn keyframe_insert(&self, data_path: &str) -> Result<bool, String>;
    fn keyframe_delete(&self, data_path: &str) -> Result<bool, String>;
    fn driver_add(&self, path: &str, index: i32) -> Result<String, String>;
    fn driver_remove(&self, path: &str, index: i32) -> Result<bool, String>;
}
#[cfg(test)]
mod tests { #[test] fn docs() { assert_eq!(super::DOC_NAMES.len(), 4); } }
