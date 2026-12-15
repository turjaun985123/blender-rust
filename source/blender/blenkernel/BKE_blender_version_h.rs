//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_blender_version.h` (commit 7d892b4e).
//! Blender version constants and version strings.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_blender_version.h";
pub const ORIGINAL_LINES: u32 = 74;
pub const STATUS: &str = "written";

pub const BLENDER_VERSION: i32 = 504;
pub const BLENDER_VERSION_PATCH: i32 = 0;
pub const BLENDER_VERSION_CYCLE: &str = "alpha";
pub const BLENDER_VERSION_SUFFIX: &str = "";
pub const BLENDER_FILE_VERSION: i32 = BLENDER_VERSION;
pub const BLENDER_FILE_SUBVERSION: i32 = 15;
pub const BLENDER_FILE_MIN_VERSION: i32 = 405;
pub const BLENDER_FILE_MIN_SUBVERSION: i32 = 85;

fn major_minor(version: i32) -> (i32, i32) { (version / 100, version % 100) }
/// Full version string, e.g. `5.4.0 Alpha`.
pub fn bke_blender_version_string() -> String {
    let (major, minor) = major_minor(BLENDER_VERSION);
    let cycle = match BLENDER_VERSION_CYCLE {
        "alpha" => " Alpha", "beta" => " Beta", "rc" => " Release Candidate", _ => "",
    };
    format!("{major}.{minor}.{BLENDER_VERSION_PATCH}{cycle}{BLENDER_VERSION_SUFFIX}")
}
/// Compact version string, e.g. `5.4`.
pub fn bke_blender_version_string_compact() -> String {
    let (major, minor) = major_minor(BLENDER_VERSION);
    format!("{major}.{minor}")
}
pub fn bke_blender_version_is_alpha() -> bool { BLENDER_VERSION_CYCLE == "alpha" }
pub fn bke_blender_version_is_lts() -> bool {
    // LTS releases are the x.3 cycle of even majors upstream; the
    // alpha cycle is never LTS.
    BLENDER_VERSION_CYCLE == "release" && BLENDER_VERSION % 100 == 3
}
/// Blend-file version string from stored values, e.g. `5.04.15`.
pub fn bke_blender_version_blendfile_string_from_values(file_version: i16, file_subversion: i16) -> String {
    let (major, minor) = major_minor(file_version as i32);
    format!("{major}.{minor:02}.{file_subversion}")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn version_strings() {
        assert_eq!(bke_blender_version_string_compact(), "5.4");
        assert!(bke_blender_version_string().starts_with("5.4.0"));
        assert!(bke_blender_version_is_alpha());
        assert!(!bke_blender_version_is_lts());
        assert_eq!(bke_blender_version_blendfile_string_from_values(504, 15), "5.04.15");
        assert_eq!(BLENDER_FILE_VERSION, BLENDER_VERSION);
    }
}
