//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_descriptor_pools.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_descriptor_pools.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 99;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: pool creation/reset modelled without Vulkan calls";

/// Capacities mirrored from the header for the implementation side.
pub const POOL_SIZE_DESCRIPTOR_SETS: u32 = 250;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AllocateResult { Success, OutOfPoolMemory, FragmentedPool }

/// Active-pool allocation strategy: try the context pool, on exhaustion
/// discard it to the recycle list and acquire a fresh one, then retry once.
#[derive(Debug, Default)]
pub struct PoolAllocator {
    pub active_handle: u64,
    pub active_sets: u32,
    pub recycled: Vec<u64>,
    next_handle: u64,
    pub allocations: u64,
    pub pool_switches: u64,
}
impl PoolAllocator {
    pub fn new() -> Self { Self { next_handle: 1, ..Self::default() } }
    fn fresh_pool(&mut self) -> u64 {
        if let Some(h) = self.recycled.pop() { return h; }
        let h = self.next_handle;
        self.next_handle += 1;
        h
    }
    pub fn discard_active_pool(&mut self) {
        if self.active_handle != 0 {
            self.recycled.push(self.active_handle);
            self.active_handle = 0;
            self.active_sets = 0;
            self.pool_switches += 1;
        }
    }
    pub fn allocate(&mut self) -> (u64, AllocateResult) {
        if self.active_handle == 0 {
            self.active_handle = self.fresh_pool();
            self.active_sets = 0;
        }
        if self.active_sets >= POOL_SIZE_DESCRIPTOR_SETS {
            self.discard_active_pool();
            self.active_handle = self.fresh_pool();
            self.active_sets = 0;
        }
        self.active_sets += 1;
        self.allocations += 1;
        (self.active_handle, AllocateResult::Success)
    }
    pub fn recycle(&mut self, handle: u64) {
        if handle != 0 && handle != self.active_handle { self.recycled.push(handle); }
    }
    pub fn deinit(&mut self) {
        self.recycled.clear();
        self.active_handle = 0;
        self.active_sets = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switches_when_full() {
        let mut a = PoolAllocator::new();
        for _ in 0..POOL_SIZE_DESCRIPTOR_SETS { a.allocate(); }
        assert_eq!(a.pool_switches, 0);
        a.allocate();
        assert_eq!(a.pool_switches, 1);
        assert_eq!(a.active_sets, 1);
    }
}
