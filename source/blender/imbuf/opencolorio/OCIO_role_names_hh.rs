//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/OCIO_role_names.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/OCIO_role_names.hh";
pub const ORIGINAL_LINES: u32 = 15;
pub const STATUS: &str = "written";

pub const OCIO_ROLE_DATA: &str = "data";
pub const OCIO_ROLE_SCENE_LINEAR: &str = "scene_linear";
pub const OCIO_ROLE_COLOR_PICKING: &str = "color_picking";
pub const OCIO_ROLE_TEXTURE_PAINT: &str = "texture_paint";
pub const OCIO_ROLE_DEFAULT_BYTE: &str = "default_byte";
pub const OCIO_ROLE_DEFAULT_FLOAT: &str = "default_float";
pub const OCIO_ROLE_DEFAULT_SEQUENCER: &str = "default_sequencer";
pub const OCIO_ROLE_ACES_INTERCHANGE: &str = "aces_interchange";
pub const OCIO_ROLE_VIDEO_REC709: &str = "video_rec709";
pub const ALL_ROLES: &[&str] = &[
    OCIO_ROLE_DATA, OCIO_ROLE_SCENE_LINEAR, OCIO_ROLE_COLOR_PICKING,
    OCIO_ROLE_TEXTURE_PAINT, OCIO_ROLE_DEFAULT_BYTE, OCIO_ROLE_DEFAULT_FLOAT,
    OCIO_ROLE_DEFAULT_SEQUENCER, OCIO_ROLE_ACES_INTERCHANGE, OCIO_ROLE_VIDEO_REC709,
];
pub fn is_known_role(name: &str) -> bool { ALL_ROLES.contains(&name) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn roles() { assert_eq!(ALL_ROLES.len(), 9); assert!(is_known_role("data")); }
}
