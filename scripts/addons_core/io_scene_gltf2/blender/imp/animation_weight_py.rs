//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Morph-target (shape key) weight animation.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/imp/animation_weight.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 95;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy shape-key/fcurve mutation omitted (channel selection, key extraction and slider-range logic modelled over plain data)";

pub const HOOK_BEFORE: &str = "gather_import_animation_weight_before_hook";
pub const HOOK_AFTER: &str = "gather_import_animation_weight_after_hook";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WeightChannel {
    /// Direct `weights` channel path.
    Direct { channel_idx: usize },
    /// KHR_animation_pointer into `/nodes|meshes/<i>/weights...`.
    Pointer { channel_idx: usize },
    None,
}

/// Find the weights channel among a node's channels for one animation:
/// first channel whose path is `weights`, or a pointer whose third
/// segment is `weights` under `nodes`/`meshes`.
pub fn find_weight_channel(channels: &[(usize, &str, Option<&str>)]) -> WeightChannel {
    for &(idx, path, pointer) in channels {
        if path == "weights" { return WeightChannel::Direct { channel_idx: idx }; }
        if path == "pointer" {
            if let Some(p) = pointer {
                let tab: Vec<&str> = p.split('/').collect();
                if tab.len() >= 4 && (tab[1] == "nodes" || tab[1] == "meshes")
                    && tab[3] == "weights" {
                    return WeightChannel::Pointer { channel_idx: idx };
                }
            }
        }
    }
    WeightChannel::None
}

/// Sampler layout: CUBICSPLINE stores (in-tangent, value, out-tangent)
/// per key per target, so values start one target-block in.
pub fn sampler_layout(interpolation: Option<&str>, nb_targets: usize) -> (usize, usize) {
    if interpolation == Some("CUBICSPLINE") {
        (nb_targets, 3 * nb_targets)
    } else {
        (0, nb_targets)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShapeKeyCurve {
    pub name: String,
    pub data_path: String,
    /// Flat (frame, value) pairs.
    pub coords: Vec<f32>,
    pub slider_min: f32,
    pub slider_max: f32,
}

/// Build one curve per created shape key. `keys` are sampler input times
/// in seconds, `values` the flat sampler output (one component each).
/// Note the original expands the slider range from the first two
/// coordinate slots only (coords[1:2] in Python is a single value);
/// that behaviour is preserved and flagged here.
pub fn weight_curves(keys: &[f32], values: &[f32], fps: f32,
                     interpolation: Option<&str>,
                     shapekey_names: &[Option<String>],
                     slider_ranges: &[(f32, f32)]) -> Vec<ShapeKeyCurve> {
    let nb_targets = shapekey_names.len();
    let (offset, stride) = sampler_layout(interpolation, nb_targets);
    let mut out = Vec::new();
    for (sk, name) in shapekey_names.iter().enumerate() {
        let Some(name) = name else { continue };
        let mut coords = Vec::with_capacity(keys.len() * 2);
        for (i, key) in keys.iter().enumerate() {
            coords.push(key * fps);
            let v = values.get(offset + stride * i + sk).copied().unwrap_or(0.0);
            coords.push(v);
        }
        let (mut lo, mut hi) = slider_ranges.get(sk).copied().unwrap_or((0.0, 1.0));
        if let Some(&first_value) = coords.get(1) {
            if first_value < lo { lo = first_value; }
            if first_value > hi { hi = first_value; }
        }
        out.push(ShapeKeyCurve {
            data_path: format!("key_blocks[\"{}\"].value", escape_identifier(name)),
            name: name.clone(), coords, slider_min: lo, slider_max: hi,
        });
    }
    out
}

/// Minimal equivalent of bpy.utils.escape_identifier for the data path:
/// backslash and double-quote are escaped.
pub fn escape_identifier(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pointer_channel_found() {
        let ch = [(3usize, "pointer", Some("/meshes/0/weights"))];
        assert_eq!(find_weight_channel(&ch), WeightChannel::Pointer { channel_idx: 3 });
    }
    #[test]
    fn cubic_layout_and_values() {
        let names = vec![Some("smile".to_string()), None];
        // 2 targets, cubic: per key [in0,in1, val0,val1, out0,out1]
        let values = vec![0.0, 0.0, 0.5, 0.25, 0.0, 0.0,
                          0.0, 0.0, 1.0, 0.75, 0.0, 0.0];
        let curves = weight_curves(&[0.0, 1.0], &values, 24.0,
                                   Some("CUBICSPLINE"), &names, &[(0.0, 1.0), (0.0, 1.0)]);
        assert_eq!(curves.len(), 1);
        assert_eq!(curves[0].coords, vec![0.0, 0.5, 24.0, 1.0]);
        assert_eq!(curves[0].data_path, "key_blocks[\"smile\"].value");
    }
}
