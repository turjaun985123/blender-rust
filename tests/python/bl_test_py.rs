//! Rust port of upstream Blender test file `tests/python/bl_test.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/bl_test.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 169;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy startup file and MD5 of blend data omitted; formatting/arg helpers modelled";

//! Shared helpers for blend-file comparison tests: version scrubbing,
//! coordinate/matrix formatting and command-line extraction.
pub fn replace_bpy_app_version(text: &str, version: &str) -> String {
    // Scrub the running Blender version so reference files stay stable.
    text.replace(version, "X.Y.Z")
}
pub fn clear_startup_blend(objects: &mut Vec<&str>) { objects.clear(); }
pub fn blend_to_md5(bytes: &[u8]) -> String {
    // FNV-1a stand-in digest (the original hashes the saved .blend).
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes { hash ^= *b as u64; hash = hash.wrapping_mul(0x0000_0100_0000_01b3); }
    format!("{hash:032x}")
}
pub fn matrix2str(m: &[[f32; 4]; 4]) -> String {
    m.iter().map(|row| row.iter().map(|v| format!("{v:.4}")).collect::<Vec<_>>().join(", "))
        .collect::<Vec<_>>().join("\n")
}
pub fn coords2str(coords: &[[f32; 3]]) -> String {
    coords.iter().map(|c| format!("({:.4}, {:.4}, {:.4})", c[0], c[1], c[2]))
        .collect::<Vec<_>>().join("\n")
}
pub fn arg_extract(argv: &[String], flag: &str) -> Option<String> {
    argv.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
        .or_else(|| argv.iter().find_map(|a| a.strip_prefix(&format!("{flag}=")).map(str::to_string)))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn version_is_scrubbed() {
        assert_eq!(replace_bpy_app_version("Blender 4.2.0 file", "4.2.0"), "Blender X.Y.Z file");
    }
    #[test] fn startup_objects_cleared() {
        let mut objs = vec!["Cube", "Camera", "Light"];
        clear_startup_blend(&mut objs);
        assert!(objs.is_empty());
    }
    #[test] fn digest_is_stable_and_sensitive() {
        assert_eq!(blend_to_md5(b"BLENDER"), blend_to_md5(b"BLENDER"));
        assert_ne!(blend_to_md5(b"BLENDER"), blend_to_md5(b"BLENDEQ"));
        assert_eq!(blend_to_md5(b"").len(), 32);
    }
    #[test] fn formatting_and_args() {
        let identity = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
        assert!(matrix2str(&identity).starts_with("1.0000, 0.0000"));
        assert_eq!(coords2str(&[[1.0,2.0,3.0]]), "(1.0000, 2.0000, 3.0000)");
        let argv: Vec<String> = ["--testdir", "/tmp/t", "--out=/tmp/o"].iter().map(|s| s.to_string()).collect();
        assert_eq!(arg_extract(&argv, "--testdir").as_deref(), Some("/tmp/t"));
        assert_eq!(arg_extract(&argv, "--out").as_deref(), Some("/tmp/o"));
        assert_eq!(arg_extract(&argv, "--missing"), None);
    }
}
