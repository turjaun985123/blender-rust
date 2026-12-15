//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_memory_pool.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_memory_pool.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 49;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: VMA pool handles modelled as ids";

/// VkStructureType for VkExportMemoryAllocateInfoKHR.
pub const STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO: u32 = 1_000_071_000;
/// External memory handle types (VkExternalMemoryHandleTypeFlagBits).
pub const EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_FD: u32 = 0x1;
pub const EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32: u32 = 0x2;

pub fn vk_external_memory_handle_type() -> u32 {
    if cfg!(windows) {
        EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32
    } else {
        EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_FD
    }
}

/// Export-memory allocate info kept alive for the allocator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportMemoryAllocateInfo {
    pub structure_type: u32,
    pub handle_types: u32,
}
impl Default for ExportMemoryAllocateInfo {
    fn default() -> Self {
        Self {
            structure_type: STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO,
            handle_types: vk_external_memory_handle_type(),
        }
    }
}

/// One allocator memory pool.
#[derive(Clone, Copy, Debug, Default)]
pub struct VkMemoryPool {
    pub info: ExportMemoryAllocateInfo,
    pub pool: u64,
}
impl VkMemoryPool {
    pub fn init(&mut self, pool: u64) {
        self.info = ExportMemoryAllocateInfo::default();
        self.pool = pool;
    }
    pub fn deinit(&mut self) { self.pool = 0; }
    pub fn is_valid(&self) -> bool { self.pool != 0 }
}

/// Pools for externally-shared allocations.
#[derive(Debug, Default)]
pub struct VkMemoryPools {
    pub external_memory_image: VkMemoryPool,
    pub external_memory_pixel_buffer: VkMemoryPool,
}
impl VkMemoryPools {
    pub fn init(&mut self, image_pool: u64, pixel_buffer_pool: u64) {
        self.init_external_memory_image(image_pool);
        self.init_external_memory_pixel_buffer(pixel_buffer_pool);
    }
    fn init_external_memory_image(&mut self, pool: u64) {
        self.external_memory_image.init(pool);
    }
    fn init_external_memory_pixel_buffer(&mut self, pool: u64) {
        self.external_memory_pixel_buffer.init(pool);
    }
    pub fn deinit(&mut self) {
        self.external_memory_image.deinit();
        self.external_memory_pixel_buffer.deinit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pools() {
        let mut pools = VkMemoryPools::default();
        pools.init(1, 2);
        assert!(pools.external_memory_image.is_valid());
        assert_eq!(pools.external_memory_image.info.structure_type,
                   STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO);
        pools.deinit();
        assert!(!pools.external_memory_pixel_buffer.is_valid());
    }
}
