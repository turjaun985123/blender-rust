//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! KHR_materials_anisotropy import: scalar defaults, or the
//! texture decode graph (tangent, multiply-add unpack, atan2,
//! rotation conversion). Modelled as values + node/link plan;
//! bpy node creation is the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/imp/KHR_materials_anisotropy.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 128;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy node creation omitted (defaults, UV-map choice and full decode-graph plan modelled as data)";

pub const EXTENSION: &str = "KHR_materials_anisotropy";

/// Extension values with original defaults (strength 0, rotation 0).
#[derive(Debug, Clone, PartialEq)]
pub struct AnisotropyExt {
    pub strength: f32,
    pub rotation: f32,
    pub has_texture: bool,
    pub tex_coord: Option<u32>,
    /// KHR_texture_transform texCoord on the texture, if present.
    pub transform_tex_coord: Option<u32>,
    pub has_normal_texture: bool,
}

impl Default for AnisotropyExt {
    fn default() -> Self {
        AnisotropyExt {
            strength: 0.0,
            rotation: 0.0,
            has_texture: false,
            tex_coord: None,
            transform_tex_coord: None,
            has_normal_texture: false,
        }
    }
}

/// glTF anisotropy rotation to Blender: the conversion helper maps
/// the stored angle into the Principled socket's convention
/// (negated, wrapped to [0, 2pi) in the exporter counterpart).
pub fn rotation_gltf_to_blender(rotation: f32) -> f32 {
    let two_pi = std::f32::consts::TAU;
    let r = (-rotation) % two_pi;
    if r < 0.0 {
        r + two_pi
    } else {
        r
    }
}

/// UV map name for the tangent node: texture's texCoord, overridden
/// by its KHR_texture_transform texCoord when a normal texture
/// exists (original reads the transform off the anisotropy
/// tex_info inside that branch).
pub fn tangent_uv_map(ext: &AnisotropyExt) -> String {
    let mut uv_idx = ext.tex_coord.unwrap_or(0);
    if ext.has_normal_texture {
        if let Some(tc) = ext.transform_tex_coord {
            uv_idx = tc;
        }
    }
    if uv_idx == 0 {
        "UVMap".to_string()
    } else {
        format!("UVMap.{uv_idx:03}")
    }
}

/// One planned node of the texture decode graph.
#[derive(Debug, Clone, PartialEq)]
pub struct PlannedNode {
    pub id: &'static str,
    pub node_type: &'static str,
    pub label: Option<&'static str>,
    pub operation: Option<&'static str>,
    pub location: (i32, i32),
}

/// Full plan for the textured case, offsets relative to `location`
/// in 180px steps exactly as the original lays them out.
#[derive(Debug, Clone, PartialEq)]
pub struct AnisotropyGraph {
    pub nodes: Vec<PlannedNode>,
    /// (from node, from socket, to node, to socket)
    pub links: Vec<(&'static str, &'static str, &'static str, &'static str)>,
    pub tangent_direction_type: &'static str,
    pub tangent_uv_map: String,
    pub multiply_strength_default: f32,
    pub divide_default: f32,
    pub rotation_add_default: f32,
    pub multiply_add_scale: [f32; 3],
    pub multiply_add_offset: [f32; 3],
    pub texture_label: &'static str,
    pub texture_location: (i32, i32),
    /// socket_infos keys registered.
    pub socket_infos: Vec<&'static str>,
}

pub fn anisotropy_graph(ext: &AnisotropyExt, location: (i32, i32)) -> AnisotropyGraph {
    let (x, y) = location;
    let step = 180;
    AnisotropyGraph {
        nodes: vec![
            PlannedNode { id: "tangent", node_type: "ShaderNodeTangent", label: None, operation: None, location: (x - step, y - 200) },
            PlannedNode { id: "multiply", node_type: "ShaderNodeMath", label: Some("Anisotropy strength"), operation: Some("MULTIPLY"), location: (x - step, y + 200) },
            PlannedNode { id: "divide", node_type: "ShaderNodeMath", label: Some("Rotation conversion"), operation: Some("DIVIDE"), location: (x - step, y) },
            PlannedNode { id: "rotation", node_type: "ShaderNodeMath", label: Some("Anisotropy rotation"), operation: Some("ADD"), location: (x - step * 2, y) },
            PlannedNode { id: "arctan", node_type: "ShaderNodeMath", label: Some("ArcTan2"), operation: Some("ARCTAN2"), location: (x - step * 3, y) },
            PlannedNode { id: "separate", node_type: "ShaderNodeSeparateXYZ", label: None, operation: None, location: (x - step * 4, y) },
            PlannedNode { id: "multiply_add", node_type: "ShaderNodeVectorMath", label: None, operation: Some("MULTIPLY_ADD"), location: (x - step * 5, y) },
        ],
        links: vec![
            ("tangent", "Tangent", "anisotropy_tangent_socket", "in"),
            ("multiply", "0", "anisotropy_socket", "in"),
            ("divide", "0", "anisotropy_rotation_socket", "in"),
            ("rotation", "0", "divide", "0"),
            ("arctan", "0", "rotation", "0"),
            ("separate", "1", "arctan", "0"),
            ("separate", "0", "arctan", "1"),
            ("separate", "2", "multiply", "0"),
            ("multiply_add", "0", "separate", "0"),
            ("texture", "Color", "multiply_add", "0"),
        ],
        tangent_direction_type: "UV_MAP",
        tangent_uv_map: tangent_uv_map(ext),
        multiply_strength_default: ext.strength,
        divide_default: std::f32::consts::TAU,
        rotation_add_default: ext.rotation,
        multiply_add_scale: [2.0, 2.0, 1.0],
        multiply_add_offset: [-1.0, -1.0, 0.0],
        texture_label: "ANISOTROPY",
        texture_location: (x - step * 6, y),
        socket_infos: vec!["AnisotropyStrength", "AnisotropyRotation", "Anisotropy Texture"],
    }
}

/// Scalar (no texture) outcome: socket defaults + registrations.
#[derive(Debug, Clone, PartialEq)]
pub struct ScalarOutcome {
    pub strength_default: f32,
    pub rotation_default: f32,
    pub socket_infos: Vec<&'static str>,
}

pub fn scalar_outcome(ext: &AnisotropyExt) -> ScalarOutcome {
    ScalarOutcome {
        strength_default: ext.strength,
        rotation_default: rotation_gltf_to_blender(ext.rotation),
        socket_infos: vec!["AnisotropyStrength", "AnisotropyRotation"],
    }
}

/// Entry gate: all three Principled sockets must exist and the
/// extension must be present.
pub fn should_run(sockets_present: [bool; 3], extension_present: bool) -> bool {
    sockets_present.iter().all(|p| *p) && extension_present
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uv_map_and_graph() {
        let ext = AnisotropyExt {
            has_texture: true,
            tex_coord: Some(1),
            ..Default::default()
        };
        assert_eq!(tangent_uv_map(&ext), "UVMap.001");
        let g = anisotropy_graph(&ext, (0, 0));
        assert_eq!(g.nodes.len(), 7);
        assert_eq!(g.texture_location, (-1080, 0));
        assert_eq!(g.multiply_add_scale, [2.0, 2.0, 1.0]);
    }
}
