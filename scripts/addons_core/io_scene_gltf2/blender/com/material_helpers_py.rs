//! Rust port of `blender/com/material_helpers.py`: glTF settings node
//! group names (incl. legacy names for old files) and the full socket /
//! node layout created by `create_settings_group`, extracted as data.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/com/material_helpers.py";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written-partial: bpy node-group creation (layout extracted as data)";

pub fn get_gltf_node_old_name() -> &'static str { "glTF Settings" }
pub fn get_gltf_old_group_node_name() -> &'static str { "glTF Metallic Roughness" }
pub fn get_gltf_node_name() -> &'static str { "glTF Material Output" }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SettingsSocket {
    pub name: &'static str,
    pub socket_type: &'static str,
    pub default_value: Option<f64>,
    pub purpose: &'static str,
}

pub const SETTINGS_SOCKETS: &[SettingsSocket] = &[
    SettingsSocket { name: "Occlusion", socket_type: "NodeSocketFloat", default_value: None, purpose: "glTF core occlusion" },
    SettingsSocket { name: "Thickness", socket_type: "NodeSocketFloat", default_value: Some(0.0), purpose: "KHR_materials_volume" },
    SettingsSocket { name: "Dispersion", socket_type: "NodeSocketFloat", default_value: Some(0.0), purpose: "KHR_materials_dispersion" },
    SettingsSocket { name: "Iridescence Factor", socket_type: "NodeSocketFloat", default_value: Some(0.0), purpose: "KHR_materials_iridescence" },
    SettingsSocket { name: "Iridescence Thickness Minimum", socket_type: "NodeSocketFloat", default_value: Some(100.0), purpose: "KHR_materials_iridescence" },
];

pub const SETTINGS_NODES: &[(&str, (i32, i32))] =
    &[("NodeGroupOutput", (0, 0)), ("NodeGroupInput", (-200, 0))];
pub const SETTINGS_TREE_TYPE: &str = "ShaderNodeTree";

pub fn is_gltf_settings_name(name: &str) -> bool {
    name == get_gltf_node_name() || name == get_gltf_node_old_name()
        || name == get_gltf_old_group_node_name()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_and_sockets() {
        assert!(is_gltf_settings_name("glTF Settings"));
        assert!(!is_gltf_settings_name("Principled BSDF"));
        assert_eq!(SETTINGS_SOCKETS[4].default_value, Some(100.0));
    }
}
