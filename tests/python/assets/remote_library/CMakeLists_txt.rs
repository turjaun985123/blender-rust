//! Remote asset library listing tests registration.
//! Rust conversion of upstream Blender `tests/python/assets/remote_library/CMakeLists.txt` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/python/assets/remote_library/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written";


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlenderTest { pub name: &'static str, pub script: &'static str, pub arg: &'static str }
pub const TESTS: &[BlenderTest] = &[
    BlenderTest { name: "assets_remote_library_listing_asset_catalogs_test",
                  script: "listing_asset_catalogs_test.py", arg: "--outdir" },
    BlenderTest { name: "assets_remote_library_listing_downloader_test",
                  script: "listing_downloader_test.py", arg: "--outdir" },
    BlenderTest { name: "assets_remote_library_listing_generator_test",
                  script: "listing_generator_test.py", arg: "--testdir" },
];
pub fn add_blender_test(t: &BlenderTest, value: &str) -> Vec<String> {
    vec!["--python".into(), t.script.into(), "--".into(), t.arg.into(), value.into()]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn three_tests() {
        assert_eq!(TESTS.len(), 3);
        assert_eq!(add_blender_test(&TESTS[2], "tests/files/asset_library")[3], "--testdir");
    }
}
