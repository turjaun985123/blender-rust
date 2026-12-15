//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! TextureInfo export: kind classification, socket filtering,
//! normal scale / occlusion strength extraction, UV-map info and
//! KHR_texture_transform extension wrapping. Node-tree search is
//! supplied as resolved facts; bpy walking is the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/exp/material/texture_info.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 320;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy node-tree search omitted (filter kinds, scale/strength extraction, uvmap classification and same-size check modelled over plain data)";

pub const HOOK: &str = "gather_texture_info_hook";
pub const UDIM_HOOK: &str = "gather_udim_texture_info_hook";

/// Texture kind; DATA/NORMAL/OCCLUSION images are non-colour data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureKind {
    Default,
    Normal,
    Occlusion,
    Data,
    Other,
}

impl TextureKind {
    pub fn is_data(self) -> bool {
        matches!(self, TextureKind::Normal | TextureKind::Occlusion | TextureKind::Data)
    }
    /// Which glTF TextureInfo class the helper constructs.
    pub fn info_class(self) -> &'static str {
        match self {
            TextureKind::Normal => "MaterialNormalTextureInfoClass",
            TextureKind::Occlusion => "MaterialOcclusionTextureInfoClass",
            _ => "TextureInfo",
        }
    }
}

/// UDIM variant: kind is DATA only when explicitly requested, and
/// the info class is chosen by texture slot name.
pub fn udim_is_data(kind: TextureKind) -> bool {
    kind == TextureKind::Data
}

pub fn udim_info_class(tex_slot: &str) -> &'static str {
    match tex_slot {
        "normalTexture" | "clearcoatNormalTexture" => "MaterialNormalTextureInfoClass",
        "occlusionTexture" => "MaterialOcclusionTextureInfoClass",
        _ => "TextureInfo",
    }
}

/// Socket filter mode (`filter_type`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterType {
    All,
    Any,
    None,
}

/// `__filter_texture_info`: primary socket must lead to a texture;
/// ALL requires every socket to, ANY at least one, NONE no check.
pub fn filter_texture_info(
    primary_has_texture: bool,
    sockets_present: &[bool],
    sockets_have_texture: &[bool],
    filter: FilterType,
) -> bool {
    if !primary_has_texture {
        return false;
    }
    if sockets_present.is_empty() || !sockets_present.iter().all(|p| *p) {
        return false;
    }
    match filter {
        FilterType::All => sockets_have_texture.iter().all(|t| *t),
        FilterType::Any => sockets_have_texture.iter().any(|t| *t),
        FilterType::None => true,
    }
}

/// Normal-map entry gate: only a texture through a Normal Map node
/// counts; a bare texture warns and is dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NormalGate {
    UseColorSocket,
    WarnBareTexture,
    None,
}

pub fn normal_gate(
    primary_present: bool,
    has_normal_map_node: bool,
    has_bare_texture: bool,
) -> NormalGate {
    if !primary_present {
        return NormalGate::None;
    }
    if has_normal_map_node {
        NormalGate::UseColorSocket
    } else if has_bare_texture {
        NormalGate::WarnBareTexture
    } else {
        NormalGate::None
    }
}

pub const NORMAL_BARE_TEXTURE_WARNING: &str =
    "Texture plugged into '{}' socket without a Normal Map node is not exported as normal texture";

/// `__gather_normal_scale`: unlinked Strength socket whose default
/// differs from 1; pointer path always registered.
pub fn gather_normal_scale(
    has_normal_map: bool,
    strength_linked: bool,
    strength_default: f32,
) -> Option<f32> {
    if !has_normal_map {
        return None;
    }
    if !strength_linked && strength_default != 1.0 {
        Some(strength_default)
    } else {
        None
    }
}

pub const NORMAL_SCALE_POINTER: &str = "/materials/XXX/YYY/scale";

/// `__gather_occlusion_strength`: MixRGB(MIX) mixing with pure
/// white; factor is strength, or 1-factor when inputs reversed.
pub fn gather_occlusion_strength(
    is_mix_node: bool,
    blend_is_mix: bool,
    factor: Option<f32>,
    color_a: Option<[f32; 3]>,
    color_b: Option<[f32; 3]>,
) -> (Option<f32>, bool) {
    let mut strength = None;
    let mut reverse = false;
    if is_mix_node && blend_is_mix {
        if let Some(fac) = factor {
            if color_a == Some([1.0, 1.0, 1.0]) && color_b.is_none() {
                strength = Some(fac);
            }
            if color_a.is_none() && color_b == Some([1.0, 1.0, 1.0]) {
                strength = Some(1.0 - fac);
                reverse = true;
            }
        }
    }
    (strength, reverse)
}

pub const OCCLUSION_STRENGTH_POINTER: &str = "/materials/XXX/occlusionTexture/strength";

/// UV-map info classification from the node feeding the texture
/// (after skipping manual UV wrapping and an optional Mapping node).
#[derive(Debug, Clone, PartialEq)]
pub enum UvMapInfo {
    Fixed(String),
    Attribute(String),
    Render,
}

pub fn classify_uvmap(
    node_type: Option<&str>,
    uv_map_name: Option<&str>,
    attribute_type: Option<&str>,
    attribute_name: Option<&str>,
) -> UvMapInfo {
    match node_type {
        Some("UVMAP") => match uv_map_name {
            Some(name) if !name.is_empty() => UvMapInfo::Fixed(name.to_string()),
            _ => UvMapInfo::Render,
        },
        Some("ATTRIBUTE") => match (attribute_type, attribute_name) {
            (Some("GEOMETRY"), Some(name)) if !name.is_empty() => {
                UvMapInfo::Attribute(name.to_string())
            }
            _ => UvMapInfo::Render,
        },
        _ => UvMapInfo::Render,
    }
}

/// `__gather_extensions`: texture transform becomes the
/// KHR_texture_transform extension, or nothing.
pub fn texture_transform_extension(has_transform: bool) -> Option<&'static str> {
    if has_transform {
        Some("KHR_texture_transform")
    } else {
        None
    }
}

/// Helper outcome when the gathered texture index is missing: no
/// info, uvmap info kept only for UDIM.
pub fn missing_index_outcome(has_udim: bool) -> (bool, bool) {
    // (keep_uvmap_info, keep_udim_info)
    (has_udim, has_udim)
}

/// `check_same_size_images`: all sockets lead to images of one size.
pub fn check_same_size_images(sizes: &[Option<(u32, u32)>]) -> bool {
    if sizes.is_empty() || sizes.iter().any(|s| s.is_none()) {
        return false;
    }
    let first = sizes[0];
    sizes.iter().all(|s| *s == first)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_and_kinds() {
        assert!(filter_texture_info(true, &[true, true], &[true, false], FilterType::Any));
        assert!(!filter_texture_info(true, &[true, true], &[true, false], FilterType::All));
        assert!(TextureKind::Normal.is_data());
        assert!(!TextureKind::Default.is_data());
        assert_eq!(udim_info_class("occlusionTexture"), "MaterialOcclusionTextureInfoClass");
    }

    #[test]
    fn strength_and_scale() {
        assert_eq!(
            gather_occlusion_strength(true, true, Some(0.25), None, Some([1.0, 1.0, 1.0])),
            (Some(0.75), true)
        );
        assert_eq!(gather_normal_scale(true, false, 1.0), None);
        assert_eq!(gather_normal_scale(true, false, 0.5), Some(0.5));
        assert!(check_same_size_images(&[Some((64, 64)), Some((64, 64))]));
        assert!(!check_same_size_images(&[Some((64, 64)), None]));
    }
}
