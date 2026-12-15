//! Rust port of upstream Blender file `intern/cycles/kernel/device/gpu/block_sizes.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/gpu/block_sizes.h";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written";

/// Default block sizes: 1024 on HIP, 512 elsewhere (original #ifdef __HIP__).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend { Hip, Other }
pub const GPU_PARALLEL_SORTED_INDEX_INACTIVE_KEY: u32 = !0;
pub const GPU_PARALLEL_SORT_BLOCK_SIZE: u32 = 1024;
impl Backend {
    pub fn active_index_block_size(self) -> u32 { match self { Self::Hip => 1024, Self::Other => 512 } }
    pub fn prefix_sum_block_size(self) -> u32 { self.active_index_block_size() }
    pub fn sorted_index_block_size(self) -> u32 { self.active_index_block_size() }
    pub fn sort_block_size(self) -> u32 { GPU_PARALLEL_SORT_BLOCK_SIZE }
    /// Blocks needed to cover `num_states` at this backend's block size.
    pub fn blocks_for(self, num_states: u32) -> u32 {
        num_states.div_ceil(self.active_index_block_size())
    }
    /// Shared-memory ints for the active-index warp offsets (warps + 1).
    pub fn active_index_shared_ints(self, warp_size: u32) -> u32 {
        self.active_index_block_size() / warp_size.max(1) + 1
    }
}
pub fn is_inactive_key(key: u32) -> bool { key == GPU_PARALLEL_SORTED_INDEX_INACTIVE_KEY }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sizes() {
        assert_eq!(Backend::Hip.active_index_block_size(), 1024);
        assert_eq!(Backend::Other.prefix_sum_block_size(), 512);
        assert_eq!(Backend::Other.blocks_for(513), 2);
        assert!(is_inactive_key(!0));
    }
}
