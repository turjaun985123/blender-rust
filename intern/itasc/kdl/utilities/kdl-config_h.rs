//! Rust port of upstream Blender file `intern/itasc/kdl/utilities/kdl-config.h`.
//! Upstream commit: 7d892b4e. Build config: KDL_INLINE, frame width 12, index check, equal.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/kdl/utilities/kdl-config.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 36;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Methods are inlined.
pub const KDL_INLINE: bool = true;
/// Column width used for printing frames.
pub const KDL_FRAME_WIDTH: usize = 12;
/// Indices are checked when accessing members.
pub const KDL_INDEX_CHECK: bool = true;
/// Use KDL implementation for == operator (Equal with epsilon).
pub const KDL_USE_EQUAL: bool = true;
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn config() {
        assert!(KDL_INLINE && KDL_INDEX_CHECK && KDL_USE_EQUAL);
        assert_eq!(KDL_FRAME_WIDTH, 12);
    }
}
