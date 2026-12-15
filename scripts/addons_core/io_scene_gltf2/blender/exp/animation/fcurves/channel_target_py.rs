//! Rust port of `exp/animation/fcurves/channel_target.py`: building
//! glTF animation channel targets (node + path) for fcurve channels,
//! including KHR_animation_pointer extras/data targets.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/fcurves/channel_target.py";
pub const ORIGINAL_LINES: u32 = 118;
pub const STATUS: &str = "written-partial: bpy vtree/user-extension hooks (node resolution modelled as lookup)";

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct AnimationChannelTarget {
    pub node: Option<String>,
    pub path: Option<String>,
    /// Set for sampled-animation use, as in the original.
    pub tmp_alpha_cst: bool,
}

/// Blender property -> glTF target path (from `com/conversion.py`).
fn get_target(property: &str) -> Option<&'static str> {
    Some(match property {
        "delta_location" | "location" => "translation",
        "delta_rotation_euler" | "delta_rotation_quaternion" | "rotation_axis_angle"
        | "rotation_euler" | "rotation_quaternion" => "rotation",
        "delta_scale" | "scale" => "scale",
        "value" => "weights",
        _ => return None,
    })
}

fn get_impacted_data(id_type: &str) -> Option<&'static str> {
    Some(match id_type {
        "OBJECT" | "BONE" => "nodes",
        "MESH" => "meshes",
        "MATERIAL" | "NODETREE" => "materials",
        "LIGHT" => "extensions/KHR_lights_punctual/lights",
        "CAMERA" => "cameras",
        _ => return None,
    })
}

/// Node lookup supplied by the caller (vtree/joint gathering).
pub type NodeLookup<'a> = &'a dyn Fn(&str, &str, Option<&str>) -> Option<String>;

/// `__gather_path`. For NODETREE, the path is found in the recorded
/// animation-pointer material paths; otherwise it is the glTF target of
/// the first non-`None` channel's property (shape-key channel groups may
/// contain holes).
pub fn gather_path(
    id_type: &str,
    channel_data_paths: &[Option<&str>],
    material_pointer_paths: &HashMap<String, String>,
) -> Option<String> {
    if id_type == "NODETREE" {
        let first = channel_data_paths.iter().flatten().next()?;
        let key = format!("node_tree.{first}");
        return material_pointer_paths.get(&key).cloned();
    }
    let first = channel_data_paths.iter().flatten().next()?;
    let target = first.rsplit('.').next().unwrap_or(first);
    get_target(target).map(|s| s.to_string())
}

/// `gather_fcurve_channel_target` (cached in the original).
pub fn gather_fcurve_channel_target(
    id_type: &str,
    elem_uuid: &str,
    channel_data_paths: &[Option<&str>],
    bone: Option<&str>,
    material_pointer_paths: &HashMap<String, String>,
    node_lookup: NodeLookup,
) -> AnimationChannelTarget {
    AnimationChannelTarget {
        node: node_lookup(id_type, elem_uuid, bone),
        path: gather_path(id_type, channel_data_paths, material_pointer_paths),
        tmp_alpha_cst: false,
    }
}

/// Extract the custom-property name from an extras data path:
/// `pose.bones["Arm"]["prop"]` or `["prop"]`.
pub fn custom_property_name(custom_property: &str) -> Option<&str> {
    if custom_property.starts_with("pose.bones") {
        let after = custom_property.split("][").nth(1)?;
        after.get(1..after.len().saturating_sub(2))
    } else {
        custom_property.get(2..custom_property.len().saturating_sub(2))
    }
}

/// `gather_fcurve_channel_target_extras`. `None` (with a warning in the
/// original) for unsupported id types.
pub fn gather_fcurve_channel_target_extras(
    id_type: &str,
    elem_uuid: &str,
    bone: Option<&str>,
    custom_property: &str,
    node_lookup: NodeLookup,
) -> Option<AnimationChannelTarget> {
    let impacted = get_impacted_data(id_type)?;
    let prop = custom_property_name(custom_property)?;
    Some(AnimationChannelTarget {
        node: node_lookup(id_type, elem_uuid, bone),
        path: Some(format!("/{impacted}/XXX/extras/{prop}")),
        tmp_alpha_cst: false,
    })
}

/// `gather_fcurve_channel_target_data`: `gltf_prop` is the resolved glTF
/// property name (see `anim_extra_utils::get_gltf_name_from_blender_property`).
pub fn gather_fcurve_channel_target_data(
    id_type: &str,
    elem_uuid: &str,
    bone: Option<&str>,
    gltf_prop: &str,
    node_lookup: NodeLookup,
) -> Option<AnimationChannelTarget> {
    let impacted = get_impacted_data(id_type)?;
    Some(AnimationChannelTarget {
        node: node_lookup(id_type, elem_uuid, bone),
        path: Some(format!("/{impacted}/XXX/{gltf_prop}")),
        tmp_alpha_cst: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn targets() {
        let lookup = |_: &str, uuid: &str, _: Option<&str>| Some(format!("node:{uuid}"));
        let paths = HashMap::new();
        let target = gather_fcurve_channel_target(
            "OBJECT",
            "obj1",
            &[None, Some("pose.bones[\"Arm\"].rotation_quaternion")],
            Some("Arm"),
            &paths,
            &lookup,
        );
        assert_eq!(target.path.as_deref(), Some("rotation"));
        assert_eq!(target.node.as_deref(), Some("node:obj1"));

        let extras = gather_fcurve_channel_target_extras(
            "OBJECT", "obj1", Some("Arm"), "pose.bones[\"Arm\"][\"health\"]", &lookup,
        )
        .unwrap();
        assert_eq!(extras.path.as_deref(), Some("/nodes/XXX/extras/health"));
        assert!(gather_fcurve_channel_target_extras("WORLD", "x", None, "[\"p\"]", &lookup).is_none());
    }
    #[test]
    fn nodetree_path() {
        let mut paths = HashMap::new();
        paths.insert(
            "node_tree.nodes[\"Principled\"].inputs[0].default_value".to_string(),
            "/materials/XXX/pbrMetallicRoughness/baseColorFactor".to_string(),
        );
        let path = gather_path(
            "NODETREE",
            &[Some("nodes[\"Principled\"].inputs[0].default_value")],
            &paths,
        );
        assert_eq!(path.as_deref(), Some("/materials/XXX/pbrMetallicRoughness/baseColorFactor"));
    }
}
