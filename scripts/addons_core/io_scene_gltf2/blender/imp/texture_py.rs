//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! TextureInfo to Image Texture node chain.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/imp/texture.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 253;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy shader-node creation omitted (texture node plan: source selection, filtering, wrapping and UV transform modelled over plain data)";

pub const HOOK_BEFORE: &str = "gather_import_texture_before_hook";
pub const HOOK_AFTER: &str = "gather_import_texture_after_hook";
// glTF sampler constants (io/com/constants.py).
pub const FILTER_NEAREST: i64 = 9728;
pub const FILTER_LINEAR: i64 = 9729;
pub const FILTER_NEAREST_MIPMAP_NEAREST: i64 = 9984;
pub const FILTER_LINEAR_MIPMAP_NEAREST: i64 = 9985;
pub const FILTER_NEAREST_MIPMAP_LINEAR: i64 = 9986;
pub const FILTER_LINEAR_MIPMAP_LINEAR: i64 = 9987;
pub const WRAP_CLAMP_TO_EDGE: i64 = 33071;
pub const WRAP_MIRRORED_REPEAT: i64 = 33648;
pub const WRAP_REPEAT: i64 = 10497;

/// Blender interpolation: mip filters collapse to their base filter;
/// Closest only when every specified filter is Nearest.
pub fn set_filtering(min_filter: Option<i64>, mag_filter: Option<i64>) -> &'static str {
    let minf = match min_filter {
        Some(FILTER_NEAREST_MIPMAP_NEAREST) | Some(FILTER_NEAREST_MIPMAP_LINEAR)
            => Some(FILTER_NEAREST),
        Some(FILTER_LINEAR_MIPMAP_NEAREST) | Some(FILTER_LINEAR_MIPMAP_LINEAR)
            => Some(FILTER_LINEAR),
        other => other,
    };
    match (minf, mag_filter) {
        (Some(FILTER_NEAREST), Some(FILTER_NEAREST))
        | (Some(FILTER_NEAREST), None)
        | (None, Some(FILTER_NEAREST)) => "Closest",
        _ => "Linear",
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum WrapPlan {
    /// Same wrap on both axes: single image extension mode.
    Extension(&'static str),
    /// Mixed wraps: Separate XYZ, per-axis WRAP/PINGPONG math, Combine XYZ.
    PerAxis { extension: &'static str, s_op: Option<&'static str>,
              t_op: Option<&'static str> },
}

pub fn wrap_plan(wrap_s: Option<i64>, wrap_t: Option<i64>) -> WrapPlan {
    let s = wrap_s.unwrap_or(WRAP_REPEAT);
    let t = wrap_t.unwrap_or(WRAP_REPEAT);
    if s == t {
        return WrapPlan::Extension(match s {
            WRAP_CLAMP_TO_EDGE => "EXTEND",
            WRAP_MIRRORED_REPEAT => "MIRROR",
            _ => "REPEAT",
        });
    }
    let op = |w: i64| match w {
        WRAP_REPEAT => Some("WRAP"),
        WRAP_MIRRORED_REPEAT => Some("PINGPONG"),
        _ => None, // clamp passes through; node extension is EXTEND
    };
    WrapPlan::PerAxis { extension: "EXTEND", s_op: op(s), t_op: op(t) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureSourceKind { Base, Webp, Ktx }

/// Source selection. The KTX-loader flag is set whenever a basisu source
/// exists, even if another source wins (original behaviour).
/// Note: with webp/ktx import enabled but that source absent, the
/// original's tuple expression returns a nested tuple; the intended
/// fallback to the base source is modelled here.
pub fn get_source(base: Option<usize>, webp: Option<usize>, ktx: Option<usize>,
                  import_webp: bool, import_ktx: bool)
    -> (Option<usize>, TextureSourceKind, bool) {
    let use_ktx_loader = ktx.is_some();
    if import_webp {
        if let Some(w) = webp { return (Some(w), TextureSourceKind::Webp, use_ktx_loader); }
        return (base, TextureSourceKind::Base, use_ktx_loader);
    }
    if import_ktx {
        if let Some(k) = ktx { return (Some(k), TextureSourceKind::Ktx, use_ktx_loader); }
        return (base, TextureSourceKind::Base, use_ktx_loader);
    }
    if base.is_some() { (base, TextureSourceKind::Base, use_ktx_loader) }
    else if webp.is_some() { (webp, TextureSourceKind::Webp, use_ktx_loader) }
    else { (ktx, TextureSourceKind::Ktx, use_ktx_loader) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextureNodePlan {
    pub tex_image_location: (i32, i32),
    pub interpolation: &'static str,
    pub wrap: WrapPlan,
    pub needs_uv_map: bool,
    pub uv_map: Option<String>,
    pub mapping_location: Option<(i32, i32)>,
    pub uv_map_location: Option<(i32, i32)>,
}

/// Layout walk: image node, optional per-axis wrap chain, optional
/// KHR_texture_transform mapping node, optional UVMap node. Locations
/// step left exactly as the original places them.
pub fn texture_plan(location: (i32, i32), min_filter: Option<i64>,
                    mag_filter: Option<i64>, wrap_s: Option<i64>,
                    wrap_t: Option<i64>, has_tex_transform: bool,
                    tex_coord: Option<u32>,
                    transform_tex_coord: Option<u32>) -> TextureNodePlan {
    let (mut x, y) = location;
    let tex_image_location = (x - 240, y);
    x -= 340;
    let wrap = wrap_plan(wrap_s, wrap_t);
    let mut needs_uv_map = false;
    if matches!(wrap, WrapPlan::PerAxis { .. }) {
        x -= 200; // combine
        x -= 200; // per-axis math
        x -= 200; // separate
        needs_uv_map = true;
    }
    let mut mapping_location = None;
    if has_tex_transform {
        mapping_location = Some((x - 160, y + 30));
        x -= 260;
        needs_uv_map = true;
    }
    let uv_idx = transform_tex_coord.or(tex_coord).unwrap_or(0);
    let (uv_map, uv_map_location) = if uv_idx != 0 || needs_uv_map {
        (Some(if uv_idx == 0 { "UVMap".to_string() }
              else { format!("UVMap.{uv_idx:03}") }),
         Some((x - 160, y - 70)))
    } else { (None, None) };
    TextureNodePlan {
        tex_image_location,
        interpolation: set_filtering(min_filter, mag_filter),
        wrap, needs_uv_map, uv_map, mapping_location, uv_map_location,
    }
}

/// Animated texture-transform channels (`scale`/`offset`/`rotation`
/// under a materials/.../KHR_texture_transform pointer) force the
/// mapping node to exist and are remembered per property.
pub fn animated_transform_props(pointers: &[(usize, usize, &str)])
    -> Vec<(&'static str, usize, usize)> {
    let mut out = Vec::new();
    for &(anim_idx, channel_idx, pointer) in pointers {
        let tab: Vec<&str> = pointer.split('/').collect();
        if tab.len() >= 7 && tab[1] == "materials"
            && tab[tab.len() - 3] == "extensions"
            && tab[tab.len() - 2] == "KHR_texture_transform" {
            match tab[tab.len() - 1] {
                "scale" => out.push(("scale", anim_idx, channel_idx)),
                "offset" => out.push(("offset", anim_idx, channel_idx)),
                "rotation" => out.push(("rotation", anim_idx, channel_idx)),
                _ => {}
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filtering_rules() {
        assert_eq!(set_filtering(Some(FILTER_NEAREST_MIPMAP_LINEAR), None), "Closest");
        assert_eq!(set_filtering(Some(FILTER_LINEAR_MIPMAP_NEAREST), Some(FILTER_NEAREST)), "Linear");
        assert_eq!(set_filtering(None, None), "Linear");
    }
    #[test]
    fn wrap_rules() {
        assert_eq!(wrap_plan(None, None), WrapPlan::Extension("REPEAT"));
        assert_eq!(wrap_plan(Some(WRAP_CLAMP_TO_EDGE), Some(WRAP_CLAMP_TO_EDGE)),
                   WrapPlan::Extension("EXTEND"));
        assert!(matches!(wrap_plan(Some(WRAP_REPEAT), Some(WRAP_CLAMP_TO_EDGE)),
                         WrapPlan::PerAxis { s_op: Some("WRAP"), t_op: None, .. }));
    }
    #[test]
    fn source_fallback() {
        assert_eq!(get_source(Some(1), None, Some(2), false, false),
                   (Some(1), TextureSourceKind::Base, true));
        assert_eq!(get_source(None, Some(3), None, false, false).1,
                   TextureSourceKind::Webp);
    }
}
