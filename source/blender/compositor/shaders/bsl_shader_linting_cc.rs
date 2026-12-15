//! Linting translation unit listing the BSL shader headers it includes.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/bsl_shader_linting.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 13;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// BSL shader headers compiled together purely to lint their syntax and to
/// give IDE integration; the unit itself defines no behaviour.
pub const LINTED_HEADERS: &[&str] = &[
    "compositor_downsampled_gaussian_downsample.bsl.hh",
    "compositor_downsampled_gaussian_filter.bsl.hh",
    "compositor_downsampled_gaussian_reconstruct.bsl.hh",
];

/// The linting unit's entry point: intentionally empty.
pub fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headers_listed() {
        assert_eq!(LINTED_HEADERS.len(), 3);
        main();
    }
}
