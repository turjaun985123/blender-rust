//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! pbrMetallicRoughness export: socket fallback chains, factor
//! gathering with default-omission, texture socket selection and
//! KHR_animation_pointer path registration. Resolved socket facts
//! are inputs; bpy node-tree walking is the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/exp/material/pbr_metallic_roughness.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 275;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy socket resolution omitted (fallback chains, factor clamping/omission, texture-input selection and pointer registration modelled over plain data)";

pub const HOOK: &str = "gather_material_pbr_metallic_roughness_hook";

/// Socket-name fallback chains, in probe order.
pub const BASE_COLOR_FACTOR_SOCKETS: &[&str] = &["Base Color", "BaseColor"];
pub const BASE_COLOR_FACTOR_GLTF_SOCKET: &str = "BaseColorFactor";
pub const BASE_COLOR_TEXTURE_GLTF_SOCKET: &str = "BaseColor";
pub const METALLIC_GLTF_SOCKET: &str = "MetallicFactor";
pub const ROUGHNESS_GLTF_SOCKET: &str = "RoughnessFactor";
pub const METALLIC_ROUGHNESS_GLTF_SOCKET: &str = "MetallicRoughness";

/// First present socket name from a fallback chain.
pub fn first_present<'a>(chain: &[&'a str], present: &[&str]) -> Option<&'a str> {
    chain.iter().copied().find(|name| present.contains(name))
}

/// Vertex-colour / alpha usage info (`vc_info` in the original).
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

/// Resolved base-colour inputs.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BaseColorInputs {
    pub rgb: Option<[f32; 3]>,
    pub rgb_path: Option<String>,
    pub alpha: Option<f32>,
    pub alpha_path: Option<String>,
    pub color_attrib: Option<String>,
    pub color_attrib_type: Option<String>,
    pub alpha_attrib: Option<String>,
    pub alpha_attrib_type: Option<String>,
    pub alpha_mode: Option<String>,
}

/// One KHR_animation_pointer registration.
#[derive(Debug, Clone, PartialEq)]
pub struct PointerRegistration {
    pub socket_path: String,
    pub length: usize,
    pub pointer: &'static str,
    pub additional_path: Option<String>,
}

/// `__gather_base_color_factor`: clamp RGB to [0,1] (Blender colours
/// may exceed it), default white/opaque, omit [1,1,1,1].
pub fn gather_base_color_factor(
    input: &BaseColorInputs,
) -> (Option<[f32; 4]>, VcInfo, Vec<PointerRegistration>) {
    let mut vc = VcInfo {
        color: input.color_attrib.clone(),
        alpha: input.alpha_attrib.clone(),
        color_type: input.color_attrib_type.clone(),
        alpha_type: input.alpha_attrib_type.clone(),
        ..Default::default()
    };
    if let Some(mode) = &input.alpha_mode {
        vc.alpha_mode = mode.clone();
    }
    let mut regs = Vec::new();
    if let Some(p) = &input.rgb_path {
        regs.push(PointerRegistration {
            socket_path: p.clone(),
            length: 3,
            pointer: "/materials/XXX/pbrMetallicRoughness/baseColorFactor",
            additional_path: input.alpha_path.clone(),
        });
    }
    if let Some(p) = &input.alpha_path {
        regs.push(PointerRegistration {
            socket_path: p.clone(),
            length: 1,
            pointer: "/materials/XXX/pbrMetallicRoughness/baseColorFactor",
            additional_path: input.rgb_path.clone(),
        });
    }
    let rgb = input.rgb.unwrap_or([1.0, 1.0, 1.0]);
    let rgb = [
        rgb[0].clamp(0.0, 1.0),
        rgb[1].clamp(0.0, 1.0),
        rgb[2].clamp(0.0, 1.0),
    ];
    let rgba = [rgb[0], rgb[1], rgb[2], input.alpha.unwrap_or(1.0)];
    if rgba == [1.0, 1.0, 1.0, 1.0] {
        (None, vc, regs)
    } else {
        (Some(rgba), vc, regs)
    }
}

/// Scalar factor gathering (metallic/roughness): absent socket or
/// factor exactly 1 (the glTF default) yields `None`.
pub fn gather_scalar_factor(
    socket_present: bool,
    factor: Option<f32>,
    path: Option<String>,
    pointer: &'static str,
) -> (Option<f32>, Option<PointerRegistration>) {
    if !socket_present {
        return (None, None);
    }
    let reg = path.map(|p| PointerRegistration {
        socket_path: p,
        length: 1,
        pointer,
        additional_path: None,
    });
    match factor {
        Some(f) if f != 1.0 => (Some(f), reg),
        _ => (None, reg),
    }
}

pub const METALLIC_POINTER: &str = "/materials/XXX/pbrMetallicRoughness/metallicFactor";
pub const ROUGHNESS_POINTER: &str = "/materials/XXX/pbrMetallicRoughness/roughnessFactor";

/// Which sockets feed the metallic-roughness texture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MrTextureInputs {
    None,
    RoughnessOnly,
    MetallicOnly,
    MetallicAndRoughness,
    /// glTF material node socket, used for both channels.
    GltfNodeShared,
}

/// `__gather_metallic_roughness_texture` input selection.
pub fn mr_texture_inputs(
    has_metal_image: bool,
    has_rough_image: bool,
    gltf_node_has_image: bool,
) -> MrTextureInputs {
    match (has_metal_image, has_rough_image) {
        (false, false) => {
            if gltf_node_has_image {
                MrTextureInputs::GltfNodeShared
            } else {
                MrTextureInputs::None
            }
        }
        (false, true) => MrTextureInputs::RoughnessOnly,
        (true, false) => MrTextureInputs::MetallicOnly,
        (true, true) => MrTextureInputs::MetallicAndRoughness,
    }
}

/// Base-colour texture inputs: sockets (of base colour, alpha) that
/// lead to an image node; empty means no texture.
pub fn base_color_texture_inputs(
    base_has_image: bool,
    alpha_has_image: bool,
) -> Vec<&'static str> {
    let mut v = Vec::new();
    if base_has_image {
        v.push("base_color");
    }
    if alpha_has_image {
        v.push("alpha");
    }
    v
}

/// Texture-transform pointer rewrite for a PBR texture slot.
pub fn texture_transform_pointer(path: &str, slot: &str) -> String {
    path.replace("YYY", &format!("pbrMetallicRoughness/{slot}/extensions"))
}

/// `get_default_pbr_for_emissive_node`: black base colour so an
/// emissive-only material does not also diffuse.
#[derive(Debug, Clone, PartialEq)]
pub struct PbrMetallicRoughness {
    pub base_color_factor: Option<[f32; 4]>,
    pub metallic_factor: Option<f32>,
    pub roughness_factor: Option<f32>,
    pub has_base_color_texture: bool,
    pub has_metallic_roughness_texture: bool,
}

pub fn default_pbr_for_emissive_node() -> PbrMetallicRoughness {
    PbrMetallicRoughness {
        base_color_factor: Some([0.0, 0.0, 0.0, 1.0]),
        metallic_factor: None,
        roughness_factor: None,
        has_base_color_texture: false,
        has_metallic_roughness_texture: false,
    }
}

/// `__filter_pbr_material` / `__gather_extensions` / `__gather_extras`
/// are constant in the original.
pub fn filter_pbr_material() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_and_omit() {
        let input = BaseColorInputs {
            rgb: Some([2.0, 0.5, -1.0]),
            ..Default::default()
        };
        let (f, _, _) = gather_base_color_factor(&input);
        assert_eq!(f, Some([1.0, 0.5, 0.0, 1.0]));
        let (f, _, _) = gather_base_color_factor(&BaseColorInputs::default());
        assert!(f.is_none());
    }

    #[test]
    fn mr_selection() {
        assert_eq!(mr_texture_inputs(false, false, true), MrTextureInputs::GltfNodeShared);
        assert_eq!(mr_texture_inputs(true, false, false), MrTextureInputs::MetallicOnly);
        assert_eq!(gather_scalar_factor(true, Some(1.0), None, METALLIC_POINTER).0, None);
    }
}
