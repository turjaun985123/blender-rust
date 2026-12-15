//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/version.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/version.cc";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written-partial: hex version supplied by caller, no libOCIO query";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Version { pub major: i32, pub minor: i32, pub patch: i32 }
/// Decode the OCIO hex version into components.
pub fn get_version(version_hex: i32) -> Version {
    Version { major: version_hex >> 24,
              minor: (version_hex >> 16) & 0xff,
              patch: (version_hex >> 8) & 0xff }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn decode() {
        assert_eq!(get_version(0x02030000), Version { major: 2, minor: 3, patch: 0 });
    }
}
