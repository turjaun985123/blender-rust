//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! KHR_lights_punctual light objects.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/com/lights_punctual.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 68;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::BTreeMap;

pub type Extensions = BTreeMap<String, BTreeMap<String, String>>;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LightSpot {
    pub inner_cone_angle: Option<f64>,
    pub outer_cone_angle: Option<f64>,
}
impl LightSpot {
    pub const FIELDS: &[(&str, &str, bool)] = &[
        ("inner_cone_angle", "innerConeAngle", false),
        ("outer_cone_angle", "outerConeAngle", false),
    ];
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Light {
    pub color: Option<Vec<f64>>,
    pub intensity: Option<f64>,
    pub spot: Option<LightSpot>,
    pub light_type: String,
    pub range: Option<f64>,
    pub name: Option<String>,
    pub extensions: Option<Extensions>,
    pub extras: Option<String>,
}
impl Light {
    /// Field table in __init__/to_dict order. Note the original
    /// from_dict unconditionally parses `spot` (asserting on absence
    /// for non-spot lights); here it is optional, as the extension
    /// spec intends.
    pub const FIELDS: &[(&str, &str, bool)] = &[
        ("color", "color", false),
        ("intensity", "intensity", false),
        ("spot", "spot", false),
        ("type", "type", true),
        ("range", "range", false),
        ("name", "name", false),
        ("extensions", "extensions", false),
        ("extras", "extras", false),
    ];
    pub fn is_spot(&self) -> bool { self.light_type == "spot" }
    pub fn effective_color(&self) -> [f64; 3] {
        match &self.color {
            Some(c) if c.len() >= 3 => [c[0], c[1], c[2]],
            _ => [1.0, 1.0, 1.0],
        }
    }
    pub fn effective_intensity(&self) -> f64 { self.intensity.unwrap_or(1.0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn light_defaults() {
        let light = Light { light_type: "point".into(), ..Default::default() };
        assert_eq!(light.effective_color(), [1.0; 3]);
        assert_eq!(light.effective_intensity(), 1.0);
        assert!(!light.is_spot());
    }
}
