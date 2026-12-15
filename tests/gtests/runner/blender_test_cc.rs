//! Rust transcription of upstream `tests/gtests/runner/blender_test.cc`.
//!
//! The original file is intentionally left blank: CMake needs a source
//! file for each executable, but the `blender_test` runner comprises only
//! statically linked library files, including its `main` function (from
//! the testing library). See `source/blender/blenkernel/CMakeLists.txt`
//! for how unit tests join the runner. Accordingly, this module defines
//! no entry point of its own.

pub const ORIGINAL_PATH: &str = "tests/gtests/runner/blender_test.cc";
pub const ORIGINAL_LINES: u32 = 10;
pub const STATUS: &str = "written";

/// The runner's `main` comes from the statically linked testing library,
/// not from this file.
pub const MAIN_PROVIDED_BY: &str = "bf_testing_main";

/// This translation unit contributes no symbols.
pub const CONTRIBUTED_SYMBOLS: &[&str] = &[];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intentionally_blank() {
        assert!(CONTRIBUTED_SYMBOLS.is_empty());
        assert_eq!(MAIN_PROVIDED_BY, "bf_testing_main");
    }
}
