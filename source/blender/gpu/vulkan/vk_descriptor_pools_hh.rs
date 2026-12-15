//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_descriptor_pools.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_descriptor_pools.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 78;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Pool capacities, matching the upstream constants.
pub const POOL_SIZE_STORAGE_BUFFER: u32 = 1000;
pub const POOL_SIZE_DESCRIPTOR_SETS: u32 = 250;
pub const POOL_SIZE_STORAGE_IMAGE: u32 = 250;
pub const POOL_SIZE_COMBINED_IMAGE_SAMPLER: u32 = 250;
pub const POOL_SIZE_UNIFORM_BUFFER: u32 = 500;
pub const POOL_SIZE_UNIFORM_TEXEL_BUFFER: u32 = 100;
pub const POOL_SIZE_INPUT_ATTACHMENT: u32 = 100;
pub const POOL_SIZE_ACCELERATION_STRUCTURE: u32 = 100;

/// Descriptor types tracked for capacity accounting (VkDescriptorType values).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DescriptorType {
    Sampler = 0, CombinedImageSampler = 1, SampledImage = 2, StorageImage = 3,
    UniformTexelBuffer = 4, StorageTexelBuffer = 5, UniformBuffer = 6,
    StorageBuffer = 7, UniformBufferDynamic = 8, StorageBufferDynamic = 9,
    InputAttachment = 10, AccelerationStructure = 1_000_150_000,
}
impl DescriptorType {
    pub fn pool_capacity(self) -> u32 {
        match self {
            Self::StorageBuffer | Self::StorageBufferDynamic | Self::StorageTexelBuffer => POOL_SIZE_STORAGE_BUFFER,
            Self::StorageImage | Self::SampledImage => POOL_SIZE_STORAGE_IMAGE,
            Self::CombinedImageSampler | Self::Sampler => POOL_SIZE_COMBINED_IMAGE_SAMPLER,
            Self::UniformBuffer | Self::UniformBufferDynamic => POOL_SIZE_UNIFORM_BUFFER,
            Self::UniformTexelBuffer => POOL_SIZE_UNIFORM_TEXEL_BUFFER,
            Self::InputAttachment => POOL_SIZE_INPUT_ATTACHMENT,
            Self::AccelerationStructure => POOL_SIZE_ACCELERATION_STRUCTURE,
        }
    }
}

/// One descriptor pool with per-type usage counters.
#[derive(Clone, Debug, Default)]
pub struct DescriptorPool {
    pub handle: u64,
    pub sets_allocated: u32,
    pub usage: Vec<(DescriptorType, u32)>,
}
impl DescriptorPool {
    pub fn new(handle: u64) -> Self { Self { handle, ..Self::default() } }
    pub fn used(&self, ty: DescriptorType) -> u32 {
        self.usage.iter().find(|(t, _)| *t == ty).map(|(_, n)| *n).unwrap_or(0)
    }
    pub fn can_allocate(&self, needs: &[(DescriptorType, u32)]) -> bool {
        if self.sets_allocated >= POOL_SIZE_DESCRIPTOR_SETS { return false; }
        needs.iter().all(|(ty, n)| self.used(*ty) + n <= ty.pool_capacity())
    }
    pub fn allocate(&mut self, needs: &[(DescriptorType, u32)]) -> bool {
        if !self.can_allocate(needs) { return false; }
        self.sets_allocated += 1;
        for (ty, n) in needs {
            if let Some(entry) = self.usage.iter_mut().find(|(t, _)| t == ty) {
                entry.1 += n;
            } else {
                self.usage.push((*ty, *n));
            }
        }
        true
    }
    pub fn reset(&mut self) { self.sets_allocated = 0; self.usage.clear(); }
}

/// Pool manager: one active pool per context plus a recycled list.
#[derive(Debug, Default)]
pub struct VkDescriptorPools {
    recycled: Vec<DescriptorPool>,
    next_handle: u64,
    pub created: u64,
    pub destroyed: u64,
}
impl VkDescriptorPools {
    pub fn new() -> Self { Self { next_handle: 1, ..Self::default() } }
    pub fn acquire_pool(&mut self) -> DescriptorPool {
        if let Some(mut pool) = self.recycled.pop() {
            pool.reset();
            return pool;
        }
        self.created += 1;
        let handle = self.next_handle;
        self.next_handle += 1;
        DescriptorPool::new(handle)
    }
    pub fn recycle(&mut self, pool: DescriptorPool) {
        if pool.handle != 0 { self.recycled.push(pool); }
    }
    pub fn recycled_count(&self) -> usize { self.recycled.len() }
    pub fn deinit(&mut self) {
        self.destroyed += self.recycled.len() as u64;
        self.recycled.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capacities() {
        assert_eq!(DescriptorType::UniformBuffer.pool_capacity(), 500);
        let mut p = DescriptorPool::new(1);
        assert!(p.allocate(&[(DescriptorType::UniformBuffer, 500)]));
        assert!(!p.allocate(&[(DescriptorType::UniformBuffer, 1)]));
    }
    #[test]
    fn recycle_reuses() {
        let mut pools = VkDescriptorPools::new();
        let pool = pools.acquire_pool();
        let handle = pool.handle;
        pools.recycle(pool);
        assert_eq!(pools.acquire_pool().handle, handle);
        assert_eq!(pools.created, 1);
    }
}
