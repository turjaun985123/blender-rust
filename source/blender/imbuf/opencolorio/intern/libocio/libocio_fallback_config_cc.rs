//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_fallback_config.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_fallback_config.cc";
pub const ORIGINAL_LINES: u32 = 105;
pub const STATUS: &str = "written-partial: fallback config represented as data, not OCIO YAML text";

#[derive(Clone, Debug, PartialEq)]
pub struct FallbackColorSpace {
    pub name: &'static str, pub aliases: &'static [&'static str],
    pub is_data: bool, pub inactive: bool, pub display: bool,
}
pub const PROFILE_VERSION: &str = "2.3";
pub const CONFIG_NAME: &str = "Blender Fallback";
pub const LUMA: [f32; 3] = [0.2126, 0.7152, 0.0722];
pub const ROLES: &[(&str, &str)] = &[
    ("scene_linear", "Linear Rec.709"), ("rendering", "Linear Rec.709"),
    ("default", "Linear Rec.709"), ("default_byte", "sRGB"),
    ("default_float", "Linear Rec.709"), ("default_sequencer", "sRGB"),
    ("color_picking", "sRGB"), ("texture_paint", "Linear Rec.709"),
    ("data", "Non-Color"), ("aces_interchange", "ACES2065-1"),
    ("cie_xyz_d65_interchange", "Linear CIE-XYZ D65"),
    ("color_timing", "Linear Rec.709"), ("compositing_log", "Linear Rec.709"),
];
pub const COLOR_SPACES: &[FallbackColorSpace] = &[
    FallbackColorSpace { name: "Linear CIE-XYZ D65",
        aliases: &["lin_ciexyzd65_scene"], is_data: false, inactive: true, display: true },
    FallbackColorSpace { name: "sRGB", aliases: &["srgb_rec709_display"],
        is_data: false, inactive: false, display: true },
    FallbackColorSpace { name: "Linear Rec.709",
        aliases: &["lin_rec709_scene", "Linear"], is_data: false,
        inactive: false, display: false },
    FallbackColorSpace { name: "ACES2065-1", aliases: &["lin_ap0_scene"],
        is_data: false, inactive: true, display: false },
    FallbackColorSpace { name: "Non-Color", aliases: &[],
        is_data: true, inactive: false, display: false },
];
pub const DISPLAYS: &[(&str, &str, &str)] = &[("sRGB", "Standard", "sRGB")];
pub const ACTIVE_DISPLAYS: &[&str] = &["sRGB"];
pub const ACTIVE_VIEWS: &[&str] = &["Standard"];
pub const DEFAULT_VIEW_TRANSFORM: &str = "Standard";
/// XYZ-to-Rec.709 matrix used by the sRGB/Standard transforms (row-major).
pub const XYZ_TO_REC709: [[f32; 3]; 3] = [
    [3.2409699, -1.5373832, -0.4986108],
    [-0.9692436, 1.8759675, 0.0415551],
    [0.0556301, -0.2039770, 1.0569715],
];
pub fn role_color_space(role: &str) -> Option<&'static str> {
    ROLES.iter().find(|(r, _)| *r == role).map(|(_, v)| *v) }
pub fn find_color_space(name: &str) -> Option<&'static FallbackColorSpace> {
    let resolved = role_color_space(name).unwrap_or(name);
    COLOR_SPACES.iter().find(|cs| cs.name == resolved
        || cs.aliases.contains(&resolved))
}
/// sRGB encode of a linear Rec.709 value (exponent-with-linear inverse).
pub fn linear_to_srgb(c: f32) -> f32 {
    if c < 0.0031308 { if c < 0.0 { 0.0 } else { c * 12.92 } }
    else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn fallback_contents() {
        assert_eq!(role_color_space("scene_linear"), Some("Linear Rec.709"));
        assert_eq!(find_color_space("data").unwrap().name, "Non-Color");
        assert!(find_color_space("Non-Color").unwrap().is_data);
        assert_eq!(COLOR_SPACES.iter().filter(|c| c.inactive).count(), 2);
        assert!((linear_to_srgb(1.0) - 1.0).abs() < 1e-6);
    }
}
