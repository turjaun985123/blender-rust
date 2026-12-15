//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Material helper state and factor-times-texture node chains.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/imp/material_utils.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 211;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy shader-node creation omitted (node-graph plans for factor/texture and normal-map chains modelled over plain data)";

/// Socket/channel indices: 0=R, 1=G, 2=B, 3=A via Separate Color,
/// 4 = texture alpha output directly.
pub const CHANNEL_ALPHA: u8 = 4;

#[derive(Debug, Clone, PartialEq)]
pub struct MaterialHelperState {
    pub material_idx: usize,
    pub vertex_color: Option<String>,
    pub alpha_mode: Option<String>,
    pub has_pbr: bool,
    pub settings_node: bool,
}
impl MaterialHelperState {
    pub fn is_opaque(&self) -> bool {
        matches!(self.alpha_mode.as_deref(), None | Some("OPAQUE"))
    }
}

/// One planned node in a factor/texture chain, right-to-left layout.
#[derive(Debug, Clone, PartialEq)]
pub struct PlannedNode {
    pub node_type: &'static str,
    pub label: Option<String>,
    pub location: (i32, i32),
    pub operation: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScalarChain {
    /// No socket: nothing is built.
    NoSocket,
    /// No texture: factor written straight to the socket default.
    FactorOnly { factor: f64 },
    /// [Texture] -> [Separate] -> [Multiply factor] -> socket.
    Textured { nodes: Vec<PlannedNode>, texture_location: (i32, i32),
               is_data: bool, use_alpha_socket: bool },
}

pub fn scalar_factor_and_texture(location: (i32, i32), label: &str, has_socket: bool,
                                 factor: f64, has_texture: bool, channel: u8,
                                 force_mix_node: bool) -> ScalarChain {
    if !has_socket { return ScalarChain::NoSocket; }
    if !has_texture { return ScalarChain::FactorOnly { factor }; }
    let (mut x, y) = location;
    let mut nodes = Vec::new();
    if factor != 1.0 || force_mix_node {
        nodes.push(PlannedNode { node_type: "ShaderNodeMath",
            label: Some(format!("{label} Factor")), location: (x - 140, y),
            operation: Some("MULTIPLY") });
        x -= 200;
    }
    if channel != CHANNEL_ALPHA {
        nodes.push(PlannedNode { node_type: "ShaderNodeSeparateColor",
            label: None, location: (x - 150, y - 75), operation: None });
        x -= 200;
    }
    ScalarChain::Textured { nodes, texture_location: (x, y),
                            is_data: channel < CHANNEL_ALPHA,
                            use_alpha_socket: channel == CHANNEL_ALPHA }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ColorChain {
    NoSocket,
    FactorOnly { factor_rgba: [f64; 4] },
    Textured { nodes: Vec<PlannedNode>, texture_location: (i32, i32) },
}

/// [Texture] -> [Mix RGBA multiply factor] -> socket.
pub fn color_factor_and_texture(location: (i32, i32), label: &str, has_socket: bool,
                                factor: [f64; 3], has_texture: bool,
                                force_mix_node: bool) -> ColorChain {
    if !has_socket { return ColorChain::NoSocket; }
    if !has_texture {
        return ColorChain::FactorOnly { factor_rgba: [factor[0], factor[1], factor[2], 1.0] };
    }
    let (mut x, y) = location;
    let mut nodes = Vec::new();
    if factor != [1.0, 1.0, 1.0] || force_mix_node {
        nodes.push(PlannedNode { node_type: "ShaderNodeMix",
            label: Some(format!("{label} Factor")), location: (x - 140, y),
            operation: Some("MULTIPLY") });
        x -= 200;
    }
    ColorChain::Textured { nodes, texture_location: (x, y) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NormalMapPlan {
    pub node_location: (i32, i32),
    pub uv_map: String,
    pub strength: f64,
    pub texture_location: (i32, i32),
}

/// [Texture] -> [Normal Map] -> socket. UV index comes from the texture
/// transform extension when present, else the texCoord, else 0.
pub fn normal_map(location: (i32, i32), tex_coord: Option<u32>,
                  transform_tex_coord: Option<u32>, scale: Option<f64>)
    -> NormalMapPlan {
    let uv_idx = transform_tex_coord.or(tex_coord).unwrap_or(0);
    NormalMapPlan {
        node_location: (location.0 - 150, location.1 - 40),
        uv_map: uv_map_name(uv_idx),
        strength: scale.unwrap_or(1.0),
        texture_location: (location.0 - 200, location.1),
    }
}

pub fn uv_map_name(uv_idx: u32) -> String {
    if uv_idx == 0 { "UVMap".to_string() } else { format!("UVMap.{uv_idx:03}") }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scalar_chain_layout() {
        let chain = scalar_factor_and_texture((0, 0), "Roughness", true, 0.5, true, 1, false);
        match chain {
            ScalarChain::Textured { nodes, texture_location, is_data, .. } => {
                assert_eq!(nodes.len(), 2);
                assert_eq!(nodes[0].location, (-140, 0));
                assert_eq!(nodes[1].location, (-350, -75));
                assert_eq!(texture_location, (-400, 0));
                assert!(is_data);
            }
            _ => panic!("expected textured chain"),
        }
    }
    #[test]
    fn alpha_channel_skips_separate() {
        let chain = scalar_factor_and_texture((0, 0), "Specular", true, 1.0, true, 4, false);
        match chain {
            ScalarChain::Textured { nodes, use_alpha_socket, is_data, .. } => {
                assert!(nodes.is_empty());
                assert!(use_alpha_socket);
                assert!(!is_data);
            }
            _ => panic!("expected textured chain"),
        }
    }
    #[test]
    fn normal_map_uv_override() {
        let p = normal_map((0, 0), Some(1), Some(2), None);
        assert_eq!(p.uv_map, "UVMap.002");
        assert_eq!(p.strength, 1.0);
    }
}
