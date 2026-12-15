//! Rust port of `blender/com/data_path.py`: parsing Blender RNA data
//! paths of animated properties, shape-key export filtering, and the
//! channelbag lookup for an action slot.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/com/data_path.py";
pub const ORIGINAL_LINES: u32 = 110;
pub const STATUS: &str = "written-partial: bpy path_resolve / action layers (modelled as data)";

/// Final property name of a data path; `None` for custom-property paths
/// ending in `]` (e.g. `["my_prop"]`).
pub fn get_target_property_name(data_path: &str) -> Option<&str> {
    if data_path.ends_with(']') {
        None
    } else {
        Some(data_path.rsplit('.').next().unwrap_or(data_path))
    }
}

/// Object part of a data path, without the animated property.
pub fn get_target_object_path(data_path: &str) -> &str {
    if data_path.ends_with(']') {
        return match data_path.rfind('[') {
            Some(idx) => &data_path[..idx],
            None => data_path,
        };
    }
    if let Some(rest) = data_path.strip_prefix("pose.bones[") {
        if let Some(end) = rest.find("\"]") {
            return &data_path[..10 + end + 2];
        }
    }
    match data_path.rfind('.') {
        Some(idx) => &data_path[..idx],
        None => "",
    }
}

/// (is_rotation, allowed rotation modes) for a target property.
pub fn get_rotation_modes(target_property: &str) -> (bool, &'static [&'static str]) {
    match target_property {
        "rotation_euler" | "delta_rotation_euler" => {
            (true, &["XYZ", "XZY", "YXZ", "YZX", "ZXY", "ZYX"])
        }
        "rotation_quaternion" | "delta_rotation_quaternion" => (true, &["QUATERNION"]),
        "rotation_axis_angle" => (true, &["AXIS_ANGLE"]),
        _ => (false, &[]),
    }
}

pub fn is_location(target_property: &str) -> bool { target_property.contains("location") }
pub fn is_rotation(target_property: &str) -> bool { target_property.contains("rotation") }
pub fn is_scale(target_property: &str) -> bool { target_property.contains("scale") }
pub fn get_delta_modes(target_property: &str) -> bool { target_property.starts_with("delta_") }
pub fn is_bone_anim_channel(data_path: &str) -> bool {
    data_path.get(..10) == Some("pose.bones")
}

/// One shape key block, reduced to what the export filter reads.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyBlock {
    pub name: String,
    pub mute: bool,
    /// Name of the relative key; equal to `name` for Basis-like keys.
    pub relative_key_name: String,
}

pub fn is_first_index(key_blocks: &[KeyBlock], k: &KeyBlock) -> bool {
    key_blocks.first().map(|f| f.name == k.name).unwrap_or(false)
}

/// Do not export muted keys, keys relative to themselves, or the Basis
/// (first) key.
pub fn skip_sk(key_blocks: &[KeyBlock], k: &KeyBlock) -> bool {
    k.name == k.relative_key_name || k.mute || is_first_index(key_blocks, k)
}

pub fn get_sk_exported<'a>(key_blocks: &'a [KeyBlock]) -> Vec<&'a KeyBlock> {
    key_blocks.iter().filter(|k| !skip_sk(key_blocks, k)).collect()
}

/// How `get_object_from_datapath` resolves: either the object itself, the
/// parent struct at `path_prop` (for TRS properties), or the full path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResolvedPath {
    ObjectItself,
    Parent(String),
    Full(String),
}

pub fn get_object_from_datapath(data_path: &str) -> ResolvedPath {
    match data_path.rfind('.') {
        None => ResolvedPath::ObjectItself,
        Some(idx) => {
            let (path_prop, path_attr) = (&data_path[..idx], &data_path[idx + 1..]);
            if matches!(
                path_attr,
                "rotation" | "scale" | "location" | "rotation_axis_angle"
                    | "rotation_euler" | "rotation_quaternion"
            ) {
                ResolvedPath::Parent(path_prop.to_string())
            } else {
                ResolvedPath::Full(data_path.to_string())
            }
        }
    }
}

/// Action layers/strips modelled as nested channelbag ids per slot.
/// The original is deliberately limited to the first layer and strip.
#[derive(Clone, Debug, Default)]
pub struct ActionModel {
    /// layers -> strips -> (slot identifier -> channelbag id)
    pub layers: Vec<Vec<Vec<(String, usize)>>>,
}

pub fn get_channelbag_for_slot(action: &ActionModel, slot: &str) -> Option<usize> {
    let strip = action.layers.first()?.first()?;
    strip.iter().find(|(s, _)| s == slot).map(|(_, id)| *id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths() {
        assert_eq!(get_target_property_name("pose.bones[\"Arm\"].location"), Some("location"));
        assert_eq!(get_target_property_name("[\"custom\"]"), None);
        assert_eq!(get_target_object_path("pose.bones[\"Arm\"].location"), "pose.bones[\"Arm\"]");
        assert_eq!(get_target_object_path("key_blocks[\"Smile\"].value"), "key_blocks[\"Smile\"]");
        assert_eq!(get_target_object_path("location"), "");
        assert!(is_bone_anim_channel("pose.bones[\"Arm\"].scale"));
        assert_eq!(
            get_object_from_datapath("modifiers[\"Subsurf\"].levels"),
            ResolvedPath::Full("modifiers[\"Subsurf\"].levels".into())
        );
    }
    #[test]
    fn shape_key_filter() {
        let kbs = vec![
            KeyBlock { name: "Basis".into(), mute: false, relative_key_name: "Basis".into() },
            KeyBlock { name: "Smile".into(), mute: false, relative_key_name: "Basis".into() },
            KeyBlock { name: "Muted".into(), mute: true, relative_key_name: "Basis".into() },
        ];
        let exported: Vec<&str> = get_sk_exported(&kbs).iter().map(|k| k.name.as_str()).collect();
        assert_eq!(exported, ["Smile"]);
    }
}
