//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! KHR_animation_pointer import: pointer-to-Blender-path mapping
//! table (cameras, lights, materials, extensions, texture
//! transforms, extras), value conversions and action/slot target
//! selection. bpy action/fcurve mutation is the named omission;
//! the complete mapping is extracted as data below.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/imp/animation_pointer.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 832;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy action/fcurve mutation omitted (full pointer mapping table, conversions and target selection modelled over plain data)";

pub const HOOK_BEFORE: &str = "gather_import_animation_pointer_channel_before_hook";
pub const HOOK_AFTER: &str = "gather_import_animation_pointer_channel_after_hook";

/// Where a pointer channel lands in Blender.
#[derive(Debug, Clone, PartialEq)]
pub enum PointerTarget {
    /// Direct data path on the asset (camera/light property).
    DirectPath { path: &'static str, group: &'static str, components: usize },
    /// Socket default_value, by socket_infos key.
    Socket { socket_info_key: &'static str, group: &'static str, components: usize },
    /// Mapping-node input (texture transform): 1=Location,
    /// 2=Rotation, 3=Scale.
    MappingInput { texture_slot: String, socket_info_key: &'static str, input_index: usize, components: usize },
    /// Custom property extras: `["name"]` or pose-bone variant.
    Extras { property: String },
    /// Camera yfov -> lens conversion.
    CameraLens,
    /// Orthographic xmag/ymag -> ortho_scale (max * 2).
    CameraOrthoScale,
    /// Light spot cone angles -> spot_size / spot_blend.
    SpotOuter,
    SpotInner,
    Unsupported,
}

/// Material extension socket mappings:
/// (extension, property, socket_infos key, components).
pub const MATERIAL_EXTENSION_SOCKETS: &[(&str, &str, &str, usize)] = &[
    ("KHR_materials_emissive_strength", "emissiveStrength", "Emission Strength", 1),
    ("KHR_materials_volume", "thicknessFactor", "Thickness", 1),
    ("KHR_materials_volume", "attenuationDistance", "Volume Density", 1),
    ("KHR_materials_volume", "attenuationColor", "Volume Color", 3),
    ("KHR_materials_ior", "ior", "IOR", 1),
    ("KHR_materials_transmission", "transmissionFactor", "Transmission Weight", 1),
    ("KHR_materials_clearcoat", "clearcoatFactor", "Coat Weight", 1),
    ("KHR_materials_clearcoat", "clearcoatRoughnessFactor", "Coat Roughness", 1),
    ("KHR_materials_sheen", "sheenColorFactor", "Sheen Color", 3),
    ("KHR_materials_sheen", "sheenRoughnessFactor", "Sheen Roughness", 1),
    ("KHR_materials_specular", "specularFactor", "Specular IOR Level", 1),
    ("KHR_materials_specular", "specularColorFactor", "Specular Tint", 3),
    ("KHR_materials_anisotropy", "anisotropyStrength", "AnisotropyStrength", 1),
    ("KHR_materials_anisotropy", "anisotropyRotation", "AnisotropyRotation", 1),
    ("KHR_materials_dispersion", "dispersion", "Dispersion", 1),
    ("KHR_materials_iridescence", "iridescenceFactor", "Iridescence Factor", 1),
    ("KHR_materials_iridescence", "iridescenceIor", "Iridescence IOR", 1),
    ("KHR_materials_iridescence", "iridescenceThicknessMinimum", "Iridescence Thickness Minimum", 1),
    ("KHR_materials_iridescence", "iridescenceThicknessMaximum", "Iridescence Thickness Maximum", 1),
];

/// Texture-transform slot -> socket_infos key.
pub const TEXTURE_TRANSFORM_SOCKETS: &[(&str, &str)] = &[
    ("baseColorTexture", "Base Color Texture"),
    ("emissiveTexture", "Emission Texture"),
    ("normalTexture", "Normal Texture"),
    ("occlusionTexture", "Occlusion Texture"),
    ("metallicRoughnessTexture", "Metallic Roughness Texture"),
    ("specularTexture", "Specular IOR Level Texture"),
    ("specularColorTexture", "Specular Tint Texture"),
    ("sheenColorTexture", "Sheen Color Texture"),
    ("sheenRoughnessTexture", "Sheen Roughness Texture"),
    ("clearcoatTexture", "Coat Weight Texture"),
    ("clearcoatRoughnessTexture", "Coat Roughness Texture"),
    ("clearcoatNormalTexture", "Coat Normal Texture"),
    ("thicknessTexture", "Thickness Texture"),
    ("transmissionTexture", "Transmission Texture"),
    ("iridescenceTexture", "Iridescence Texture"),
    ("iridescenceThicknessTexture", "Iridescence Thickness Texture"),
    ("anisotropyTexture", "Anisotropy Texture"),
];

fn socket(key: &'static str, components: usize) -> PointerTarget {
    PointerTarget::Socket {
        socket_info_key: key,
        group: "Material",
        components,
    }
}

/// Resolve a KHR_animation_pointer string to its Blender target.
/// `is_unlit` switches baseColorFactor to the unlit rgb socket.
pub fn resolve_pointer(pointer: &str, is_unlit: bool) -> PointerTarget {
    let tab: Vec<&str> = pointer.split('/').collect();
    let len = tab.len();
    let get = |i: usize| tab.get(i).copied().unwrap_or("");

    // Cameras.
    if len == 5 && get(1) == "cameras" && get(3) == "perspective" {
        return match get(4) {
            "znear" => PointerTarget::DirectPath { path: "clip_start", group: "Camera", components: 1 },
            "zfar" => PointerTarget::DirectPath { path: "clip_end", group: "Camera", components: 1 },
            "yfov" => PointerTarget::CameraLens,
            _ => PointerTarget::Unsupported,
        };
    }
    if len == 5 && get(1) == "cameras" && get(3) == "orthographic"
        && matches!(get(4), "ymag" | "xmag")
    {
        return PointerTarget::CameraOrthoScale;
    }

    // Lights (KHR_lights_punctual).
    if len == 6 && get(1) == "extensions" && get(2) == "KHR_lights_punctual"
        && get(3) == "lights"
    {
        return match get(5) {
            "color" => PointerTarget::DirectPath { path: "color", group: "Light", components: 3 },
            "intensity" => PointerTarget::DirectPath { path: "energy", group: "Light", components: 1 },
            // range has no Blender path in the original.
            "spot.outerConeAngle" => PointerTarget::SpotOuter,
            "spot.innerConeAngle" => PointerTarget::SpotInner,
            _ => PointerTarget::Unsupported,
        };
    }

    // Materials: top-level.
    if len == 4 && get(1) == "materials" {
        return match get(3) {
            "emissiveFactor" => socket("Emission Color", 3),
            "alphaCutoff" => socket("AlphaCutoff", 1),
            _ => PointerTarget::Unsupported,
        };
    }
    if len == 5 && get(1) == "materials" && get(3) == "normalTexture" && get(4) == "scale" {
        return socket("Normal", 1);
    }
    if len == 5 && get(1) == "materials" && get(3) == "occlusionTexture" && get(4) == "strength" {
        return socket("Occlusion", 1);
    }
    if len == 5 && get(1) == "materials" && get(3) == "pbrMetallicRoughness" {
        return match get(4) {
            // RGB only; alpha gets its own fcurve afterwards.
            "baseColorFactor" => {
                if is_unlit {
                    socket("rgb_socket", 3)
                } else {
                    socket("Base Color", 3)
                }
            }
            "roughnessFactor" => socket("Roughness", 1),
            "metallicFactor" => socket("Metallic", 1),
            _ => PointerTarget::Unsupported,
        };
    }

    // Texture transform: .../<slot>/extensions/KHR_texture_transform/<prop>
    if len >= 7 && get(1) == "materials"
        && tab[len - 3] == "extensions"
        && tab[len - 2] == "KHR_texture_transform"
        && matches!(tab[len - 1], "scale" | "offset" | "rotation")
    {
        let slot = tab[len - 4];
        if let Some((_, key)) = TEXTURE_TRANSFORM_SOCKETS.iter().find(|(s, _)| *s == slot) {
            let (input_index, components) = match tab[len - 1] {
                "offset" => (1, 2),
                "rotation" => (2, 2),
                _ => (3, 2),
            };
            return PointerTarget::MappingInput {
                texture_slot: slot.to_string(),
                socket_info_key: key,
                input_index,
                components,
            };
        }
        return PointerTarget::Unsupported;
    }

    // Clearcoat normal scale is one level deeper.
    if len == 7 && get(1) == "materials" && get(3) == "extensions"
        && get(4) == "KHR_materials_clearcoat"
        && get(5) == "clearcoatNormalTexture" && get(6) == "scale"
    {
        return socket("Coat Normal", 1);
    }

    // Material extensions.
    if len == 6 && get(1) == "materials" && get(3) == "extensions" {
        for (ext, prop, key, components) in MATERIAL_EXTENSION_SOCKETS {
            if get(4) == *ext && get(5) == *prop {
                return socket(key, *components);
            }
        }
        return PointerTarget::Unsupported;
    }

    // Extras custom properties.
    if len == 5 && matches!(get(1), "nodes" | "meshes" | "materials" | "cameras")
        && get(3) == "extras"
    {
        return PointerTarget::Extras { property: get(4).to_string() };
    }
    if len == 7 && get(2) == "KHR_lights_punctual" && get(3) == "lights" && get(5) == "extras" {
        return PointerTarget::Extras { property: get(6).to_string() };
    }

    PointerTarget::Unsupported
}

/// Extras data path, with pose-bone variant for bone nodes.
pub fn extras_path(property: &str, bone_name: Option<&str>) -> String {
    match bone_name {
        Some(bone) => format!("pose.bones[\"{bone}\"][\"{property}\"]"),
        None => format!("[\"{property}\"]"),
    }
}

/// Base-colour alpha companion fcurve socket key.
pub fn base_color_alpha_socket(is_unlit: bool, has_alpha_socket: bool) -> Option<&'static str> {
    if !is_unlit {
        Some("Base Color Alpha")
    } else if has_alpha_socket {
        Some("alpha_socket")
    } else {
        None
    }
}

/// Ortho scale from xmag/ymag pair.
pub fn ortho_scale(xmag: f32, ymag: f32) -> f32 {
    xmag.max(ymag) * 2.0
}

/// Spot blend from inner/outer cone angles:
/// blend = 1 - inner/outer.
pub fn spot_blend(inner: f32, outer: f32) -> f32 {
    if outer == 0.0 {
        0.0
    } else {
        1.0 - inner / outer
    }
}

/// Asset-type to action target id type (`do_channel` pre-map and
/// `get_or_create_action_and_slot`).
pub fn target_id_type(asset_type: &str, extras_target: Option<&str>) -> String {
    match asset_type {
        "MATERIAL" | "MATERIAL_PBR" => "NODETREE".to_string(),
        "EXTRAS" => extras_target.unwrap_or("OBJECT").to_string(),
        other => other.to_string(),
    }
}

/// Which animations table an asset type reads channels from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimTable {
    /// asset['animations'] dict (LIGHT / TEX_TRANSFORM / EXT)
    DictAnimations,
    /// asset['gltf_tmp_data_animations'] (EXTRAS)
    TmpDataAnimations,
    /// asset.animations attribute
    AttributeAnimations,
}

pub fn anim_table(asset_type: &str) -> AnimTable {
    match asset_type {
        "LIGHT" | "TEX_TRANSFORM" | "EXT" => AnimTable::DictAnimations,
        "EXTRAS" => AnimTable::TmpDataAnimations,
        _ => AnimTable::AttributeAnimations,
    }
}

/// CUBICSPLINE value extraction, as in node animation.
pub fn spline_values<T: Clone>(values: &[T], interpolation: Option<&str>) -> Vec<T> {
    if interpolation == Some("CUBICSPLINE") {
        values.iter().skip(1).step_by(3).cloned().collect()
    } else {
        values.to_vec()
    }
}

pub fn unsupported_warning(pointer: &str) -> String {
    format!("Unsupported animation target: {pointer}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointer_resolution() {
        assert_eq!(
            resolve_pointer("/cameras/0/perspective/znear", false),
            PointerTarget::DirectPath { path: "clip_start", group: "Camera", components: 1 }
        );
        assert_eq!(resolve_pointer("/cameras/0/perspective/yfov", false), PointerTarget::CameraLens);
        assert_eq!(
            resolve_pointer("/materials/0/pbrMetallicRoughness/baseColorFactor", false),
            socket("Base Color", 3)
        );
        assert_eq!(
            resolve_pointer(
                "/materials/0/extensions/KHR_materials_iridescence/iridescenceFactor",
                false
            ),
            socket("Iridescence Factor", 1)
        );
        match resolve_pointer(
            "/materials/0/pbrMetallicRoughness/baseColorTexture/extensions/KHR_texture_transform/offset",
            false,
        ) {
            PointerTarget::MappingInput { input_index, components, .. } => {
                assert_eq!((input_index, components), (1, 2));
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(
            resolve_pointer("/nodes/2/extras/myProp", false),
            PointerTarget::Extras { property: "myProp".into() }
        );
        assert_eq!(resolve_pointer("/scenes/0/name", false), PointerTarget::Unsupported);
    }

    #[test]
    fn conversions() {
        assert_eq!(ortho_scale(2.0, 3.0), 6.0);
        assert!((spot_blend(0.5, 1.0) - 0.5).abs() < 1e-6);
        assert_eq!(target_id_type("MATERIAL", None), "NODETREE");
        assert_eq!(anim_table("EXTRAS"), AnimTable::TmpDataAnimations);
    }
}
