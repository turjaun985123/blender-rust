//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Blender material creation dispatch.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/imp/material.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 122;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy material/node-tree creation omitted (shader dispatch, alpha/render-method and viewport-colour decisions modelled over plain data)";

pub const HOOK_BEFORE: &str = "gather_import_material_before_hook";
pub const HOOK_AFTER: &str = "gather_import_material_after_hook";
pub const DEFAULT_MATERIAL_NAME: &str = "DefaultMaterial";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderKind { PbrMetallicRoughness, PbrSpecularGlossiness, Unlit, Default }
pub fn shader_kind(has_unlit: bool, has_spec_gloss: bool) -> ShaderKind {
    if has_unlit { ShaderKind::Unlit }
    else if has_spec_gloss { ShaderKind::PbrSpecularGlossiness }
    else { ShaderKind::PbrMetallicRoughness }
}

pub fn material_name(name: Option<&str>, material_idx: usize) -> String {
    name.map(|n| n.to_string()).unwrap_or_else(|| format!("Material_{material_idx}"))
}

/// Eevee surface render method from the glTF alpha mode.
pub fn eevee_surface_render_method(alpha_mode: Option<&str>) -> &'static str {
    match alpha_mode.unwrap_or("OPAQUE") {
        "OPAQUE" | "MASK" => "DITHERED",
        _ => "BLENDED",
    }
}
pub fn use_backface_culling(double_sided: Option<bool>) -> bool {
    !double_sided.unwrap_or(false)
}

/// Viewport (solid-view) colour: only when there is no vertex colour, no
/// specular-glossiness extension and no base-colour texture.
pub fn viewport_color(vertex_color: Option<&str>, has_spec_gloss: bool,
                      has_base_color_texture: bool,
                      base_color_factor: Option<[f64; 4]>) -> Option<[f64; 4]> {
    if vertex_color.is_some() || has_spec_gloss || has_base_color_texture {
        return None;
    }
    Some(base_color_factor.unwrap_or([1.0, 1.0, 1.0, 1.0]))
}

/// Attribute name for a vertex-colour set identifier like "COLOR_0":
/// the digit at position 6 selects Color / Color.001 / ...
pub fn vertex_color_attribute_name(vertex_color: &str) -> String {
    let digit = vertex_color.chars().nth(6).and_then(|c| c.to_digit(10)).unwrap_or(0);
    if digit == 0 { "Color".to_string() } else { format!("Color.{digit:03}") }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DefaultMaterialPlan {
    pub name: &'static str,
    pub output_location: (i32, i32),
    pub shader_location: (i32, i32),
    pub vertex_color_node: Option<(String, (i32, i32))>,
}
pub fn default_material_plan(vertex_color: Option<&str>) -> DefaultMaterialPlan {
    DefaultMaterialPlan {
        name: DEFAULT_MATERIAL_NAME,
        output_location: (0, 0),
        shader_location: (-200, 0),
        vertex_color_node: vertex_color.map(|vc| {
            (vertex_color_attribute_name(vc), (-400, 0))
        }),
    }
}

/// Variant-mapping key: material index concatenated with vertex-colour id.
pub fn variant_mapping_key(material_idx: usize, vertex_color: Option<&str>) -> String {
    format!("{}{}", material_idx, vertex_color.unwrap_or("None"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn render_method_and_culling() {
        assert_eq!(eevee_surface_render_method(None), "DITHERED");
        assert_eq!(eevee_surface_render_method(Some("MASK")), "DITHERED");
        assert_eq!(eevee_surface_render_method(Some("BLEND")), "BLENDED");
        assert!(use_backface_culling(Some(false)));
        assert!(!use_backface_culling(Some(true)));
    }
    #[test]
    fn viewport_colour_rules() {
        assert_eq!(viewport_color(None, false, false, None), Some([1.0; 4]));
        assert_eq!(viewport_color(Some("COLOR_0"), false, false, None), None);
        assert_eq!(viewport_color(None, false, true, None), None);
    }
    #[test]
    fn attribute_names() {
        assert_eq!(vertex_color_attribute_name("COLOR_0"), "Color");
        assert_eq!(vertex_color_attribute_name("COLOR_2"), "Color.002");
    }
}
