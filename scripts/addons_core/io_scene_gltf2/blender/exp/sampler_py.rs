//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Sampler export: filter/wrap mapping from image-node settings and
//! detection of manual UV wrapping (SeparateXYZ -> math wrap ->
//! CombineXYZ). Node walking supplied as resolved facts; bpy access
//! is the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/exp/sampler.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 190;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy node access omitted (filter/wrap tables, manual-wrap detection rules and sampler dedupe modelled over plain data)";

pub const HOOK: &str = "gather_sampler_hook";

/// glTF TextureFilter values.
pub const FILTER_NEAREST: u32 = 9728;
pub const FILTER_LINEAR: u32 = 9729;
pub const FILTER_NEAREST_MIPMAP_NEAREST: u32 = 9984;
pub const FILTER_LINEAR_MIPMAP_LINEAR: u32 = 9987;

/// glTF TextureWrap values.
pub const WRAP_CLAMP_TO_EDGE: u32 = 33071;
pub const WRAP_MIRRORED_REPEAT: u32 = 33648;
pub const WRAP_REPEAT: u32 = 10497;

/// `__gather_mag_filter`: Closest -> Nearest, else Linear.
pub fn mag_filter(interpolation: &str) -> u32 {
    if interpolation == "Closest" {
        FILTER_NEAREST
    } else {
        FILTER_LINEAR
    }
}

/// `__gather_min_filter`: Closest -> NearestMipmapNearest, else
/// LinearMipmapLinear.
pub fn min_filter(interpolation: &str) -> u32 {
    if interpolation == "Closest" {
        FILTER_NEAREST_MIPMAP_NEAREST
    } else {
        FILTER_LINEAR_MIPMAP_LINEAR
    }
}

/// Wrap from the image node's extension mode. CLIP has no glTF
/// equivalent; ClampToEdge is closest (original's note).
pub fn wrap_from_extension(extension: &str) -> u32 {
    match extension {
        "EXTEND" | "CLIP" => WRAP_CLAMP_TO_EDGE,
        "MIRROR" => WRAP_MIRRORED_REPEAT,
        _ => WRAP_REPEAT,
    }
}

/// `__gather_wrap`: node extension sets both axes, manual wrapping
/// overrides per axis, and Repeat/Repeat is omitted entirely.
pub fn gather_wrap(
    extension: &str,
    manual: Option<(Option<u32>, Option<u32>)>,
) -> (Option<u32>, Option<u32>) {
    let mut wrap_s = wrap_from_extension(extension);
    let mut wrap_t = wrap_s;
    if let Some((ms, mt)) = manual {
        if let Some(w) = ms {
            wrap_s = w;
        }
        if let Some(w) = mt {
            wrap_t = w;
        }
    }
    if wrap_s == WRAP_REPEAT && wrap_t == WRAP_REPEAT {
        (None, None)
    } else {
        (Some(wrap_s), Some(wrap_t))
    }
}

/// One axis of the manual-wrap pattern as resolved from the graph.
#[derive(Debug, Clone, PartialEq)]
pub struct ManualAxis {
    /// Node feeding CombineXYZ X/Y: "SEPXYZ", "MATH", other, None.
    pub node_type: Option<String>,
    /// Math operation when node_type is MATH.
    pub operation: Option<String>,
    /// Constant inputs of the math node (inputs 1 and 2).
    pub const1: Option<f32>,
    pub const2: Option<f32>,
    /// Identifier of the SeparateXYZ output feeding this axis.
    pub sep_output_id: Option<String>,
    /// Identity of that SeparateXYZ node (both axes must share it).
    pub sep_node_id: Option<usize>,
}

/// Wrap implied by one axis, or `None` for pass-through; outer
/// `None` means the pattern does not match at all.
pub fn manual_axis_wrap(axis: &ManualAxis, expected_id: &str) -> Option<Option<u32>> {
    let wrap = match axis.node_type.as_deref() {
        Some("SEPXYZ") => None,
        Some("MATH") => match axis.operation.as_deref() {
            // PINGPONG with scale 1 = mirrored repeat.
            Some("PINGPONG") if axis.const1 == Some(1.0) => Some(WRAP_MIRRORED_REPEAT),
            // WRAP min 0 max 1 = repeat.
            Some("WRAP") if axis.const1 == Some(0.0) && axis.const2 == Some(1.0) => {
                Some(WRAP_REPEAT)
            }
            _ => return None,
        },
        _ => return None,
    };
    // X must come from X, Y from Y, of a SeparateXYZ node.
    if axis.sep_output_id.as_deref() != Some(expected_id) {
        return None;
    }
    Some(wrap)
}

/// `detect_manual_uv_wrapping`: CombineXYZ fed per-axis as above,
/// both axes from the same SeparateXYZ node.
pub fn detect_manual_uv_wrapping(
    combine_is_combxyz: bool,
    x_axis: &ManualAxis,
    y_axis: &ManualAxis,
) -> Option<(Option<u32>, Option<u32>)> {
    if !combine_is_combxyz {
        return None;
    }
    let wrap_s = manual_axis_wrap(x_axis, "X")?;
    let wrap_t = manual_axis_wrap(y_axis, "Y")?;
    if x_axis.sep_node_id.is_none() || x_axis.sep_node_id != y_axis.sep_node_id {
        return None;
    }
    Some((wrap_s, wrap_t))
}

/// A gathered sampler; extensions/extras/name are always absent in
/// the original, which is what enables value-based dedupe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sampler {
    pub mag_filter: u32,
    pub min_filter: u32,
    pub wrap_s: Option<u32>,
    pub wrap_t: Option<u32>,
}

pub fn gather_sampler(
    interpolation: &str,
    extension: &str,
    manual: Option<(Option<u32>, Option<u32>)>,
) -> Sampler {
    let (wrap_s, wrap_t) = gather_wrap(extension, manual);
    Sampler {
        mag_filter: mag_filter(interpolation),
        min_filter: min_filter(interpolation),
        wrap_s,
        wrap_t,
    }
}

/// `__sampler_by_value` dedupe: identical samplers collapse to one.
pub fn dedupe_samplers(samplers: &[Sampler]) -> Vec<Sampler> {
    let mut out: Vec<Sampler> = Vec::new();
    for s in samplers {
        if !out.contains(s) {
            out.push(*s);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_and_wrap_omission() {
        assert_eq!(mag_filter("Closest"), FILTER_NEAREST);
        assert_eq!(min_filter("Linear"), FILTER_LINEAR_MIPMAP_LINEAR);
        assert_eq!(gather_wrap("REPEAT", None), (None, None));
        assert_eq!(
            gather_wrap("MIRROR", None),
            (Some(WRAP_MIRRORED_REPEAT), Some(WRAP_MIRRORED_REPEAT))
        );
        assert_eq!(
            gather_wrap("REPEAT", Some((Some(WRAP_MIRRORED_REPEAT), None))),
            (Some(WRAP_MIRRORED_REPEAT), Some(WRAP_REPEAT))
        );
    }

    #[test]
    fn manual_wrap_pattern() {
        let x = ManualAxis {
            node_type: Some("MATH".into()),
            operation: Some("PINGPONG".into()),
            const1: Some(1.0),
            const2: None,
            sep_output_id: Some("X".into()),
            sep_node_id: Some(7),
        };
        let y = ManualAxis {
            node_type: Some("SEPXYZ".into()),
            operation: None,
            const1: None,
            const2: None,
            sep_output_id: Some("Y".into()),
            sep_node_id: Some(7),
        };
        assert_eq!(
            detect_manual_uv_wrapping(true, &x, &y),
            Some((Some(WRAP_MIRRORED_REPEAT), None))
        );
        let mut bad = y.clone();
        bad.sep_node_id = Some(8);
        assert!(detect_manual_uv_wrapping(true, &x, &bad).is_none());
    }
}
