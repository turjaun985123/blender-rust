//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Node export: children/armature traversal decisions, camera and
//! light extension gating, mesh-source selection, skin eligibility
//! and TRS swizzle/omission. bpy object/vtree access is supplied
//! as plain facts; that access is the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/exp/nodes.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 642;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy object/depsgraph/vtree access omitted (traversal, mesh-source, skin-eligibility and TRS decisions modelled over plain data)";

pub const HOOK_NODE: &str = "gather_node_hook";
pub const HOOK_NODE_MESH: &str = "gather_node_mesh_hook";
pub const HOOK_NODE_NAME: &str = "gather_node_name_hook";

/// VExportNode blender_type values used here.
pub const TYPE_OBJECT: u32 = 1;
pub const TYPE_ARMATURE: u32 = 2;
pub const TYPE_BONE: u32 = 3;
pub const TYPE_COLLECTION: u32 = 6;
pub const TYPE_INSTANCE: u32 = 7;

/// Skin/mesh interaction in `gather_node`: a skin whose mesh failed
/// to export is dropped too (invalid glTF otherwise); TRS is only
/// written for unskinned nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeAssembly {
    pub keep_skin: bool,
    pub write_trs: bool,
}

pub fn node_assembly(has_skin: bool, has_mesh: bool, hook_export_mesh: bool) -> NodeAssembly {
    let mesh = has_mesh && hook_export_mesh;
    let keep_skin = has_skin && mesh;
    NodeAssembly { keep_skin, write_trs: !keep_skin }
}

/// Camera gate.
pub fn gather_camera(blender_type: u32, object_type: Option<&str>) -> bool {
    blender_type != TYPE_COLLECTION && object_type == Some("CAMERA")
}

/// Child traversal plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChildrenPlan {
    /// Non-bone children gathered as nodes.
    pub gather_object_children: bool,
    /// Root bones gathered as joints under this node.
    pub gather_root_joints: bool,
    /// Bone-parented objects re-attached under joints.
    pub gather_bone_parented: bool,
}

pub fn children_plan(
    blender_type: u32,
    armature_object_remove: bool,
    has_bone_children: bool,
) -> ChildrenPlan {
    // With armature removal, bones become children of any object;
    // otherwise only the armature node collects root joints.
    let gather_root_joints = blender_type == TYPE_ARMATURE
        || (armature_object_remove && has_bone_children);
    ChildrenPlan {
        gather_object_children: true,
        gather_root_joints,
        gather_bone_parented: gather_root_joints,
    }
}

/// Find a joint by name, depth-first (`__find_parent_joint`).
pub fn find_parent_joint<'a>(joints: &'a [JointNode], name: &str) -> Option<&'a JointNode> {
    for joint in joints {
        if joint.name == name {
            return Some(joint);
        }
        if let Some(found) = find_parent_joint(&joint.children, name) {
            return Some(found);
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq)]
pub struct JointNode {
    pub name: String,
    pub children: Vec<JointNode>,
}

/// Node extensions decision: KHR_node_visibility (invisible,
/// non-collection) and KHR_lights_punctual.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NodeExtensions {
    pub node_visibility_hidden: bool,
    pub lights_punctual: bool,
}

pub fn node_extensions(
    blender_type: u32,
    khr_node_visibility: bool,
    is_visible: bool,
    gltf_lights: bool,
    object_type: Option<&str>,
    instance_data_is_light: bool,
) -> NodeExtensions {
    let hidden = khr_node_visibility
        && blender_type != TYPE_COLLECTION
        && !is_visible;
    let lamp = gltf_lights
        && ((blender_type == TYPE_INSTANCE && instance_data_is_light)
            || matches!(object_type, Some("LAMP") | Some("LIGHT")));
    NodeExtensions {
        node_visibility_hidden: hidden,
        lights_punctual: lamp && blender_type != TYPE_COLLECTION,
    }
}

/// Mesh source selection (`__gather_mesh`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshSource {
    None,
    /// Curve/surface/font converted via to_mesh.
    NonMeshConversion,
    /// GN instance data (Mesh/PointCloud without an object).
    InstanceData,
    /// Object data, modifiers applied through depsgraph.
    AppliedModifiers,
    /// Object data as-is (shared/instanced).
    OriginalData,
}

pub fn mesh_source(
    blender_type: u32,
    object_type: Option<&str>,
    data_type_name: Option<&str>,
    force_as_empty: bool,
    gltf_apply: bool,
    has_modifiers: bool,
) -> MeshSource {
    if blender_type == TYPE_COLLECTION {
        return MeshSource::None;
    }
    if matches!(object_type, Some("CURVE") | Some("SURFACE") | Some("FONT")) {
        return MeshSource::NonMeshConversion;
    }
    if object_type.is_none() {
        return match data_type_name {
            Some("Mesh") | Some("PointCloud") => MeshSource::InstanceData,
            _ => MeshSource::None,
        };
    }
    if !matches!(object_type, Some("MESH") | Some("POINTCLOUD")) || force_as_empty {
        return MeshSource::None;
    }
    if gltf_apply && has_modifiers {
        MeshSource::AppliedModifiers
    } else {
        MeshSource::OriginalData
    }
}

/// Material fallback: a single empty slot means take materials from
/// the original object's slots.
pub fn use_original_material_slots(material_count: usize, first_is_none: bool) -> bool {
    material_count == 1 && first_is_none
}

/// Modifiers token kept for cache keys: dropped when empty, or
/// when not applying and skins are off / no armature modifier.
pub fn keep_modifiers(
    modifier_count: usize,
    gltf_apply: bool,
    gltf_skins: bool,
    has_armature_modifier: bool,
) -> bool {
    if modifier_count == 0 {
        return false;
    }
    if gltf_apply {
        return true;
    }
    gltf_skins && has_armature_modifier
}

/// Skin eligibility (`gather_skin` in nodes.py), including the
/// bone-parented-to-own-armature cycle guard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkinEligibility {
    Eligible,
    Collection,
    Lattice,
    NoArmatureModifier,
    NoVertexGroups,
    NoGroupedVertices,
    BoneParentCycle,
}

pub fn skin_eligibility(
    blender_type: u32,
    object_type: Option<&str>,
    has_armature_modifier_with_object: bool,
    vertex_group_count: usize,
    any_grouped_vertex: bool,
    ancestor_bone_parented_to_armature: bool,
) -> SkinEligibility {
    if blender_type == TYPE_COLLECTION {
        return SkinEligibility::Collection;
    }
    if object_type == Some("LATTICE") {
        return SkinEligibility::Lattice;
    }
    if !has_armature_modifier_with_object {
        return SkinEligibility::NoArmatureModifier;
    }
    if vertex_group_count == 0 {
        return SkinEligibility::NoVertexGroups;
    }
    if !any_grouped_vertex {
        return SkinEligibility::NoGroupedVertices;
    }
    if ancestor_bone_parented_to_armature {
        return SkinEligibility::BoneParentCycle;
    }
    SkinEligibility::Eligible
}

/// Where the local TRS matrix comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrsSource {
    World,
    /// World minus collection centre.
    WorldMinusCollectionCenter,
    ParentLocal,
    /// Parent skinned and grandparent is the armature: armature-local.
    ArmatureLocal,
}

pub fn trs_source(
    has_parent: bool,
    parent_has_skin: bool,
    grandparent_is_armature: bool,
    gltf_collection: bool,
    collection_center_mode: &str,
) -> TrsSource {
    if !has_parent {
        if gltf_collection && collection_center_mode != "WORLD_ORIGIN" {
            TrsSource::WorldMinusCollectionCenter
        } else {
            TrsSource::World
        }
    } else if !parent_has_skin {
        TrsSource::ParentLocal
    } else if grandparent_is_armature {
        TrsSource::ArmatureLocal
    } else {
        TrsSource::World
    }
}

/// Axis swizzles, Blender Z-up to glTF Y-up.
pub fn swizzle_location(loc: [f32; 3], yup: bool) -> [f32; 3] {
    if yup {
        [loc[0], loc[2], -loc[1]]
    } else {
        loc
    }
}

/// Quaternion (w, x, y, z) swizzle; w stays first.
pub fn swizzle_rotation(rot: [f32; 4], yup: bool) -> [f32; 4] {
    if yup {
        [rot[0], rot[1], rot[3], -rot[2]]
    } else {
        rot
    }
}

pub fn swizzle_scale(scale: [f32; 3], yup: bool) -> [f32; 3] {
    if yup {
        [scale[0], scale[2], scale[1]]
    } else {
        scale
    }
}

/// Round values near their identity component to exactly it
/// (`round_if_near` with the exporter's epsilon).
pub fn round_if_near(value: f32, target: f32) -> f32 {
    if (value - target).abs() < 1e-6 {
        target
    } else {
        value
    }
}

/// Final TRS with identity omission; rotation emitted xyzw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trs {
    pub translation: Option<[f32; 3]>,
    pub rotation: Option<[f32; 4]>,
    pub scale: Option<[f32; 3]>,
}

pub fn finalize_trs(trans: [f32; 3], rot_wxyz: [f32; 4], sca: [f32; 3], yup: bool) -> Trs {
    let trans = swizzle_location(trans, yup);
    let rot = swizzle_rotation(rot_wxyz, yup);
    let sca = swizzle_scale(sca, yup);
    let trans = [
        round_if_near(trans[0], 0.0),
        round_if_near(trans[1], 0.0),
        round_if_near(trans[2], 0.0),
    ];
    let rot = [
        round_if_near(rot[0], 1.0),
        round_if_near(rot[1], 0.0),
        round_if_near(rot[2], 0.0),
        round_if_near(rot[3], 0.0),
    ];
    let sca = [
        round_if_near(sca[0], 1.0),
        round_if_near(sca[1], 1.0),
        round_if_near(sca[2], 1.0),
    ];
    Trs {
        translation: if trans != [0.0, 0.0, 0.0] { Some(trans) } else { None },
        rotation: if rot != [1.0, 0.0, 0.0, 0.0] {
            Some([rot[1], rot[2], rot[3], rot[0]])
        } else {
            None
        },
        scale: if sca != [1.0, 1.0, 1.0] { Some(sca) } else { None },
    }
}

/// Node name default for GN instances.
pub fn node_name(object_name: Option<&str>) -> String {
    object_name.unwrap_or("GN Instance").to_string()
}

/// `__gather_matrix` always returns [] and `__gather_weights` None
/// in the original (TRS path used instead).
pub fn gather_matrix() -> Vec<f32> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trs_identity_omitted_and_swizzle() {
        let trs = finalize_trs([0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], [1.0, 1.0, 1.0], true);
        assert_eq!(trs, Trs { translation: None, rotation: None, scale: None });
        let trs = finalize_trs([1.0, 2.0, 3.0], [1.0, 0.0, 0.0, 0.0], [1.0, 2.0, 3.0], true);
        assert_eq!(trs.translation, Some([1.0, 3.0, -2.0]));
        assert_eq!(trs.scale, Some([1.0, 3.0, 2.0]));
    }

    #[test]
    fn skin_and_mesh_gates() {
        assert_eq!(
            skin_eligibility(TYPE_OBJECT, Some("MESH"), true, 2, true, true),
            SkinEligibility::BoneParentCycle
        );
        assert_eq!(
            mesh_source(TYPE_OBJECT, Some("CURVE"), None, false, true, false),
            MeshSource::NonMeshConversion
        );
        assert!(!node_assembly(true, false, true).keep_skin);
    }
}
