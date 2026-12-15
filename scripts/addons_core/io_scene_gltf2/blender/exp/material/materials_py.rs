//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Material export orchestration: inline-vs-original material
//! choice, socket routing, alpha/double-sided/emissive decisions,
//! extension gathering order, ORM sharing gate, unlit path, and
//! final texCoord index assignment. bpy node trees are supplied
//! as plain facts; that access is the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/exp/material/materials.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1021;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy material/node-tree access omitted (inline choice, socket routing, material decisions, extension order and texCoord assignment modelled over plain data)";

pub const HOOK: &str = "gather_material_hook";

/// Which material representation is used for gathering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsedMaterial {
    Original,
    Inline,
}

/// `__can_use_inline` negated: animation-pointer with animated
/// node tree, presence of the glTF material node, or unused-
/// texture collection all force the original material.
pub fn used_material(
    export_anim_pointer: bool,
    node_tree_has_animation: bool,
    has_gltf_material_node: bool,
    unused_textures: bool,
) -> UsedMaterial {
    if export_anim_pointer && node_tree_has_animation {
        return UsedMaterial::Original;
    }
    if has_gltf_material_node {
        return UsedMaterial::Original;
    }
    if unused_textures {
        return UsedMaterial::Original;
    }
    UsedMaterial::Inline
}

/// Socket routing (`get_socket`): which node class + socket name a
/// logical name resolves to. Emissive prefers a dedicated Emission
/// node over the Principled Emission Color socket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SocketRoute {
    pub node_class: &'static str,
    pub socket_name: &'static str,
}

pub fn socket_route(name: &str, volume: bool, has_emission_node: bool) -> SocketRoute {
    match name {
        "Emissive" if has_emission_node => SocketRoute {
            node_class: "ShaderNodeEmission",
            socket_name: "Color",
        },
        "Emissive" => SocketRoute {
            node_class: "ShaderNodeBsdfPrincipled",
            socket_name: "Emission Color",
        },
        "Background" => SocketRoute {
            node_class: "ShaderNodeBackground",
            socket_name: "Color",
        },
        _ if volume => SocketRoute {
            node_class: "ShaderNodeVolumeAbsorption",
            socket_name: leak_name(name),
        },
        _ => SocketRoute {
            node_class: "ShaderNodeBsdfPrincipled",
            socket_name: leak_name(name),
        },
    }
}

/// Logical socket names are a closed set in callers; map the known
/// ones to statics, anything else to a placeholder the caller
/// replaces with its own name (kept allocation-free).
fn leak_name(name: &str) -> &'static str {
    match name {
        "Base Color" => "Base Color",
        "Alpha" => "Alpha",
        "Metallic" => "Metallic",
        "Roughness" => "Roughness",
        "Normal" => "Normal",
        "Occlusion" => "Occlusion",
        _ => "<socket>",
    }
}

/// Node collection rules (`__get_all_nodes_recursive`): muted
/// nodes skipped, groups recursed except the old glTF group,
/// glTF material node detected by group-name prefix.
pub fn should_recurse_group(
    node_type: &str,
    muted: bool,
    has_node_tree: bool,
    group_name: &str,
    old_group_name: &str,
) -> bool {
    node_type == "GROUP" && has_node_tree && !muted && group_name != old_group_name
}

pub fn is_gltf_material_group(group_name: &str, gltf_names_lower: &[&str]) -> bool {
    let lower = group_name.to_lowercase();
    gltf_names_lower.iter().any(|n| lower.starts_with(n))
}

/// Linked-to-active-output check is skipped for inline materials
/// (inline keeps only linked nodes by construction).
pub fn linked_check_needed(used: UsedMaterial) -> bool {
    used == UsedMaterial::Original
}

/// Shadeless detection order: Background socket first; then
/// lightpath trick, else mix-alpha then lightpath; finally the
/// socket (or its source) must be RGBA.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shadeless {
    Background,
    Unlit { has_alpha_socket: bool },
    None,
}

pub fn detect_shadeless(
    has_background_socket: bool,
    has_active_output: bool,
    lightpath_first: bool,
    mix_alpha: bool,
    lightpath_second: bool,
    socket_is_rgba: bool,
    source_is_rgba: bool,
) -> Shadeless {
    if has_background_socket {
        return Shadeless::Background;
    }
    if !has_active_output {
        return Shadeless::None;
    }
    let has_alpha = if lightpath_first {
        false
    } else {
        let _ = lightpath_second;
        mix_alpha
    };
    if socket_is_rgba || source_is_rgba {
        Shadeless::Unlit { has_alpha_socket: has_alpha }
    } else {
        Shadeless::None
    }
}

/// Material export mode gate (`__filter_material` + VIEWPORT).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialMode {
    None,
    Viewport,
    Export,
}

pub fn material_mode(gltf_materials: Option<&str>) -> MaterialMode {
    match gltf_materials {
        None => MaterialMode::None,
        Some("VIEWPORT") => MaterialMode::Viewport,
        Some(_) => MaterialMode::Export,
    }
}

/// Alpha cutoff: MASK only, 0.5 omitted as the glTF default.
pub fn gather_alpha_cutoff(alpha_mode: Option<&str>, cutoff: Option<f32>) -> Option<f32> {
    if alpha_mode == Some("MASK") {
        match cutoff {
            Some(c) if c != 0.5 => Some(c),
            _ => None,
        }
    } else {
        None
    }
}

/// Alpha mode: OPAQUE omitted.
pub fn gather_alpha_mode(alpha_mode: Option<&str>) -> Option<&str> {
    match alpha_mode {
        Some("OPAQUE") | None => None,
        other => other,
    }
}

/// Double-sided: volume extension forces false; no backface
/// culling means true; otherwise omitted (glTF default false).
pub fn gather_double_sided(has_volume_extension: bool, use_backface_culling: bool) -> Option<bool> {
    if has_volume_extension {
        Some(false)
    } else if !use_backface_culling {
        Some(true)
    } else {
        None
    }
}

/// Emissive factor above 1 is normalised, max becomes the
/// emissive-strength extension value.
pub fn normalize_emissive(factor: Option<[f32; 3]>) -> (Option<[f32; 3]>, Option<f32>) {
    match factor {
        Some(f) if f.iter().any(|c| *c > 1.0) => {
            let strength = f.iter().copied().fold(f32::MIN, f32::max);
            (
                Some([f[0] / strength, f[1] / strength, f[2] / strength]),
                Some(strength),
            )
        }
        other => (other, None),
    }
}

/// Extension gathering order; IOR last because it is exported only
/// when other extensions are present, dispersion before it.
pub const EXTENSION_ORDER: &[&str] = &[
    "KHR_materials_clearcoat",
    "KHR_materials_transmission",
    "KHR_materials_emissive_strength",
    "KHR_materials_volume",
    "KHR_materials_specular",
    "KHR_materials_sheen",
    "KHR_materials_anisotropy",
    "KHR_materials_iridescence",
    "KHR_materials_dispersion",
    "KHR_materials_ior",
];

/// Present extensions in gathering order.
pub fn gather_extensions(present: &[&str]) -> Vec<&'static str> {
    EXTENSION_ORDER
        .iter()
        .copied()
        .filter(|name| present.contains(name))
        .collect()
}

/// ORM sharing gate: occlusion, metallic and roughness must all
/// lead to the same image for a shared ORM texture; otherwise
/// images are processed separately.
pub fn orm_shared(
    occlusion_image: Option<&str>,
    metallic_image: Option<&str>,
    roughness_image: Option<&str>,
) -> bool {
    match (occlusion_image, metallic_image, roughness_image) {
        (Some(o), Some(m), Some(r)) => o == m && m == r,
        _ => false,
    }
}

/// Unlit material extension payload.
pub const UNLIT_EXTENSION: &str = "KHR_materials_unlit";

/// Emissive-only material (no Base Color socket) gets the default
/// black PBR so it does not diffuse.
pub fn emissive_only_default_pbr(has_emissive_factor: bool, has_base_color_socket: bool) -> bool {
    has_emissive_factor && !has_base_color_socket
}

/// All texture slots in fixed order (`get_all_textures`), plus
/// `additional<i>` unused-texture slots.
pub fn get_all_textures(additional: usize) -> Vec<String> {
    let mut tab: Vec<String> = [
        "emissiveTexture",
        "normalTexture",
        "occlusionTexture",
        "baseColorTexture",
        "metallicRoughnessTexture",
        "clearcoatTexture",
        "clearcoatRoughnessTexture",
        "clearcoatNormalTexture",
        "transmissionTexture",
        "specularTexture",
        "specularColorTexture",
        "sheenColorTexture",
        "sheenRoughnessTexture",
        "thicknessTexture",
        "anisotropyTexture",
        "iridescenceTexture",
        "iridescenceThicknessTexture",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    for i in 0..additional {
        tab.push(format!("additional{i}"));
    }
    tab
}

/// Which extension owns a texture slot, for texCoord assignment.
/// None = top-level material / PBR slot.
pub fn texture_slot_extension(slot: &str) -> Option<&'static str> {
    match slot {
        "clearcoatTexture" | "clearcoatRoughnessTexture" | "clearcoatNormalTexture" => {
            Some("KHR_materials_clearcoat")
        }
        "transmissionTexture" => Some("KHR_materials_transmission"),
        "specularTexture" | "specularColorTexture" => Some("KHR_materials_specular"),
        "sheenColorTexture" | "sheenRoughnessTexture" => Some("KHR_materials_sheen"),
        "thicknessTexture" => Some("KHR_materials_volume"),
        "anisotropyTexture" => Some("KHR_materials_anisotropy"),
        "iridescenceTexture" | "iridescenceThicknessTexture" => {
            Some("KHR_materials_iridescence")
        }
        _ => None,
    }
}

/// UV index resolution (`get_final_material`): Fixed by name with
/// render fallback, Render = active render layer, Attribute by
/// layer name else attribute index. Negative render index -> 0.
#[derive(Debug, Clone, PartialEq)]
pub enum UvInfo {
    Fixed(String),
    Render,
    Attribute(String),
}

pub fn resolve_uv_index(
    info: &UvInfo,
    uv_layers: &[String],
    active_render_index: i64,
    attr_indices: &[(String, usize)],
) -> usize {
    let render = if active_render_index >= 0 {
        active_render_index as usize
    } else {
        0
    };
    match info {
        UvInfo::Fixed(name) => uv_layers.iter().position(|l| l == name).unwrap_or(render),
        UvInfo::Render => render,
        UvInfo::Attribute(name) => match uv_layers.iter().position(|l| l == name) {
            Some(i) => i,
            None => attr_indices
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, i)| *i)
                .unwrap_or(0),
        },
    }
}

/// Caching indices: index 0 becomes None (glTF default), and an
/// all-None tuple reuses the base material without copying.
pub fn caching_indices(indices: &[Option<usize>]) -> Vec<Option<usize>> {
    indices
        .iter()
        .map(|i| match i {
            Some(0) => None,
            other => *other,
        })
        .collect()
}

pub fn reuse_base_material(caching: &[Option<usize>]) -> bool {
    caching.iter().all(|i| i.is_none())
}

/// Material lookup by slot index; out-of-range wraps to the last
/// material (Python negative indexing in the original).
pub fn material_index(material_idx: Option<usize>, material_count: usize) -> Option<usize> {
    let idx = material_idx?;
    if material_count == 0 {
        return None;
    }
    if idx < material_count {
        Some(idx)
    } else {
        Some(material_count - 1)
    }
}

/// No-material vertex-colour fallback info.
pub fn no_material_vc_info(active_vc_when_no_material: bool) -> Option<(&'static str, &'static str)> {
    if active_vc_when_no_material {
        Some(("active", "active"))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decisions() {
        assert_eq!(used_material(true, true, false, false), UsedMaterial::Original);
        assert_eq!(used_material(false, false, false, false), UsedMaterial::Inline);
        assert_eq!(gather_alpha_cutoff(Some("MASK"), Some(0.5)), None);
        assert_eq!(gather_alpha_cutoff(Some("MASK"), Some(0.3)), Some(0.3));
        assert_eq!(gather_double_sided(true, false), Some(false));
        let (f, s) = normalize_emissive(Some([2.0, 1.0, 0.0]));
        assert_eq!(f, Some([1.0, 0.5, 0.0]));
        assert_eq!(s, Some(2.0));
    }

    #[test]
    fn textures_and_uv() {
        let all = get_all_textures(2);
        assert_eq!(all.len(), 19);
        assert_eq!(all[17], "additional0");
        assert_eq!(texture_slot_extension("thicknessTexture"), Some("KHR_materials_volume"));
        let layers = vec!["UVMap".to_string(), "Lightmap".to_string()];
        assert_eq!(resolve_uv_index(&UvInfo::Fixed("Lightmap".into()), &layers, 0, &[]), 1);
        assert_eq!(resolve_uv_index(&UvInfo::Render, &layers, -1, &[]), 0);
        assert!(reuse_base_material(&caching_indices(&[Some(0), None])));
    }
}
