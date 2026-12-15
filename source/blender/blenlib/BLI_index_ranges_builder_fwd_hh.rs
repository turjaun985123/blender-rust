//! Rust port of upstream Blender file `source/blender/blenlib/BLI_index_ranges_builder_fwd.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_index_ranges_builder_fwd.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 15;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Forward declaration: index ranges builder (full definition in the
//! index-ranges-builder module).

/// Opaque forward-declared builder over index type `T`.
#[derive(Clone, Debug, Default)]
pub struct IndexRangesBuilder<T> { pub ranges: Vec<std::ops::Range<T>> }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn placeholder() {
        assert!(IndexRangesBuilder::<i64>::default().ranges.is_empty());
    }
}
