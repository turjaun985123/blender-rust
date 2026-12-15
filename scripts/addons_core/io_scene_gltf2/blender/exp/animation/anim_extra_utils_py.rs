//! Rust port of `exp/animation/anim_extra_utils.py`: resolving which
//! glTF element / Blender element an animated data path belongs to, for
//! KHR_animation_pointer and extras animation. Blender/glTF objects are
//! modelled by string identifiers.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/anim_extra_utils.py";
pub const ORIGINAL_LINES: u32 = 169;
pub const STATUS: &str = "written-partial: bpy vtree/material identifier tables (modelled as lookup maps)";

use std::collections::HashMap;

/// Lookup tables the original reads from `export_settings`.
#[derive(Clone, Debug, Default)]
pub struct AnimExtraTables {
    /// object uuid -> glTF node id
    pub node_of_object: HashMap<String, String>,
    /// object uuid -> glTF mesh id (of its node)
    pub mesh_of_object: HashMap<String, String>,
    /// (object uuid, bone name) -> joint vnode id
    pub joint_of_bone: HashMap<(String, String), String>,
    /// material uuid -> glTF material id
    pub gltf_material: HashMap<String, String>,
    /// material uuid -> Blender material id
    pub blender_material: HashMap<String, String>,
    /// mesh uuid -> Blender mesh id
    pub blender_mesh: HashMap<String, String>,
    /// light id -> glTF light id
    pub gltf_light: HashMap<String, String>,
    /// camera id -> glTF camera id
    pub gltf_camera: HashMap<String, String>,
    /// object uuid -> mesh datablock id / object datablock id
    pub mesh_id_of_object: HashMap<String, String>,
    pub object_id_of_object: HashMap<String, String>,
    /// (object uuid, bone name) -> bone datablock id
    pub bone_id: HashMap<(String, String), String>,
    /// extras holder id -> glTF extras owner id
    pub gltf_extras: HashMap<String, String>,
}

/// `gather_animated_node`: glTF element animated for an id type.
pub fn gather_animated_node(
    type_element: &str,
    elem_uuid: &str,
    bone: Option<&str>,
    tables: &AnimExtraTables,
) -> Option<String> {
    match type_element {
        "OBJECT" => match bone {
            Some(bone) => tables
                .joint_of_bone
                .get(&(elem_uuid.to_string(), bone.to_string()))
                .cloned(),
            None => tables.node_of_object.get(elem_uuid).cloned(),
        },
        "MESH" => tables.mesh_of_object.get(elem_uuid).cloned(),
        "KEY" => tables.node_of_object.get(elem_uuid).cloned(),
        "MATERIAL" | "NODETREE" => tables.gltf_material.get(elem_uuid).cloned(),
        "LIGHT" => tables.gltf_light.get(elem_uuid).cloned(),
        "CAMERA" => tables.gltf_camera.get(elem_uuid).cloned(),
        _ => None, // not implemented (yet)
    }
}

/// Result of `gather_blender_element`.
#[derive(Clone, Debug, PartialEq)]
pub struct BlenderElementRef {
    pub element_id: String,
    pub bone_name: Option<String>,
    pub on_type: &'static str,
}

/// `gather_blender_element`: resolve (main type, data type, id) to the
/// Blender element and its animation id type. `known_ids` stands in for
/// scanning `bpy.data.cameras/lights/objects` by `id()`.
pub fn gather_blender_element(
    blender_main_type: Option<&str>,
    blender_type_data: &str,
    blender_id: &str,
    tables: &AnimExtraTables,
    known_ids: &[String],
    bone_owner: Option<(&str, &str)>, // (armature object id, bone name) for "bones"
) -> Option<BlenderElementRef> {
    let known = |id: &str| known_ids.iter().any(|k| k == id).then(|| id.to_string());
    let (element_id, bone_name, on_type) = match (blender_main_type, blender_type_data) {
        (_, "materials") => (tables.blender_material.get(blender_id).cloned()?, None, "MATERIAL"),
        (_, "cameras") => (known(blender_id)?, None, "CAMERA"),
        (_, "lights") => (known(blender_id)?, None, "LIGHT"),
        (Some(_), "meshes") => (tables.blender_mesh.get(blender_id).cloned()?, None, "MESH"),
        (Some(_), "objects") => (known(blender_id)?, None, "OBJECT"),
        (Some(_), "bones") => {
            let (armature, bone) = bone_owner?;
            (armature.to_string(), Some(bone.to_string()), "OBJECT")
        }
        _ => return None, // should not happen
    };
    Some(BlenderElementRef { element_id, bone_name, on_type })
}

/// Which id an extras animation should be keyed by, depending on mode:
/// in ACTIONS/ACTIVE_ACTIONS, meshes/objects/bones resolve through the
/// vtree to their datablock ids; otherwise the id passes through.
pub fn gather_animated_blender_id(
    blender_main_type: Option<&str>,
    blender_type_data: &str,
    blender_id: &str,
    bone_name: Option<&str>,
    animation_mode: &str,
    tables: &AnimExtraTables,
) -> String {
    if blender_main_type != Some("extras") {
        return blender_id.to_string();
    }
    let actions_mode = matches!(animation_mode, "ACTIONS" | "ACTIVE_ACTIONS");
    match blender_type_data {
        "meshes" if actions_mode => tables
            .mesh_id_of_object
            .get(blender_id)
            .cloned()
            .unwrap_or_else(|| blender_id.to_string()),
        "objects" if actions_mode => tables
            .object_id_of_object
            .get(blender_id)
            .cloned()
            .unwrap_or_else(|| blender_id.to_string()),
        "bones" => match bone_name {
            Some(bone) => tables
                .bone_id
                .get(&(blender_id.to_string(), bone.to_string()))
                .cloned()
                .unwrap_or_else(|| blender_id.to_string()),
            None => blender_id.to_string(),
        },
        _ => blender_id.to_string(),
    }
}

/// `gather_animated_node_for_data`.
pub fn gather_animated_node_for_data(
    blender_main_type: Option<&str>,
    blender_type_data: &str,
    blender_id: &str,
    bone_name: Option<&str>,
    animation_mode: &str,
    extras_enabled: bool,
    anim_pointer_enabled: bool,
    tables: &AnimExtraTables,
) -> Option<String> {
    match blender_main_type {
        None => match blender_type_data {
            "materials" => tables.gltf_material.get(blender_id).cloned(),
            "lights" => tables.gltf_light.get(blender_id).cloned(),
            "cameras" => tables.gltf_camera.get(blender_id).cloned(),
            _ => None,
        },
        Some("extras") => {
            if !(extras_enabled && anim_pointer_enabled) {
                return None;
            }
            let used_id = gather_animated_blender_id(
                blender_main_type,
                blender_type_data,
                blender_id,
                bone_name,
                animation_mode,
                tables,
            );
            tables.gltf_extras.get(&used_id).cloned()
        }
        _ => None,
    }
}

/// glTF collection impacted by an id type. Keep in sync with the table
/// in `extras::generate_extras`.
pub fn get_impacted_data(id_type: &str) -> Option<&'static str> {
    Some(match id_type {
        "OBJECT" | "BONE" => "nodes",
        "MESH" => "meshes",
        "MATERIAL" | "NODETREE" => "materials",
        "LIGHT" => "extensions/KHR_lights_punctual/lights",
        "CAMERA" => "cameras",
        _ => return None,
    })
}

/// `get_gltf_name_from_blender_property`: look the Blender property up in
/// the recorded animation-pointer paths (`paths`: blender prop -> glTF
/// pointer path); fall back to the property name, with the camera
/// `lens` -> `yfov` exception.
pub fn get_gltf_name_from_blender_property(
    id_type: &str,
    blender_property: &str,
    paths: &HashMap<String, String>,
) -> String {
    let collection = match id_type {
        "LIGHT" => Some("lights"),
        "CAMERA" => Some("cameras"),
        "MATERIAL" => Some("materials"),
        _ => None,
    };
    let Some(collection) = collection else {
        return blender_property.to_string();
    };
    if let Some(path) = paths.get(blender_property) {
        if let Some(last) = path.rsplit('/').next() {
            return last.to_string();
        }
    }
    if collection == "cameras" && blender_property == "lens" {
        return "yfov".to_string();
    }
    blender_property.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn node_resolution() {
        let mut tables = AnimExtraTables::default();
        tables.node_of_object.insert("obj1".into(), "node1".into());
        tables.joint_of_bone.insert(("obj1".into(), "Arm".into()), "joint1".into());
        assert_eq!(gather_animated_node("OBJECT", "obj1", None, &tables).as_deref(), Some("node1"));
        assert_eq!(
            gather_animated_node("OBJECT", "obj1", Some("Arm"), &tables).as_deref(),
            Some("joint1")
        );
        assert_eq!(gather_animated_node("WORLD", "obj1", None, &tables), None);
        assert_eq!(get_impacted_data("LIGHT"), Some("extensions/KHR_lights_punctual/lights"));
    }
    #[test]
    fn gltf_name_lookup() {
        let mut paths = HashMap::new();
        paths.insert("energy".to_string(), "/extensions/KHR_lights_punctual/lights/XXX/intensity".to_string());
        assert_eq!(get_gltf_name_from_blender_property("LIGHT", "energy", &paths), "intensity");
        assert_eq!(get_gltf_name_from_blender_property("CAMERA", "lens", &paths), "yfov");
        assert_eq!(get_gltf_name_from_blender_property("OBJECT", "location", &paths), "location");
    }
}
