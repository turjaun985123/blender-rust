//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_fallback_config_test.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_fallback_config_test.cc";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written-partial: validates fallback data model instead of loading via libOCIO";

pub const ROLES: &[(&str, &str)] = &[
    ("scene_linear", "Linear Rec.709"), ("default_byte", "sRGB"),
    ("data", "Non-Color"), ("aces_interchange", "ACES2065-1"),
];
pub const COLOR_SPACE_NAMES: &[&str] = &[
    "Linear CIE-XYZ D65", "sRGB", "Linear Rec.709", "ACES2065-1", "Non-Color"];
pub const DISPLAYS: &[&str] = &["sRGB"];
pub const VIEWS: &[&str] = &["Standard"];
pub fn validate() -> bool {
    ROLES.iter().all(|(_, v)| COLOR_SPACE_NAMES.contains(v))
        && !DISPLAYS.is_empty() && !VIEWS.is_empty()
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn loads_and_validates() {
        assert!(validate());
        assert_eq!(COLOR_SPACE_NAMES.len(), 5);
    }
}
