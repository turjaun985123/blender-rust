//! Rust counterpart of upstream `usd_hierarchy_iterator.hh`: declaration
//! of the export hierarchy iterator over stand-in records.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_hierarchy_iterator.hh";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str = "written";

use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Blender object types (`DNA_object_types.h`, values verified upstream).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ObjectType {
    Empty = 0,
    Mesh = 1,
    CurvesLegacy = 2,
    Surf = 3,
    Font = 4,
    Mball = 5,
    Lamp = 10,
    Camera = 11,
    Speaker = 12,
    Lightprobe = 13,
    Lattice = 22,
    Armature = 25,
    Curves = 27,
    Pointcloud = 28,
    Volume = 29,
    GreasePencil = 30,
}

/// `BASE_SELECTED` from `DNA_layer_types.h`.
pub const BASE_SELECTED: u32 = 1 << 0;

#[derive(Debug, Clone, PartialEq)]
pub struct BlenderObject {
    pub name: String,
    pub object_type: ObjectType,
    pub base_flag: u32,
    pub has_shape_keys: bool,
    pub can_export_skinned_mesh: bool,
}

/// Export switches consulted by the iterator (subset of USDExportParams).
#[derive(Debug, Clone, PartialEq)]
pub struct ExportParams {
    pub selected_objects_only: bool,
    pub export_meshes: bool,
    pub export_cameras: bool,
    pub export_lights: bool,
    pub export_curves: bool,
    pub export_volumes: bool,
    pub export_armatures: bool,
    pub export_points: bool,
    pub export_hair: bool,
    pub export_shapekeys: bool,
    pub merge_parent_xform: bool,
    pub use_instancing: bool,
    pub allow_unicode: bool,
    pub root_prim_path: String,
}

impl Default for ExportParams {
    fn default() -> Self {
        Self {
            selected_objects_only: false,
            export_meshes: true,
            export_cameras: true,
            export_lights: true,
            export_curves: true,
            export_volumes: true,
            export_armatures: true,
            export_points: true,
            export_hair: true,
            export_shapekeys: true,
            merge_parent_xform: false,
            use_instancing: false,
            allow_unicode: true,
            root_prim_path: String::new(),
        }
    }
}

/// One node of the export hierarchy (stand-in for `HierarchyContext`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HierarchyContext {
    pub object: Option<BlenderObject>,
    pub export_path: String,
    pub original_export_path: String,
    pub is_object_data_context: bool,
    pub is_parent: bool,
    pub is_prototype: bool,
    pub is_instance: bool,
    pub is_point_instancer: bool,
    pub has_duplicator: bool,
    pub is_point_instance: bool,
    pub is_point_proto: bool,
}

/// Writer kinds the iterator can create.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriterKind {
    Transform,
    Mesh,
    Camera,
    Light,
    Metaball,
    Text,
    Curves,
    Volume,
    Armature,
    Points,
    PointInstancer,
    Hair,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HierarchyWriter {
    pub kind: WriterKind,
    pub usd_path: String,
    /// Base-geometry path for point-instancer writers.
    pub base_path: Option<String>,
}

/// Object -> prim-path export map (armatures, skinned/shape-key meshes).
pub type ObjExportMap = HashMap<String, String>;

/// Iterator state declared by the header; behavior in the `_cc` counterpart.
#[derive(Debug, Clone, Default)]
pub struct UsdHierarchyIterator {
    pub stage_root_layer_path: String,
    pub export_time: f64,
    pub params: ExportParams,
    pub armature_export_map: ObjExportMap,
    pub skinned_mesh_export_map: ObjExportMap,
    pub shape_key_mesh_export_map: ObjExportMap,
    /// Prim path -> Blender ID names authored at that prim.
    pub exported_prim_map: BTreeMap<String, Vec<String>>,
    /// Instancer path -> set of (prototype path, object name).
    pub prototype_paths: BTreeMap<String, BTreeSet<(String, String)>>,
    /// Names of IDs present in Main, for prim-map resolution.
    pub known_ids: BTreeSet<String>,
    pub warnings: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn object_type_values() {
        assert_eq!(ObjectType::Mesh as i32, 1);
        assert_eq!(ObjectType::Armature as i32, 25);
        assert_eq!(ObjectType::GreasePencil as i32, 30);
        assert_eq!(BASE_SELECTED, 1);
    }
}
