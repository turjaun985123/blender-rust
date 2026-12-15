//! Rust port of upstream Blender file `source/blender/blenlib/BLI_memory_counter_fwd.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_memory_counter_fwd.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 23;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Forward declarations: memory counter types (full definitions in the
//! memory-counter module).

#[derive(Clone, Debug, Default)]
pub struct MemoryCountImpl { pub total_bytes: i64 }
#[derive(Debug)]
pub struct MemoryCounterImpl<'a> { pub count: &'a mut MemoryCountImpl }

pub mod memory_counter {
    pub use super::{MemoryCountImpl as MemoryCount, MemoryCounterImpl as MemoryCounter};
}
pub use memory_counter::{MemoryCount, MemoryCounter};
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn aliases() {
        let mut count = MemoryCount::default();
        let counter = MemoryCounter { count: &mut count };
        counter.count.total_bytes = 8;
        assert_eq!(count.total_bytes, 8);
    }
}
