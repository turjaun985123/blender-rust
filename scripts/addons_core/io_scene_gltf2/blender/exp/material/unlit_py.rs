//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! KHR_materials_unlit export helpers: detecting the mix-with-
//! transparent alpha hookup and the lightpath trick, and gathering
//! the unlit base-colour factor/texture decision.
//! Node graphs are modelled as plain node records; walking a real
//! bpy node tree is the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/exp/material/unlit.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 139;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy node-tree walking omitted (detection patterns and factor/texture decisions modelled over plain node records)";

/// One shader node as seen from a socket.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PrevNode {
    pub node_type: Option<String>,
    /// Node type feeding input 0, 1, 2 (None = unlinked/default).
    pub input_node_types: [Option<String>; 3],
    /// Socket identifier feeding input 0 (e.g. "Is Camera Ray").
    pub input0_socket_id: Option<String>,
}

/// Result of `detect_mix_alpha`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MixAlpha {
    pub alpha_input: usize, // always 0 (Mix factor)
    pub next_input: usize,  // always 2 (second shader)
}

/// Detect MixShader(factor=alpha, shader1=Transparent, shader2=next).
pub fn detect_mix_alpha(prev: &PrevNode) -> Option<MixAlpha> {
    if prev.node_type.as_deref() != Some("MIX_SHADER") {
        return None;
    }
    if prev.input_node_types[1].as_deref() != Some("BSDF_TRANSPARENT") {
        return None;
    }
    Some(MixAlpha { alpha_input: 0, next_input: 2 })
}

/// Result of `detect_lightpath_trick`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LightpathTrick {
    pub next_input: usize,
    /// Step into the Emission node's input 0 for the colour socket.
    pub through_emission: bool,
}

/// Detect MixShader(factor=LightPath "Is Camera Ray", _, [Emission]).
pub fn detect_lightpath_trick(prev: &PrevNode) -> Option<LightpathTrick> {
    if prev.node_type.as_deref() != Some("MIX_SHADER") {
        return None;
    }
    if prev.input_node_types[0].as_deref() != Some("LIGHT_PATH") {
        return None;
    }
    if prev.input0_socket_id.as_deref() != Some("Is Camera Ray") {
        return None;
    }
    Some(LightpathTrick {
        next_input: 2,
        through_emission: prev.input_node_types[2].as_deref() == Some("EMISSION"),
    })
}

/// Vertex-colour usage gathered alongside the factor.
#[derive(Debug, Clone, PartialEq)]
pub struct VcInfo {
    pub color: Option<String>,
    pub alpha: Option<String>,
    pub color_type: Option<String>,
    pub alpha_type: Option<String>,
    pub alpha_mode: String,
}

impl Default for VcInfo {
    fn default() -> Self {
        VcInfo {
            color: None,
            alpha: None,
            color_type: None,
            alpha_type: None,
            alpha_mode: "OPAQUE".into(),
        }
    }
}

/// Colour/alpha facts resolved from the rgb/alpha sockets upstream.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UnlitColorInfo {
    pub rgb_factor: Option<[f32; 3]>,
    pub rgb_path: Option<String>,
    pub color_attrib: Option<String>,
    pub color_attrib_type: Option<String>,
    pub alpha_factor: Option<f32>,
    pub alpha_path: Option<String>,
    pub alpha_attrib: Option<String>,
    pub alpha_attrib_type: Option<String>,
    pub alpha_mode: Option<String>,
    pub has_rgb_socket: bool,
    pub has_alpha_socket: bool,
}

/// Pointer path recorded for the base-colour factor registration.
pub const BASE_COLOR_FACTOR_POINTER: &str =
    "/materials/XXX/pbrMetallicRoughness/baseColorFactor";

/// `gather_base_color_factor`: defaults white/opaque, omits the
/// factor when exactly [1,1,1,1]. Third return is the
/// KHR_animation_pointer registration (socket path, length 3,
/// additional alpha path).
pub fn gather_base_color_factor(
    info: &UnlitColorInfo,
) -> (Option<[f32; 4]>, VcInfo, Option<(String, usize, Option<String>)>) {
    let mut vc = VcInfo::default();
    let (mut rgb, mut alpha, mut path, mut path_alpha) = (None, None, None, None);
    if info.has_rgb_socket {
        vc.color = info.color_attrib.clone();
        vc.color_type = info.color_attrib_type.clone();
        rgb = info.rgb_factor;
        path = info.rgb_path.clone();
    }
    if info.has_alpha_socket {
        alpha = info.alpha_factor;
        path_alpha = info.alpha_path.clone();
        vc.alpha = info.alpha_attrib.clone();
        vc.alpha_type = info.alpha_attrib_type.clone();
        if let Some(mode) = &info.alpha_mode {
            vc.alpha_mode = mode.clone();
        }
    }
    let registration = path.map(|p| (p, 3usize, path_alpha));
    let rgb = rgb.unwrap_or([1.0, 1.0, 1.0]);
    let rgba = [rgb[0], rgb[1], rgb[2], alpha.unwrap_or(1.0)];
    if rgba == [1.0, 1.0, 1.0, 1.0] {
        (None, vc, registration)
    } else {
        (Some(rgba), vc, registration)
    }
}

/// `gather_base_color_texture` socket order: existing sockets in
/// (rgb, alpha) order, first is primary. Separate RGB/alpha
/// textures are not combined (original's documented limitation).
pub fn texture_socket_order(has_rgb: bool, has_alpha: bool) -> Vec<&'static str> {
    let mut v = Vec::new();
    if has_rgb {
        v.push("rgb_socket");
    }
    if has_alpha {
        v.push("alpha_socket");
    }
    v
}

/// Texture-transform pointer path rewrite for unlit textures.
pub fn base_color_texture_transform_path(path: &str) -> String {
    path.replace("YYY", "pbrMetallicRoughness/baseColorTexture/extensions")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mix_alpha_and_lightpath() {
        let mut p = PrevNode {
            node_type: Some("MIX_SHADER".into()),
            ..Default::default()
        };
        p.input_node_types[1] = Some("BSDF_TRANSPARENT".into());
        assert!(detect_mix_alpha(&p).is_some());
        p.input_node_types[0] = Some("LIGHT_PATH".into());
        p.input0_socket_id = Some("Is Camera Ray".into());
        p.input_node_types[2] = Some("EMISSION".into());
        assert!(detect_lightpath_trick(&p).unwrap().through_emission);
    }

    #[test]
    fn white_factor_omitted() {
        let (f, vc, _) = gather_base_color_factor(&UnlitColorInfo::default());
        assert!(f.is_none());
        assert_eq!(vc.alpha_mode, "OPAQUE");
    }
}
