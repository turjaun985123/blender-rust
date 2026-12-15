//! Rust port of upstream Blender file `source/blender/blenlib/BLI_index_mask_fwd.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_index_mask_fwd.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 23;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Forward declarations: index mask types (full definitions in the
//! index-mask module). Opaque placeholders + aliases, as upstream.

/// Opaque forward-declared index mask.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexMaskImpl { pub indices: Vec<i64> }
/// Opaque forward-declared mask memory arena.
#[derive(Clone, Debug, Default)]
pub struct IndexMaskMemoryImpl { pub buffers: Vec<Vec<i64>> }

pub mod index_mask {
    pub use super::{IndexMaskImpl as IndexMask, IndexMaskMemoryImpl as IndexMaskMemory};
}
pub use index_mask::{IndexMask, IndexMaskMemory};
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn aliases() {
        let mask = IndexMask::default();
        assert!(mask.indices.is_empty());
        let _mem = IndexMaskMemory::default();
    }
}
