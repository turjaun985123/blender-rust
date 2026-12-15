//! Test binary entry point: flags, blocklist env, allocator + gtest init.
//! Rust conversion of upstream Blender `tests/gtests/testing/testing_main.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/gtests/testing/testing_main.cc";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written-partial: guarded allocator, gflags/glog and gtest runner are stand-ins";


#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Flags { pub test_assets_dir: String, pub test_release_dir: String }
impl Flags {
    /// Parse `--test-assets-dir=X` / `--test-release-dir=X` (gflags stand-in).
    pub fn parse(args: &[String]) -> Self {
        let mut f = Self::default();
        for a in args {
            if let Some(v) = a.strip_prefix("--test-assets-dir=") { f.test_assets_dir = v.to_string(); }
            if let Some(v) = a.strip_prefix("--test-release-dir=") { f.test_release_dir = v.to_string(); }
        }
        f
    }
    pub fn flags_test_asset_dir(&self) -> Result<&str, String> {
        if self.test_assets_dir.is_empty() { Err("Pass the flag --test-assets-dir and point to the tests/files directory.".into()) } else { Ok(&self.test_assets_dir) }
    }
    pub fn flags_test_release_dir(&self) -> Result<&str, String> {
        if self.test_release_dir.is_empty() { Err("Pass the flag --test-release-dir and point to the bin/{blender version} directory.".into()) } else { Ok(&self.test_release_dir) }
    }
}
pub fn should_ignore_blocklist(is_all_gpu_vendors: bool) -> bool {
    let has_env = std::env::var_os("BLENDER_TEST_IGNORE_BLOCKLIST").is_some();
    let has_env_vendor = std::env::var_os("BLENDER_TEST_IGNORE_VENDOR_BLOCKLIST").is_some();
    has_env || (!is_all_gpu_vendors && has_env_vendor)
}
/// Allocator setup steps, in upstream order (stand-in records them).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitSteps(pub Vec<&'static str>);
pub fn init_steps() -> InitSteps {
    InitSteps(vec!["MEM_use_guarded_allocator","MEM_init_memleak_detection","MEM_enable_fail_on_memleak",
                   "InitGoogleTest","ParseCommandLineFlags","InitGoogleLogging","RUN_ALL_TESTS"])
}
/// `main`: init, parse flags, run the supplied test suite, return its code.
pub fn main_with<F: FnOnce(&Flags) -> i32>(args: &[String], run_all_tests: F) -> i32 {
    let _steps = init_steps();
    let flags = Flags::parse(args);
    run_all_tests(&flags)
}
pub fn main() -> i32 { main_with(&std::env::args().collect::<Vec<_>>(), |_| 0) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parses_flags() {
        let f = Flags::parse(&["--test-assets-dir=tests/files".into(), "--test-release-dir=bin/5.0".into()]);
        assert_eq!(f.flags_test_asset_dir().unwrap(), "tests/files");
        assert_eq!(f.flags_test_release_dir().unwrap(), "bin/5.0");
    }
    #[test] fn empty_flags_fail() { assert!(Flags::default().flags_test_asset_dir().is_err()); }
    #[test] fn init_order() { assert_eq!(init_steps().0.last(), Some(&"RUN_ALL_TESTS")); }
}
