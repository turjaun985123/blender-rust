//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/OCIO_version.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/OCIO_version.hh";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written-partial: version value supplied by caller, no libOCIO query";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version { pub major: i32, pub minor: i32, pub patch: i32 }
impl Version {
    pub fn new(major: i32, minor: i32, patch: i32) -> Self { Self { major, minor, patch } }
    /// Decode OCIO's hex version (major<<24 | minor<<16 | patch<<8).
    pub fn from_hex(version_hex: i32) -> Self {
        Self { major: version_hex >> 24,
               minor: (version_hex >> 16) & 0xff,
               patch: (version_hex >> 8) & 0xff }
    }
    pub fn to_hex(self) -> i32 {
        (self.major << 24) | (self.minor << 16) | (self.patch << 8) }
    pub fn at_least(self, other: Version) -> bool { self >= other }
}
impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn hex_round_trip() {
        let v = Version::from_hex(0x02050000);
        assert_eq!(v, Version::new(2, 5, 0));
        assert_eq!(v.to_hex(), 0x02050000);
        assert!(v.at_least(Version::new(2, 3, 0)));
    }
}
