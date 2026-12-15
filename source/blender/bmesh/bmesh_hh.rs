//! Rust port of `source/blender/bmesh/bmesh.hh` (commit 7d892b4e).
//! Umbrella header: module documentation plus the list of public
//! sub-headers it re-exports, and the naming/slot conventions as data.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/bmesh.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 212;
/// Conversion status of this file.
pub const STATUS: &str = "written";


/// Sub-headers re-exported by `bmesh.hh`, in include order.
pub const PUBLIC_INCLUDES: &[&str] = &[
    "bmesh_class.hh",
    "intern/bmesh_error.hh", "intern/bmesh_operator_api.hh",
    "intern/bmesh_callback_generic.hh", "intern/bmesh_construct.hh",
    "intern/bmesh_core.hh", "intern/bmesh_delete.hh", "intern/bmesh_edgeloop.hh",
    "intern/bmesh_interp.hh", "intern/bmesh_iterators.hh", "intern/bmesh_log.hh",
    "intern/bmesh_marking.hh", "intern/bmesh_mesh.hh", "intern/bmesh_mesh_convert.hh",
    "intern/bmesh_mesh_debug.hh", "intern/bmesh_mesh_duplicate.hh",
    "intern/bmesh_mesh_normals.hh", "intern/bmesh_mesh_partial_update.hh",
    "intern/bmesh_mesh_tessellate.hh", "intern/bmesh_mesh_validate.hh",
    "intern/bmesh_mods.hh", "intern/bmesh_operators.hh", "intern/bmesh_polygon.hh",
    "intern/bmesh_polygon_edgenet.hh", "intern/bmesh_query.hh",
    "intern/bmesh_query_uv.hh", "intern/bmesh_uvselect.hh", "intern/bmesh_walkers.hh",
    "intern/bmesh_inline.hh",
];
/// The four element kinds, in the order the header introduces them.
pub const ELEMENT_KINDS: &[&str] = &["BMFace", "BMLoop", "BMEdge", "BMVert"];
/// Operator slot types (`BMO_OP_SLOT_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BmoSlotType { Int, Bool, Float, Pointer, Matrix, Vector, ElementBuffer, Mapping }
impl BmoSlotType {
    pub fn name(&self) -> &'static str {
        match self { Self::Int => "BMO_OP_SLOT_INT", Self::Bool => "BMO_OP_SLOT_BOOL",
            Self::Float => "BMO_OP_SLOT_FLT", Self::Pointer => "BMO_OP_SLOT_PTR",
            Self::Matrix => "BMO_OP_SLOT_MAT", Self::Vector => "BMO_OP_SLOT_VEC",
            Self::ElementBuffer => "BMO_OP_SLOT_ELEMENT_BUF", Self::Mapping => "BMO_OP_SLOT_MAPPING" }
    }
    pub const ALL: [Self; 8] = [Self::Int, Self::Bool, Self::Float, Self::Pointer,
        Self::Matrix, Self::Vector, Self::ElementBuffer, Self::Mapping];
}
/// Function-name prefix conventions of the module.
pub const NAMING_CONVENTIONS: &[(&str, &str)] = &[
    ("bmesh_kernel_", "low level primitive functions"),
    ("bmesh_", "low level API"),
    ("bm_", "static/internal helpers"),
    ("BM_", "high level API, usable anywhere"),
    ("BMO_", "high level operator API"),
    ("bmo_", "low level operator API"),
    ("_bm_", "macro-only helpers"),
];
pub fn classify_function_name(name: &str) -> Option<&'static str> {
    NAMING_CONVENTIONS.iter().find(|(p, _)| name.starts_with(p)).map(|(_, d)| *d)
}
pub fn is_public_include(path: &str) -> bool { PUBLIC_INCLUDES.contains(&path) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn umbrella_contents() {
        assert_eq!(PUBLIC_INCLUDES.first(), Some(&"bmesh_class.hh"));
        assert_eq!(PUBLIC_INCLUDES.last(), Some(&"intern/bmesh_inline.hh"));
        assert!(is_public_include("intern/bmesh_core.hh"));
        assert!(!is_public_include("intern/bmesh_private.hh"));
        assert_eq!(BmoSlotType::ALL.len(), 8);
        assert_eq!(classify_function_name("BM_vert_create"), Some("high level API, usable anywhere"));
        assert_eq!(classify_function_name("bmesh_kernel_loop_reverse"), Some("low level primitive functions"));
    }
}
