//! Conversion of upstream Blender file `source/blender/python/intern/bpy_intern_string.hh` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_intern_string.hh";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting) (declarations only, as in the header)";

/// Interned strings declared extern, in header order.
pub const INTERNED: &[&str] = &[
    "__annotations__", "__doc__", "__main__", "__module__", "__name__", "__slots__",
    "attr", "bl_property", "bl_rna", "bl_target_properties", "bpy.types", "frame",
    "properties", "register", "self", "depsgraph", "unregister",
];
pub const DECLARATIONS: &[&str] = &["bpy_intern_string_init", "bpy_intern_string_exit"];
#[cfg(test)]
mod tests { #[test] fn count() { assert_eq!(super::INTERNED.len(), 17); } }
