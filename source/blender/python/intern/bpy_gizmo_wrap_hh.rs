//! Conversion of upstream Blender file `source/blender/python/intern/bpy_gizmo_wrap.hh` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_gizmo_wrap.hh";
pub const ORIGINAL_LINES: u32 = 20;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting) (declarations only, as in the header)";

/// Wrappers exposed to the RNA/WM API (no Python.h in this header).
pub const DECLARATIONS: &[&str] = &["BPY_RNA_gizmo_wrapper", "BPY_RNA_gizmogroup_wrapper"];
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GizmoTypeRecord { pub idname: String, pub srna_id: u64, pub struct_size: usize }
pub trait GizmoWrapApi {
    fn gizmo_wrapper(&self, gzt: &mut GizmoTypeRecord, userdata: &GizmoTypeRecord);
    fn gizmogroup_wrapper(&self, gzgt: &mut GizmoTypeRecord, userdata: &GizmoTypeRecord);
}
#[cfg(test)]
mod tests { #[test] fn names() { assert!(super::DECLARATIONS[0].contains("gizmo")); } }
