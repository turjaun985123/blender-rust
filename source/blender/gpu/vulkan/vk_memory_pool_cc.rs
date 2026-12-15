//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_memory_pool.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_memory_pool.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 104;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: pool creation parameters modelled; no VMA calls";

/// Allocation usage flags (VMA-style categories).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryUsage { GpuOnly, CpuToGpu, GpuToCpu, CpuCopy }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoolCreateParams {
    pub usage: MemoryUsage,
    pub export_memory: bool,
    pub dedicated: bool,
    pub block_size: u64,
}

/// Parameters for the external-memory image pool.
pub fn external_memory_image_params() -> PoolCreateParams {
    PoolCreateParams { usage: MemoryUsage::GpuOnly, export_memory: true, dedicated: true, block_size: 0 }
}
/// Parameters for the external-memory pixel-buffer pool (host visible).
pub fn external_memory_pixel_buffer_params() -> PoolCreateParams {
    PoolCreateParams { usage: MemoryUsage::CpuToGpu, export_memory: true, dedicated: true, block_size: 0 }
}

/// Pool lifecycle accounting.
#[derive(Debug, Default)]
pub struct MemoryPoolsImpl {
    pub image_pool: u64,
    pub pixel_buffer_pool: u64,
    pub created: u64,
    pub destroyed: u64,
    next: u64,
}
impl MemoryPoolsImpl {
    pub fn new() -> Self { Self { next: 1, ..Self::default() } }
    fn create(&mut self) -> u64 {
        let handle = self.next;
        self.next += 1;
        self.created += 1;
        handle
    }
    pub fn init(&mut self, external_memory_supported: bool) {
        if !external_memory_supported { return; }
        self.image_pool = self.create();
        self.pixel_buffer_pool = self.create();
    }
    pub fn deinit(&mut self) {
        for pool in [&mut self.image_pool, &mut self.pixel_buffer_pool] {
            if *pool != 0 {
                self.destroyed += 1;
                *pool = 0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle() {
        let mut pools = MemoryPoolsImpl::new();
        pools.init(false);
        assert_eq!(pools.created, 0);
        pools.init(true);
        assert_eq!(pools.created, 2);
        pools.deinit();
        assert_eq!(pools.destroyed, 2);
        assert!(external_memory_image_params().export_memory);
    }
}
