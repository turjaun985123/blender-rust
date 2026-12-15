//! Rust port of `blender/com/blender_default.py`: Blender-side defaults
//! used when a glTF file omits material/light values.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/com/blender_default.py";
pub const ORIGINAL_LINES: u32 = 15;
pub const STATUS: &str = "written";

pub const BLENDER_IOR: f64 = 1.45;
pub const BLENDER_SPECULAR: f64 = 0.5;
pub const BLENDER_SPECULAR_TINT: f64 = 0.0;
pub const BLENDER_GLTF_SPECIAL_COLLECTION: &str = "glTF_not_exported";

/// Blender light type -> glTF `KHR_lights_punctual` type.
pub const LIGHTS: &[(&str, &str)] = &[("POINT", "point"), ("SUN", "directional"), ("SPOT", "spot")];

pub fn gltf_light_type(blender_type: &str) -> Option<&'static str> {
    LIGHTS.iter().find(|(b, _)| *b == blender_type).map(|(_, g)| *g)
}
pub fn blender_light_type(gltf_type: &str) -> Option<&'static str> {
    LIGHTS.iter().find(|(_, g)| *g == gltf_type).map(|(b, _)| *b)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn light_mapping() {
        assert_eq!(gltf_light_type("SUN"), Some("directional"));
        assert_eq!(blender_light_type("spot"), Some("SPOT"));
        assert_eq!(gltf_light_type("AREA"), None);
    }
}
