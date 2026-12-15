//! Rust equivalent of upstream Blender file `source/blender/io/fbx/importer/fbx_import_util.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/fbx/importer/fbx_import_util.hh";
pub const ORIGINAL_LINES: u32 = 155;
pub const STATUS: &str = "written-partial: ufbx types replaced by stand-in math records; matrix helpers implemented locally (see fbx_import_util.cc)";

use std::collections::{HashMap, HashSet};

pub type ElementId = u64;
pub type ObjectId = u64;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f64, pub y: f64, pub z: f64 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat { pub x: f64, pub y: f64, pub z: f64, pub w: f64 }
impl Default for Quat {
    fn default() -> Self { Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 } }
}
/// Column-major 4x4, translation in column 3 (ufbx layout).
pub type Mat4 = [[f64; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}
pub fn mat4_invert(m: &Mat4) -> Mat4 {
    let mut a = [[0.0f64; 8]; 4];
    for row in 0..4 {
        for col in 0..4 { a[row][col] = m[col][row]; }
        a[row][4 + row] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&x, &y| a[x][col].abs().total_cmp(&a[y][col].abs())).unwrap();
        if a[pivot][col].abs() < 1e-15 { return MAT4_IDENTITY; }
        a.swap(col, pivot);
        let div = a[col][col];
        for v in &mut a[col] { *v /= div; }
        for row in 0..4 {
            if row != col {
                let factor = a[row][col];
                for k in 0..8 { let sub = factor * a[col][k]; a[row][k] -= sub; }
            }
        }
    }
    let mut out = MAT4_IDENTITY;
    for row in 0..4 {
        for col in 0..4 { out[col][row] = a[row][4 + col]; }
    }
    out
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}
impl Default for Transform {
    fn default() -> Self {
        Self {
            translation: Vec3::default(), rotation: Quat::default(),
            scale: Vec3 { x: 1.0, y: 1.0, z: 1.0 },
        }
    }
}
/// Minimal node view the mapping helpers need.
#[derive(Clone, Copy, Debug)]
pub struct NodeView {
    pub id: ElementId,
    pub parent: Option<ElementId>,
    pub parent_is_root: bool,
    pub geometry_to_world: Mat4,
}
impl Default for NodeView {
    fn default() -> Self {
        Self { id: 0, parent: None, parent_is_root: false, geometry_to_world: MAT4_IDENTITY }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FbxShapeKey { pub key: u64, pub block: u64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FbxSkinnedMesh {
    pub node: ElementId,
    pub object: ObjectId,
    pub armature: ObjectId,
    pub bind_cluster: u64,
}

/// All cross-references built while importing one FBX scene.
#[derive(Clone, Debug, Default)]
pub struct FbxElementMapping {
    pub imported_objects: HashSet<ObjectId>,
    pub el_to_object: HashMap<ElementId, ObjectId>,
    pub el_to_shape_key: HashMap<ElementId, FbxShapeKey>,
    pub mat_to_material: HashMap<ElementId, u64>,
    pub bone_to_armature: HashMap<ElementId, ObjectId>,
    pub skinned_meshes: Vec<FbxSkinnedMesh>,
    pub meshes_reparented_to_armature: HashSet<ObjectId>,
    /// World -> root bone, in posed and in node transform.
    pub armature_world_to_arm_pose_matrix: HashMap<ObjectId, Mat4>,
    pub armature_world_to_arm_node_matrix: HashMap<ObjectId, Mat4>,
    /// Bone nodes that became actual armature bones.
    pub node_is_blender_bone: HashSet<ElementId>,
    /// Blender object name per node (may differ from the FBX name).
    pub node_to_name: HashMap<ElementId, String>,
    /// Bone node -> bind matrix (bone local bind space to world).
    pub bone_to_bind_matrix: HashMap<ElementId, Mat4>,
    pub bone_to_length: HashMap<ElementId, f64>,
    /// Bone orientation correction (rotation only):
    /// blender_matrix = fbx_matrix * correction_matrix.
    pub bone_to_correction: HashMap<ElementId, Mat4>,
    pub bone_is_skinned: HashSet<ElementId>,
    pub global_conv_matrix: Mat4,
    /// Manual-orientation scene rotation (see fbx_import.cc).
    pub rotate_scene: bool,
    pub scene_matrix: Mat4,
    pub scene_rotation: Quat,
    /// Bake-space-transform axis conversion.
    pub bake_axes: bool,
    pub bake_axes_matrix: Mat4,
    pub bake_axes_rotation: Quat,
}
impl FbxElementMapping {
    pub fn new() -> Self {
        Self {
            global_conv_matrix: MAT4_IDENTITY,
            scene_matrix: MAT4_IDENTITY,
            bake_axes_matrix: MAT4_IDENTITY,
            ..Self::default()
        }
    }
    pub fn get_node_bind_matrix(&self, node: &NodeView) -> Mat4 {
        self.bone_to_bind_matrix.get(&node.id).copied().unwrap_or(node.geometry_to_world)
    }
    pub fn find_bone_correction(&self, node: ElementId) -> Option<&Mat4> {
        self.bone_to_correction.get(&node)
    }
    /// For objects parented to a bone: bone tail (parent space) back
    /// to FBX bone node space, undoing length offset and correction.
    pub fn calc_bone_child_offset_matrix(&self, bone_node: ElementId) -> Mat4 {
        let mut offset = match self.find_bone_correction(bone_node) {
            Some(correction) => mat4_invert(correction),
            None => MAT4_IDENTITY,
        };
        offset[3][1] = -self.bone_to_length.get(&bone_node).copied().unwrap_or(0.0);
        offset
    }
    pub fn calc_local_bind_matrix(
        &self, bone_node: &NodeView, parent: Option<&NodeView>, world_to_arm: &Mat4,
    ) -> Mat4 {
        let res = self.get_node_bind_matrix(bone_node);
        let parent_inv = match parent {
            Some(parent) if !bone_node.parent_is_root => {
                mat4_invert(&self.get_node_bind_matrix(parent))
            }
            _ => *world_to_arm,
        };
        mat4_mul(&parent_inv, &res)
    }
}

/// Declarations defined in fbx_import_util.cc:
/// get_fbx_name, camera_light_transform_to_matrix,
/// expand_shape_key_range, bake_axes_rotates_object_data,
/// bake_axes_rotates_parent_space, adjust_object_transform,
/// matrix_to_m44, ufbx_matrix_to_obj, node_matrix_to_obj,
/// get_custom_property_name, read_custom_properties (ID and pose
/// channel), calc_bone_pose_matrix.
pub trait FbxImportUtil {
    fn get_fbx_name<'a>(&self, name: &'a str, default: &'a str) -> &'a str {
        if name.is_empty() { default } else { name }
    }
}
