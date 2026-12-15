//! Rust equivalent of upstream `extern/vulkan_memory_allocator/vk_mem_alloc.h`
//! (Vulkan Memory Allocator 3.3.0, MIT, AMD): a suballocator that carves
//! large `VkDeviceMemory` blocks into many allocations, choosing memory
//! types from usage hints, with custom pools, a linear algorithm, dedicated
//! allocations, defragmentation, statistics/JSON dump and a virtual
//! (address-space-only) allocator.
//!
//! Self-contained: Vulkan itself is represented by local stand-in types and
//! the [`VulkanBackend`] trait, so the allocation algorithms run (and are
//! testable) without a driver. [`InMemoryBackend`] is a deterministic fake
//! device. No upstream code or comments are reproduced; flag values, enum
//! values and heuristics were verified against the header.

use std::collections::{BTreeMap, HashMap};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/vulkan_memory_allocator/vk_mem_alloc.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 19530;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: real Vulkan FFI/driver calls replaced by VulkanBackend trait + in-memory fake; Win32 external-memory handle, volk function import, pNext chains and debug margin/corruption magic bytes omitted; mapped data materialised as host Vec in the fake backend";

pub const VMA_VERSION_MAJOR: u32 = 3;
pub const VMA_VERSION_MINOR: u32 = 3;
pub const VMA_VERSION_PATCH: u32 = 0;
/// Default block size carved from a large heap (256 MiB).
pub const VMA_DEFAULT_LARGE_HEAP_BLOCK_SIZE: u64 = 256 * 1024 * 1024;
/// Heaps at or below this size get blocks of heap_size/8.
pub const VMA_SMALL_HEAP_MAX_SIZE: u64 = 1024 * 1024 * 1024;
pub const VK_MAX_MEMORY_TYPES: usize = 32;
pub const VK_MAX_MEMORY_HEAPS: usize = 16;
pub const VK_WHOLE_SIZE: u64 = u64::MAX;

// ---------------------------------------------------------------------------
// Stand-in Vulkan types (values match vulkan_core.h).
// ---------------------------------------------------------------------------
pub type VkDeviceSize = u64;
pub type VkFlags = u32;
pub type VkBool32 = u32;
pub const VK_TRUE: VkBool32 = 1;
pub const VK_FALSE: VkBool32 = 0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum VkResult {
    Success = 0,
    NotReady = 1,
    Timeout = 2,
    EventSet = 3,
    EventReset = 4,
    Incomplete = 5,
    ErrorOutOfHostMemory = -1,
    ErrorOutOfDeviceMemory = -2,
    ErrorInitializationFailed = -3,
    ErrorDeviceLost = -4,
    ErrorMemoryMapFailed = -5,
    ErrorLayerNotPresent = -6,
    ErrorExtensionNotPresent = -7,
    ErrorFeatureNotPresent = -8,
    ErrorIncompatibleDriver = -9,
    ErrorTooManyObjects = -10,
    ErrorFormatNotSupported = -11,
    ErrorFragmentedPool = -12,
    ErrorUnknown = -13,
}
impl VkResult {
    pub fn is_success(self) -> bool { (self as i32) >= 0 }
}
pub type VkError = VkResult;
pub type VmaResult<T> = Result<T, VkResult>;

macro_rules! handle {
    ($name:ident) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
        pub struct $name(pub u64);
        impl $name {
            pub const NULL: Self = Self(0);
            pub fn is_null(self) -> bool { self.0 == 0 }
        }
    };
}
handle!(VkInstance);
handle!(VkPhysicalDevice);
handle!(VkDevice);
handle!(VkDeviceMemory);
handle!(VkBuffer);
handle!(VkImage);
handle!(VmaPool);
handle!(VmaAllocation);
handle!(VmaVirtualBlock);
handle!(VmaVirtualAllocation);

pub mod vk_mem_prop {
    pub const DEVICE_LOCAL: u32 = 0x0000_0001;
    pub const HOST_VISIBLE: u32 = 0x0000_0002;
    pub const HOST_COHERENT: u32 = 0x0000_0004;
    pub const HOST_CACHED: u32 = 0x0000_0008;
    pub const LAZILY_ALLOCATED: u32 = 0x0000_0010;
    pub const PROTECTED: u32 = 0x0000_0020;
    pub const DEVICE_COHERENT_AMD: u32 = 0x0000_0040;
    pub const DEVICE_UNCACHED_AMD: u32 = 0x0000_0080;
    pub const RDMA_CAPABLE_NV: u32 = 0x0000_0100;
}
pub mod vk_heap {
    pub const DEVICE_LOCAL: u32 = 0x0000_0001;
    pub const MULTI_INSTANCE: u32 = 0x0000_0002;
}
pub mod vk_buffer_usage {
    pub const TRANSFER_SRC: u64 = 0x0000_0001;
    pub const TRANSFER_DST: u64 = 0x0000_0002;
    pub const UNIFORM_TEXEL: u64 = 0x0000_0004;
    pub const STORAGE_TEXEL: u64 = 0x0000_0008;
    pub const UNIFORM: u64 = 0x0000_0010;
    pub const STORAGE: u64 = 0x0000_0020;
    pub const INDEX: u64 = 0x0000_0040;
    pub const VERTEX: u64 = 0x0000_0080;
    pub const INDIRECT: u64 = 0x0000_0100;
    pub const SHADER_DEVICE_ADDRESS: u64 = 0x0002_0000;
}
pub mod vk_image_usage {
    pub const TRANSFER_SRC: u32 = 0x0000_0001;
    pub const TRANSFER_DST: u32 = 0x0000_0002;
    pub const SAMPLED: u32 = 0x0000_0004;
    pub const STORAGE: u32 = 0x0000_0008;
    pub const COLOR_ATTACHMENT: u32 = 0x0000_0010;
    pub const DEPTH_STENCIL_ATTACHMENT: u32 = 0x0000_0020;
    pub const TRANSIENT_ATTACHMENT: u32 = 0x0000_0040;
    pub const INPUT_ATTACHMENT: u32 = 0x0000_0080;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct VkMemoryType { pub property_flags: u32, pub heap_index: u32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct VkMemoryHeap { pub size: VkDeviceSize, pub flags: u32 }
#[derive(Clone, Debug)]
pub struct VkPhysicalDeviceMemoryProperties {
    pub memory_types: [VkMemoryType; VK_MAX_MEMORY_TYPES],
    pub memory_type_count: u32,
    pub memory_heaps: [VkMemoryHeap; VK_MAX_MEMORY_HEAPS],
    pub memory_heap_count: u32,
}
impl Default for VkPhysicalDeviceMemoryProperties {
    fn default() -> Self {
        Self { memory_types: [VkMemoryType::default(); VK_MAX_MEMORY_TYPES], memory_type_count: 0,
               memory_heaps: [VkMemoryHeap::default(); VK_MAX_MEMORY_HEAPS], memory_heap_count: 0 }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct VkPhysicalDeviceLimits {
    pub max_memory_allocation_count: u32,
    pub buffer_image_granularity: VkDeviceSize,
    pub non_coherent_atom_size: VkDeviceSize,
    pub max_image_dimension_2d: u32,
}
impl Default for VkPhysicalDeviceLimits {
    fn default() -> Self { Self { max_memory_allocation_count: 4096, buffer_image_granularity: 1,
        non_coherent_atom_size: 64, max_image_dimension_2d: 16384 } }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u32)]
pub enum VkPhysicalDeviceType { Other = 0, IntegratedGpu = 1, DiscreteGpu = 2, VirtualGpu = 3, Cpu = 4 }
#[derive(Clone, Debug)]
pub struct VkPhysicalDeviceProperties {
    pub api_version: u32, pub driver_version: u32, pub vendor_id: u32, pub device_id: u32,
    pub device_type: VkPhysicalDeviceType, pub device_name: String, pub limits: VkPhysicalDeviceLimits,
}
impl Default for VkPhysicalDeviceProperties {
    fn default() -> Self { Self { api_version: (1 << 22) | (2 << 12), driver_version: 0, vendor_id: 0,
        device_id: 0, device_type: VkPhysicalDeviceType::DiscreteGpu,
        device_name: String::new(), limits: VkPhysicalDeviceLimits::default() } }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct VkMemoryRequirements {
    pub size: VkDeviceSize, pub alignment: VkDeviceSize, pub memory_type_bits: u32,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u32)]
pub enum VkImageTiling { Optimal = 0, Linear = 1 }
#[derive(Clone, Copy, Debug)]
pub struct VkExtent3D { pub width: u32, pub height: u32, pub depth: u32 }
#[derive(Clone, Copy, Debug)]
pub struct VkBufferCreateInfo {
    pub size: VkDeviceSize, pub usage: u64, pub sharing_mode_exclusive: bool,
}
impl Default for VkBufferCreateInfo {
    fn default() -> Self { Self { size: 0, usage: 0, sharing_mode_exclusive: true } }
}
#[derive(Clone, Copy, Debug)]
pub struct VkImageCreateInfo {
    pub format: u32, pub extent: VkExtent3D, pub mip_levels: u32, pub array_layers: u32,
    pub samples: u32, pub tiling: VkImageTiling, pub usage: u32,
}
impl Default for VkImageCreateInfo {
    fn default() -> Self { Self { format: 44, extent: VkExtent3D { width: 1, height: 1, depth: 1 },
        mip_levels: 1, array_layers: 1, samples: 1, tiling: VkImageTiling::Optimal, usage: 0 } }
}

// ---------------------------------------------------------------------------
// VMA public enums / flags (values verified against the header).
// ---------------------------------------------------------------------------
pub mod allocator_create {
    pub const EXTERNALLY_SYNCHRONIZED: u32 = 0x0000_0001;
    pub const KHR_DEDICATED_ALLOCATION: u32 = 0x0000_0002;
    pub const KHR_BIND_MEMORY2: u32 = 0x0000_0004;
    pub const EXT_MEMORY_BUDGET: u32 = 0x0000_0008;
    pub const AMD_DEVICE_COHERENT_MEMORY: u32 = 0x0000_0010;
    pub const BUFFER_DEVICE_ADDRESS: u32 = 0x0000_0020;
    pub const EXT_MEMORY_PRIORITY: u32 = 0x0000_0040;
    pub const KHR_MAINTENANCE4: u32 = 0x0000_0080;
    pub const KHR_MAINTENANCE5: u32 = 0x0000_0100;
    pub const KHR_EXTERNAL_MEMORY_WIN32: u32 = 0x0000_0200;
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u32)]
pub enum VmaMemoryUsage {
    Unknown = 0, GpuOnly = 1, CpuOnly = 2, CpuToGpu = 3, GpuToCpu = 4,
    CpuCopy = 5, GpuLazilyAllocated = 6, Auto = 7, AutoPreferDevice = 8, AutoPreferHost = 9,
}
pub mod allocation_create {
    pub const DEDICATED_MEMORY: u32 = 0x0000_0001;
    pub const NEVER_ALLOCATE: u32 = 0x0000_0002;
    pub const MAPPED: u32 = 0x0000_0004;
    pub const USER_DATA_COPY_STRING: u32 = 0x0000_0020;
    pub const UPPER_ADDRESS: u32 = 0x0000_0040;
    pub const DONT_BIND: u32 = 0x0000_0080;
    pub const WITHIN_BUDGET: u32 = 0x0000_0100;
    pub const CAN_ALIAS: u32 = 0x0000_0200;
    pub const HOST_ACCESS_SEQUENTIAL_WRITE: u32 = 0x0000_0400;
    pub const HOST_ACCESS_RANDOM: u32 = 0x0000_0800;
    pub const HOST_ACCESS_ALLOW_TRANSFER_INSTEAD: u32 = 0x0000_1000;
    pub const STRATEGY_MIN_MEMORY: u32 = 0x0001_0000;
    pub const STRATEGY_MIN_TIME: u32 = 0x0002_0000;
    pub const STRATEGY_MIN_OFFSET: u32 = 0x0004_0000;
    pub const STRATEGY_BEST_FIT: u32 = STRATEGY_MIN_MEMORY;
    pub const STRATEGY_FIRST_FIT: u32 = STRATEGY_MIN_TIME;
    pub const STRATEGY_MASK: u32 = STRATEGY_MIN_MEMORY | STRATEGY_MIN_TIME | STRATEGY_MIN_OFFSET;
}
pub mod pool_create {
    pub const IGNORE_BUFFER_IMAGE_GRANULARITY: u32 = 0x0000_0002;
    pub const LINEAR_ALGORITHM: u32 = 0x0000_0004;
    pub const ALGORITHM_MASK: u32 = LINEAR_ALGORITHM;
}
pub mod defragmentation_flag {
    pub const ALGORITHM_FAST: u32 = 0x1;
    pub const ALGORITHM_BALANCED: u32 = 0x2;
    pub const ALGORITHM_FULL: u32 = 0x4;
    pub const ALGORITHM_EXTENSIVE: u32 = 0x8;
    pub const ALGORITHM_MASK: u32 = 0xF;
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u32)]
pub enum VmaDefragmentationMoveOperation { Copy = 0, Ignore = 1, Destroy = 2 }
pub mod virtual_block_create {
    pub const LINEAR_ALGORITHM: u32 = 0x0000_0001;
    pub const ALGORITHM_MASK: u32 = LINEAR_ALGORITHM;
}
pub mod virtual_allocation_create {
    pub const UPPER_ADDRESS: u32 = super::allocation_create::UPPER_ADDRESS;
    pub const STRATEGY_MIN_MEMORY: u32 = super::allocation_create::STRATEGY_MIN_MEMORY;
    pub const STRATEGY_MIN_TIME: u32 = super::allocation_create::STRATEGY_MIN_TIME;
    pub const STRATEGY_MIN_OFFSET: u32 = super::allocation_create::STRATEGY_MIN_OFFSET;
    pub const STRATEGY_MASK: u32 = super::allocation_create::STRATEGY_MASK;
}
/// Internal classification used for buffer/image granularity separation.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(u32)]
pub enum VmaSuballocationType {
    Free = 0, Unknown = 1, Buffer = 2, ImageUnknown = 3, ImageLinear = 4, ImageOptimal = 5,
}
impl VmaSuballocationType {
    pub fn name(self) -> &'static str {
        ["FREE", "UNKNOWN", "BUFFER", "IMAGE_UNKNOWN", "IMAGE_LINEAR", "IMAGE_OPTIMAL"][self as usize]
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VmaCacheOperation { Flush, Invalidate }

// ---------------------------------------------------------------------------
// Public create-info / info / statistics structs.
// ---------------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct VmaAllocatorCreateInfo {
    pub flags: u32,
    pub physical_device: VkPhysicalDevice,
    pub device: VkDevice,
    pub preferred_large_heap_block_size: VkDeviceSize,
    pub heap_size_limits: Vec<VkDeviceSize>, // per heap; empty = no limit
    pub instance: VkInstance,
    pub vulkan_api_version: u32,
    /// Stand-ins for what vkGetPhysicalDevice* would return.
    pub physical_device_properties: VkPhysicalDeviceProperties,
    pub memory_properties: VkPhysicalDeviceMemoryProperties,
}
impl Default for VmaAllocatorCreateInfo {
    fn default() -> Self { Self { flags: 0, physical_device: VkPhysicalDevice::NULL,
        device: VkDevice::NULL, preferred_large_heap_block_size: 0, heap_size_limits: Vec::new(),
        instance: VkInstance::NULL, vulkan_api_version: (1 << 22) | (2 << 12),
        physical_device_properties: VkPhysicalDeviceProperties::default(),
        memory_properties: VkPhysicalDeviceMemoryProperties::default() } }
}
#[derive(Clone, Copy, Debug)]
pub struct VmaAllocatorInfo {
    pub instance: VkInstance, pub physical_device: VkPhysicalDevice, pub device: VkDevice,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VmaStatistics {
    pub block_count: u32, pub allocation_count: u32,
    pub block_bytes: VkDeviceSize, pub allocation_bytes: VkDeviceSize,
}
#[derive(Clone, Copy, Debug)]
pub struct VmaDetailedStatistics {
    pub statistics: VmaStatistics, pub unused_range_count: u32,
    pub allocation_size_min: VkDeviceSize, pub allocation_size_max: VkDeviceSize,
    pub unused_range_size_min: VkDeviceSize, pub unused_range_size_max: VkDeviceSize,
}
impl Default for VmaDetailedStatistics {
    fn default() -> Self { Self { statistics: VmaStatistics::default(), unused_range_count: 0,
        allocation_size_min: VkDeviceSize::MAX, allocation_size_max: 0,
        unused_range_size_min: VkDeviceSize::MAX, unused_range_size_max: 0 } }
}
impl VmaDetailedStatistics {
    fn finish(mut self) -> Self {
        if self.statistics.allocation_count == 0 { self.allocation_size_min = 0; }
        if self.unused_range_count == 0 { self.unused_range_size_min = 0; }
        self
    }
    fn add_alloc(&mut self, size: u64) {
        self.statistics.allocation_count += 1;
        self.statistics.allocation_bytes += size;
        self.allocation_size_min = self.allocation_size_min.min(size);
        self.allocation_size_max = self.allocation_size_max.max(size);
    }
    fn add_unused(&mut self, size: u64) {
        if size == 0 { return; }
        self.unused_range_count += 1;
        self.unused_range_size_min = self.unused_range_size_min.min(size);
        self.unused_range_size_max = self.unused_range_size_max.max(size);
    }
    fn merge(&mut self, o: &VmaDetailedStatistics) {
        self.statistics.block_count += o.statistics.block_count;
        self.statistics.block_bytes += o.statistics.block_bytes;
        // allocation/unused aggregates re-derived by caller via ranges; here
        // merge counts/sizes directly:
        self.statistics.allocation_count += o.statistics.allocation_count;
        self.statistics.allocation_bytes += o.statistics.allocation_bytes;
        if o.statistics.allocation_count > 0 {
            self.allocation_size_min = self.allocation_size_min.min(o.allocation_size_min);
            self.allocation_size_max = self.allocation_size_max.max(o.allocation_size_max);
        }
        self.unused_range_count += o.unused_range_count;
        if o.unused_range_count > 0 {
            self.unused_range_size_min = self.unused_range_size_min.min(o.unused_range_size_min);
            self.unused_range_size_max = self.unused_range_size_max.max(o.unused_range_size_max);
        }
    }
}
#[derive(Clone, Debug)]
pub struct VmaTotalStatistics {
    pub memory_type: [VmaDetailedStatistics; VK_MAX_MEMORY_TYPES],
    pub memory_heap: [VmaDetailedStatistics; VK_MAX_MEMORY_HEAPS],
    pub total: VmaDetailedStatistics,
}
impl Default for VmaTotalStatistics {
    fn default() -> Self { Self { memory_type: [VmaDetailedStatistics::default(); VK_MAX_MEMORY_TYPES],
        memory_heap: [VmaDetailedStatistics::default(); VK_MAX_MEMORY_HEAPS],
        total: VmaDetailedStatistics::default() } }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct VmaBudget {
    pub statistics: VmaStatistics, pub usage: VkDeviceSize, pub budget: VkDeviceSize,
}
#[derive(Clone, Copy, Debug)]
pub struct VmaAllocationCreateInfo {
    pub flags: u32, pub usage: VmaMemoryUsage,
    pub required_flags: u32, pub preferred_flags: u32,
    pub memory_type_bits: u32, pub pool: VmaPool,
    pub user_data: usize, pub priority: f32,
}
impl Default for VmaAllocationCreateInfo {
    fn default() -> Self { Self { flags: 0, usage: VmaMemoryUsage::Unknown, required_flags: 0,
        preferred_flags: 0, memory_type_bits: 0, pool: VmaPool::NULL, user_data: 0, priority: 0.5 } }
}
#[derive(Clone, Copy, Debug)]
pub struct VmaPoolCreateInfo {
    pub memory_type_index: u32, pub flags: u32, pub block_size: VkDeviceSize,
    pub min_block_count: usize, pub max_block_count: usize, pub priority: f32,
    pub min_allocation_alignment: VkDeviceSize,
}
impl Default for VmaPoolCreateInfo {
    fn default() -> Self { Self { memory_type_index: 0, flags: 0, block_size: 0,
        min_block_count: 0, max_block_count: 0, priority: 0.5, min_allocation_alignment: 0 } }
}
#[derive(Clone, Debug, Default)]
pub struct VmaAllocationInfo {
    pub memory_type: u32, pub device_memory: VkDeviceMemory,
    pub offset: VkDeviceSize, pub size: VkDeviceSize,
    pub mapped: bool, pub user_data: usize, pub name: Option<String>,
}
#[derive(Clone, Debug, Default)]
pub struct VmaAllocationInfo2 {
    pub allocation_info: VmaAllocationInfo, pub block_size: VkDeviceSize, pub dedicated_memory: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct VmaDefragmentationInfo {
    pub flags: u32, pub pool: VmaPool,
    pub max_bytes_per_pass: VkDeviceSize, pub max_allocations_per_pass: u32,
}
impl Default for VmaDefragmentationInfo {
    fn default() -> Self { Self { flags: defragmentation_flag::ALGORITHM_BALANCED,
        pool: VmaPool::NULL, max_bytes_per_pass: 0, max_allocations_per_pass: 0 } }
}
#[derive(Clone, Copy, Debug)]
pub struct VmaDefragmentationMove {
    pub operation: VmaDefragmentationMoveOperation,
    pub src_allocation: VmaAllocation, pub dst_tmp_allocation: VmaAllocation,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct VmaDefragmentationStats {
    pub bytes_moved: VkDeviceSize, pub bytes_freed: VkDeviceSize,
    pub allocations_moved: u32, pub device_memory_blocks_freed: u32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct VmaVirtualBlockCreateInfo { pub size: VkDeviceSize, pub flags: u32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct VmaVirtualAllocationCreateInfo {
    pub size: VkDeviceSize, pub alignment: VkDeviceSize, pub flags: u32, pub user_data: usize,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct VmaVirtualAllocationInfo {
    pub offset: VkDeviceSize, pub size: VkDeviceSize, pub user_data: usize,
}

// ---------------------------------------------------------------------------
// Small helpers (align / granularity / memory preferences).
// ---------------------------------------------------------------------------
pub fn vma_align_up(value: u64, alignment: u64) -> u64 {
    if alignment <= 1 { value } else { (value + alignment - 1) & !(alignment - 1) }
}
pub fn vma_align_down(value: u64, alignment: u64) -> u64 {
    if alignment <= 1 { value } else { value & !(alignment - 1) }
}
pub fn vma_is_pow2(v: u64) -> bool { v != 0 && v & (v - 1) == 0 }

/// True when two suballocation kinds must be separated by
/// `bufferImageGranularity` (buffer/linear vs optimal image; unknown is
/// conservative).
pub fn vma_is_buffer_image_granularity_conflict(
    a: VmaSuballocationType, b: VmaSuballocationType) -> bool {
    use VmaSuballocationType::*;
    let (a, b) = if a > b { (b, a) } else { (a, b) };
    match a {
        Free => false,
        Unknown => true,
        Buffer => matches!(b, ImageUnknown | ImageOptimal),
        ImageUnknown => matches!(b, ImageUnknown | ImageLinear | ImageOptimal),
        ImageLinear => b == ImageOptimal,
        ImageOptimal => false,
    }
}

/// Whether resource A (ending before B starts) shares a granularity page
/// with B.
pub fn vma_is_on_same_page(a_offset: u64, a_size: u64, b_offset: u64, page_size: u64) -> bool {
    if a_size == 0 || page_size <= 1 { return false; }
    let a_end_page = (a_offset + a_size - 1) & !(page_size - 1);
    let b_start_page = b_offset & !(page_size - 1);
    a_end_page == b_start_page
}

struct MemoryPreferences { required: u32, preferred: u32, not_preferred: u32 }

/// Translate usage + host-access flags into required/preferred property
/// flags, following the upstream preference table (simplified AUTO branch).
fn find_memory_preferences(integrated: bool, info: &VmaAllocationCreateInfo,
                           host_access: bool) -> Option<MemoryPreferences> {
    use vk_mem_prop::*;
    let mut required = info.required_flags;
    let mut preferred = info.preferred_flags;
    let mut not_preferred = 0u32;
    match info.usage {
        VmaMemoryUsage::Unknown => {}
        VmaMemoryUsage::GpuOnly => {
            if !integrated || preferred & HOST_VISIBLE == 0 { preferred |= DEVICE_LOCAL; }
        }
        VmaMemoryUsage::CpuOnly => { required |= HOST_VISIBLE | HOST_COHERENT; }
        VmaMemoryUsage::CpuToGpu => {
            required |= HOST_VISIBLE;
            if !integrated || preferred & HOST_VISIBLE == 0 { preferred |= DEVICE_LOCAL; }
        }
        VmaMemoryUsage::GpuToCpu => { required |= HOST_VISIBLE; preferred |= HOST_CACHED; }
        VmaMemoryUsage::CpuCopy => { not_preferred |= DEVICE_LOCAL; }
        VmaMemoryUsage::GpuLazilyAllocated => { required |= LAZILY_ALLOCATED; }
        VmaMemoryUsage::Auto | VmaMemoryUsage::AutoPreferDevice | VmaMemoryUsage::AutoPreferHost => {
            let seq_write = info.flags & allocation_create::HOST_ACCESS_SEQUENTIAL_WRITE != 0;
            let random = info.flags & allocation_create::HOST_ACCESS_RANDOM != 0;
            if seq_write || random || host_access {
                required |= HOST_VISIBLE;
                if random { preferred |= HOST_CACHED; }
                if info.usage == VmaMemoryUsage::AutoPreferDevice {
                    preferred |= DEVICE_LOCAL;
                } else if info.usage == VmaMemoryUsage::AutoPreferHost {
                    not_preferred |= DEVICE_LOCAL;
                }
            } else {
                // Device-only access: prefer device-local, avoid host-cached.
                preferred |= DEVICE_LOCAL;
                not_preferred |= HOST_CACHED;
                if info.flags & allocation_create::HOST_ACCESS_ALLOW_TRANSFER_INSTEAD != 0 {
                    // Transfer staging can substitute for host access.
                    preferred |= HOST_VISIBLE;
                }
            }
        }
    }
    if required & LAZILY_ALLOCATED != 0 && required & HOST_VISIBLE != 0 { return None; }
    Some(MemoryPreferences { required, preferred, not_preferred })
}

// ---------------------------------------------------------------------------
// Block metadata: suballocation list with TLSF-style segregated free index,
// or the linear (stack / double-stack / ring) algorithm.
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, Debug)]
pub struct VmaSuballocation {
    pub offset: VkDeviceSize, pub size: VkDeviceSize,
    pub alloc_type: VmaSuballocationType,
    pub allocation: u64, // 0 = free range
    pub upper: bool,     // linear algorithm: grown from the top
}
impl VmaSuballocation {
    pub fn is_free(&self) -> bool { self.allocation == 0 }
    pub fn end(&self) -> u64 { self.offset + self.size }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VmaBlockAlgorithm { Tlsf, Linear }

pub struct VmaBlockMetadata {
    pub size: VkDeviceSize,
    pub algorithm: VmaBlockAlgorithm,
    pub granularity: VkDeviceSize, // bufferImageGranularity (1 = disabled)
    suballocations: Vec<VmaSuballocation>, // sorted by offset, tiling [0,size) for TLSF
    /// Segregated free-range index keyed by (size, offset): the TLSF bins,
    /// flattened into an ordered map (best-fit = first sufficient key).
    free_by_size: BTreeMap<(u64, u64), ()>,
    sum_free: u64,
    allocation_count: u32,
}
impl VmaBlockMetadata {
    pub fn new(size: u64, algorithm: VmaBlockAlgorithm, granularity: u64) -> Self {
        let mut m = Self { size, algorithm, granularity: granularity.max(1),
            suballocations: Vec::new(), free_by_size: BTreeMap::new(),
            sum_free: size, allocation_count: 0 };
        if algorithm == VmaBlockAlgorithm::Tlsf && size > 0 {
            m.suballocations.push(VmaSuballocation { offset: 0, size,
                alloc_type: VmaSuballocationType::Free, allocation: 0, upper: false });
            m.rebuild_free_index();
        }
        m
    }
    pub fn sum_free_size(&self) -> u64 { self.sum_free }
    pub fn allocation_count(&self) -> u32 { self.allocation_count }
    pub fn is_empty(&self) -> bool { self.allocation_count == 0 }
    pub fn suballocations(&self) -> &[VmaSuballocation] { &self.suballocations }

    fn rebuild_free_index(&mut self) {
        self.free_by_size.clear();
        for s in &self.suballocations {
            if s.is_free() && s.size > 0 { self.free_by_size.insert((s.size, s.offset), ()); }
        }
    }

    /// Candidate placement inside free range `s`: returns aligned offset if
    /// `size` fits, honouring granularity conflicts with neighbours.
    fn placement(&self, idx: usize, size: u64, alignment: u64,
                 alloc_type: VmaSuballocationType, upper: bool) -> Option<u64> {
        let s = self.suballocations[idx];
        if s.size < size { return None; }
        let mut offset = if upper {
            vma_align_down(s.end() - size, alignment)
        } else {
            vma_align_up(s.offset, alignment)
        };
        if self.granularity > 1 {
            // Previous live neighbour sharing a page and conflicting:
            // push to the next granularity boundary.
            if idx > 0 {
                let prev = self.suballocations[idx - 1];
                if !prev.is_free()
                    && vma_is_buffer_image_granularity_conflict(prev.alloc_type, alloc_type)
                    && vma_is_on_same_page(prev.offset, prev.size, offset, self.granularity) {
                    offset = vma_align_up(offset, self.granularity);
                    offset = vma_align_up(offset, alignment);
                }
            }
            // Next live neighbour: our end must not share its first page.
            if idx + 1 < self.suballocations.len() {
                let next = self.suballocations[idx + 1];
                if !next.is_free()
                    && vma_is_buffer_image_granularity_conflict(alloc_type, next.alloc_type)
                    && vma_is_on_same_page(offset, size, next.offset, self.granularity) {
                    return None;
                }
            }
        }
        if offset < s.offset || offset + size > s.end() { None } else { Some(offset) }
    }

    /// Allocate `size` bytes; returns offset. `strategy` is the
    /// STRATEGY_* bits; `upper` requests the top of the block.
    pub fn allocate(&mut self, allocation: u64, size: u64, alignment: u64,
                    alloc_type: VmaSuballocationType, strategy: u32, upper: bool)
                    -> Option<u64> {
        if size == 0 { return None; }
        if self.algorithm == VmaBlockAlgorithm::Tlsf && size > self.sum_free { return None; }
        match self.algorithm {
            VmaBlockAlgorithm::Tlsf => self.allocate_tlsf(allocation, size, alignment, alloc_type, strategy, upper),
            VmaBlockAlgorithm::Linear => self.allocate_linear(allocation, size, alignment, alloc_type, upper),
        }
    }

    fn allocate_tlsf(&mut self, allocation: u64, size: u64, alignment: u64,
                     alloc_type: VmaSuballocationType, strategy: u32, upper: bool) -> Option<u64> {
        // Order candidate free ranges by strategy.
        let mut candidates: Vec<usize> = self.suballocations.iter().enumerate()
            .filter(|(_, s)| s.is_free() && s.size >= size).map(|(i, _)| i).collect();
        if candidates.is_empty() { return None; }
        match strategy & allocation_create::STRATEGY_MASK {
            x if x == allocation_create::STRATEGY_MIN_MEMORY => {
                // Best fit: smallest sufficient range (segregated index order).
                candidates.sort_by_key(|&i| (self.suballocations[i].size, self.suballocations[i].offset));
            }
            x if x == allocation_create::STRATEGY_MIN_OFFSET => {
                candidates.sort_by_key(|&i| self.suballocations[i].offset);
            }
            _ => {
                // First fit / min time: lowest offset, or highest for upper.
                if upper { candidates.sort_by_key(|&i| std::cmp::Reverse(self.suballocations[i].offset)); }
                else { candidates.sort_by_key(|&i| self.suballocations[i].offset); }
            }
        }
        for idx in candidates {
            if let Some(offset) = self.placement(idx, size, alignment, alloc_type, upper) {
                let free = self.suballocations[idx];
                let mut parts: Vec<VmaSuballocation> = Vec::new();
                if offset > free.offset {
                    parts.push(VmaSuballocation { offset: free.offset, size: offset - free.offset,
                        alloc_type: VmaSuballocationType::Free, allocation: 0, upper: false });
                }
                parts.push(VmaSuballocation { offset, size, alloc_type, allocation, upper });
                if offset + size < free.end() {
                    parts.push(VmaSuballocation { offset: offset + size, size: free.end() - offset - size,
                        alloc_type: VmaSuballocationType::Free, allocation: 0, upper: false });
                }
                self.suballocations.splice(idx..idx + 1, parts);
                self.sum_free -= size;
                self.allocation_count += 1;
                self.rebuild_free_index();
                return Some(offset);
            }
        }
        None
    }

    fn linear_front(&self) -> u64 {
        self.suballocations.iter().filter(|s| !s.upper).map(|s| s.end()).max().unwrap_or(0)
    }
    fn linear_back(&self) -> u64 {
        self.suballocations.iter().filter(|s| s.upper).map(|s| s.offset).min().unwrap_or(self.size)
    }
    fn allocate_linear(&mut self, allocation: u64, size: u64, alignment: u64,
                       alloc_type: VmaSuballocationType, upper: bool) -> Option<u64> {
        let front = self.linear_front();
        let back = self.linear_back();
        let offset = if upper {
            if back < size { return None; }
            vma_align_down(back - size, alignment)
        } else {
            vma_align_up(front, alignment)
        };
        if offset < front || offset + size > back { return None; }
        let pos = self.suballocations.iter().position(|s| s.offset > offset)
            .unwrap_or(self.suballocations.len());
        self.suballocations.insert(pos, VmaSuballocation { offset, size, alloc_type, allocation, upper });
        self.sum_free = self.linear_back().saturating_sub(self.linear_front());
        self.allocation_count += 1;
        Some(offset)
    }

    /// Free the suballocation owned by `allocation`; returns its size.
    pub fn free(&mut self, allocation: u64) -> Option<u64> {
        let idx = self.suballocations.iter().position(|s| s.allocation == allocation && allocation != 0)?;
        let size = self.suballocations[idx].size;
        match self.algorithm {
            VmaBlockAlgorithm::Linear => {
                self.suballocations.remove(idx);
                self.sum_free = self.linear_back().saturating_sub(self.linear_front());
            }
            VmaBlockAlgorithm::Tlsf => {
                self.suballocations[idx].allocation = 0;
                self.suballocations[idx].alloc_type = VmaSuballocationType::Free;
                self.suballocations[idx].upper = false;
                // Coalesce with free neighbours.
                if idx + 1 < self.suballocations.len() && self.suballocations[idx + 1].is_free() {
                    let next = self.suballocations.remove(idx + 1);
                    self.suballocations[idx].size += next.size;
                }
                if idx > 0 && self.suballocations[idx - 1].is_free() {
                    let cur = self.suballocations.remove(idx);
                    self.suballocations[idx - 1].size += cur.size;
                }
                self.sum_free += size;
                self.rebuild_free_index();
            }
        }
        self.allocation_count -= 1;
        Some(size)
    }

    pub fn clear(&mut self) {
        let size = self.size;
        *self = Self::new(size, self.algorithm, self.granularity);
    }

    pub fn find(&self, allocation: u64) -> Option<&VmaSuballocation> {
        self.suballocations.iter().find(|s| s.allocation == allocation && allocation != 0)
    }

    /// Structural validation: sorted, non-overlapping, inside the block,
    /// TLSF ranges tile the block exactly.
    pub fn validate(&self) -> bool {
        let mut prev_end = 0u64;
        for (i, s) in self.suballocations.iter().enumerate() {
            if s.size == 0 || s.end() > self.size { return false; }
            if i > 0 && s.offset < prev_end { return false; }
            if self.algorithm == VmaBlockAlgorithm::Tlsf && s.offset != prev_end { return false; }
            prev_end = s.end();
        }
        if self.algorithm == VmaBlockAlgorithm::Tlsf && self.size > 0 && prev_end != self.size {
            return false;
        }
        true
    }

    pub fn add_to_statistics(&self, stats: &mut VmaDetailedStatistics) {
        stats.statistics.block_count += 1;
        stats.statistics.block_bytes += self.size;
        match self.algorithm {
            VmaBlockAlgorithm::Tlsf => {
                for s in &self.suballocations {
                    if s.is_free() { stats.add_unused(s.size); } else { stats.add_alloc(s.size); }
                }
            }
            VmaBlockAlgorithm::Linear => {
                for s in &self.suballocations { stats.add_alloc(s.size); }
                let gap = self.linear_back().saturating_sub(self.linear_front());
                stats.add_unused(gap);
            }
        }
    }

    /// Largest free range (for fragmentation reporting).
    pub fn largest_free_range(&self) -> u64 {
        match self.algorithm {
            VmaBlockAlgorithm::Tlsf => self.free_by_size.keys().last().map(|k| k.0).unwrap_or(0),
            VmaBlockAlgorithm::Linear => self.linear_back().saturating_sub(self.linear_front()),
        }
    }
}

// ---------------------------------------------------------------------------
// Vulkan backend stand-in.
// ---------------------------------------------------------------------------
pub trait VulkanBackend {
    fn allocate_memory(&mut self, memory_type_index: u32, size: u64, priority: f32,
                       dedicated: bool) -> VmaResult<VkDeviceMemory>;
    fn free_memory(&mut self, memory: VkDeviceMemory);
    fn create_buffer(&mut self, info: &VkBufferCreateInfo)
        -> VmaResult<(VkBuffer, VkMemoryRequirements, bool, bool)>; // + requires/prefers dedicated
    fn destroy_buffer(&mut self, buffer: VkBuffer);
    fn create_image(&mut self, info: &VkImageCreateInfo)
        -> VmaResult<(VkImage, VkMemoryRequirements, bool, bool)>;
    fn destroy_image(&mut self, image: VkImage);
    fn bind_buffer_memory(&mut self, buffer: VkBuffer, memory: VkDeviceMemory, offset: u64) -> VmaResult<()>;
    fn bind_image_memory(&mut self, image: VkImage, memory: VkDeviceMemory, offset: u64) -> VmaResult<()>;
    fn buffer_memory_requirements(&mut self, buffer: VkBuffer) -> Option<VkMemoryRequirements>;
    fn image_memory_requirements(&mut self, image: VkImage) -> Option<VkMemoryRequirements>;
    fn flush_ranges(&mut self, ranges: &[(VkDeviceMemory, u64, u64)]) -> VmaResult<()>;
    fn invalidate_ranges(&mut self, ranges: &[(VkDeviceMemory, u64, u64)]) -> VmaResult<()>;
}

/// Deterministic fake device: hands out handles, tracks live device-memory
/// allocations, can be told to fail (OOM) after N allocations or above a
/// byte budget, and derives plausible memory requirements for buffers/images.
pub struct InMemoryBackend {
    next_handle: u64,
    pub live_memory: HashMap<u64, (u32, u64)>, // handle -> (type, size)
    pub live_buffers: HashMap<u64, VkBufferCreateInfo>,
    pub live_images: HashMap<u64, VkImageCreateInfo>,
    pub bindings: HashMap<u64, (u64, u64)>, // resource -> (memory, offset)
    pub fail_after_allocations: Option<u64>,
    pub allocation_budget_bytes: Option<u64>,
    pub allocated_bytes: u64,
    pub flush_count: u64,
    pub invalidate_count: u64,
    pub memory_type_bits_all: u32,
}
impl Default for InMemoryBackend {
    fn default() -> Self { Self::new() }
}
impl InMemoryBackend {
    pub fn new() -> Self {
        Self { next_handle: 1, live_memory: HashMap::new(), live_buffers: HashMap::new(),
            live_images: HashMap::new(), bindings: HashMap::new(),
            fail_after_allocations: None, allocation_budget_bytes: None,
            allocated_bytes: 0, flush_count: 0, invalidate_count: 0,
            memory_type_bits_all: u32::MAX }
    }
    fn next(&mut self) -> u64 { let h = self.next_handle; self.next_handle += 1; h }
}
impl VulkanBackend for InMemoryBackend {
    fn allocate_memory(&mut self, memory_type_index: u32, size: u64, _priority: f32,
                       _dedicated: bool) -> VmaResult<VkDeviceMemory> {
        if let Some(limit) = self.fail_after_allocations {
            if self.live_memory.len() as u64 >= limit {
                return Err(VkResult::ErrorOutOfDeviceMemory);
            }
        }
        if let Some(budget) = self.allocation_budget_bytes {
            if self.allocated_bytes + size > budget {
                return Err(VkResult::ErrorOutOfDeviceMemory);
            }
        }
        let h = self.next();
        self.live_memory.insert(h, (memory_type_index, size));
        self.allocated_bytes += size;
        Ok(VkDeviceMemory(h))
    }
    fn free_memory(&mut self, memory: VkDeviceMemory) {
        if let Some((_, size)) = self.live_memory.remove(&memory.0) {
            self.allocated_bytes -= size;
        }
    }
    fn create_buffer(&mut self, info: &VkBufferCreateInfo)
        -> VmaResult<(VkBuffer, VkMemoryRequirements, bool, bool)> {
        if info.size == 0 { return Err(VkResult::ErrorInitializationFailed); }
        let h = self.next();
        self.live_buffers.insert(h, *info);
        Ok((VkBuffer(h), VkMemoryRequirements { size: info.size, alignment: 256,
            memory_type_bits: self.memory_type_bits_all }, false, false))
    }
    fn destroy_buffer(&mut self, buffer: VkBuffer) {
        self.live_buffers.remove(&buffer.0);
        self.bindings.remove(&buffer.0);
    }
    fn create_image(&mut self, info: &VkImageCreateInfo)
        -> VmaResult<(VkImage, VkMemoryRequirements, bool, bool)> {
        // 4 bytes/texel stand-in, mip chain summed, 256-byte alignment.
        let mut texels: u64 = 0;
        let (mut w, mut h, mut d) = (info.extent.width as u64, info.extent.height as u64,
                                     info.extent.depth as u64);
        for _ in 0..info.mip_levels.max(1) {
            texels += w.max(1) * h.max(1) * d.max(1);
            w /= 2; h /= 2; d /= 2;
        }
        let size = texels * 4 * info.array_layers.max(1) as u64;
        let handle = self.next();
        self.live_images.insert(handle, *info);
        Ok((VkImage(handle), VkMemoryRequirements { size, alignment: 256,
            memory_type_bits: self.memory_type_bits_all }, false, false))
    }
    fn destroy_image(&mut self, image: VkImage) {
        self.live_images.remove(&image.0);
        self.bindings.remove(&image.0);
    }
    fn bind_buffer_memory(&mut self, buffer: VkBuffer, memory: VkDeviceMemory, offset: u64)
        -> VmaResult<()> {
        if !self.live_buffers.contains_key(&buffer.0) || !self.live_memory.contains_key(&memory.0) {
            return Err(VkResult::ErrorInitializationFailed);
        }
        self.bindings.insert(buffer.0, (memory.0, offset));
        Ok(())
    }
    fn bind_image_memory(&mut self, image: VkImage, memory: VkDeviceMemory, offset: u64)
        -> VmaResult<()> {
        if !self.live_images.contains_key(&image.0) || !self.live_memory.contains_key(&memory.0) {
            return Err(VkResult::ErrorInitializationFailed);
        }
        self.bindings.insert(image.0, (memory.0, offset));
        Ok(())
    }
    fn buffer_memory_requirements(&mut self, buffer: VkBuffer) -> Option<VkMemoryRequirements>;
    fn image_memory_requirements(&mut self, image: VkImage) -> Option<VkMemoryRequirements>;
    fn buffer_memory_requirements(&mut self, buffer: VkBuffer) -> Option<VkMemoryRequirements> {
        self.live_buffers.get(&buffer.0).map(|info| VkMemoryRequirements {
            size: info.size, alignment: 256, memory_type_bits: self.memory_type_bits_all })
    }
    fn image_memory_requirements(&mut self, image: VkImage) -> Option<VkMemoryRequirements> {
        let info = *self.live_images.get(&image.0)?;
        let mut texels: u64 = 0;
        let (mut w, mut h, mut d) = (info.extent.width as u64, info.extent.height as u64,
                                     info.extent.depth as u64);
        for _ in 0..info.mip_levels.max(1) {
            texels += w.max(1) * h.max(1) * d.max(1);
            w /= 2; h /= 2; d /= 2;
        }
        Some(VkMemoryRequirements { size: texels * 4 * info.array_layers.max(1) as u64,
            alignment: 256, memory_type_bits: self.memory_type_bits_all })
    }
    fn flush_ranges(&mut self, ranges: &[(VkDeviceMemory, u64, u64)]) -> VmaResult<()> {
        self.flush_count += ranges.len() as u64;
        Ok(())
    }
    fn invalidate_ranges(&mut self, ranges: &[(VkDeviceMemory, u64, u64)]) -> VmaResult<()> {
        self.invalidate_count += ranges.len() as u64;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Allocator.
// ---------------------------------------------------------------------------
struct DeviceMemoryBlock {
    memory: VkDeviceMemory,
    memory_type_index: u32,
    pool: VmaPool, // NULL = default per-type block vector
    dedicated: bool,
    metadata: VmaBlockMetadata,
    map_count: u32,
    mapped_data: Option<Vec<u8>>, // materialised host view (fake backend)
}
struct AllocationRecord {
    block_id: u64,
    offset: u64,
    size: u64,
    memory_type_index: u32,
    pool: VmaPool,
    suballoc_type: VmaSuballocationType,
    user_data: usize,
    name: Option<String>,
    mapped: bool, // persistently mapped via MAPPED flag / map_memory
    priority: f32,
    can_alias: bool,
}
struct PoolRecord {
    info: VmaPoolCreateInfo,
    name: Option<String>,
    block_ids: Vec<u64>, // non-dedicated blocks
}

pub struct VmaAllocator {
    create_info: VmaAllocatorCreateInfo,
    backend: Box<dyn VulkanBackend>,
    preferred_block_size: u64,
    blocks: HashMap<u64, DeviceMemoryBlock>,
    default_blocks: Vec<Vec<u64>>, // per memory type, non-dedicated
    allocations: HashMap<u64, AllocationRecord>,
    pools: HashMap<u64, PoolRecord>,
    next_id: u64,
    current_frame_index: u32,
    heap_usage: Vec<u64>, // block bytes per heap
    device_memory_count: u32,
}

impl VmaAllocator {
    pub fn create(info: VmaAllocatorCreateInfo, backend: Box<dyn VulkanBackend>)
                  -> VmaResult<Self> {
        if info.memory_properties.memory_type_count == 0
            || info.memory_properties.memory_heap_count == 0 {
            return Err(VkResult::ErrorInitializationFailed);
        }
        let preferred = if info.preferred_large_heap_block_size != 0 {
            info.preferred_large_heap_block_size
        } else { VMA_DEFAULT_LARGE_HEAP_BLOCK_SIZE };
        let heap_count = info.memory_properties.memory_heap_count as usize;
        let type_count = info.memory_properties.memory_type_count as usize;
        Ok(Self { create_info: info, backend, preferred_block_size: preferred,
            blocks: HashMap::new(), default_blocks: vec![Vec::new(); type_count],
            allocations: HashMap::new(), pools: HashMap::new(), next_id: 1,
            current_frame_index: 0, heap_usage: vec![0; heap_count], device_memory_count: 0 })
    }
    fn next_id(&mut self) -> u64 { let id = self.next_id; self.next_id += 1; id }
    pub fn allocator_info(&self) -> VmaAllocatorInfo {
        VmaAllocatorInfo { instance: self.create_info.instance,
            physical_device: self.create_info.physical_device, device: self.create_info.device }
    }
    pub fn physical_device_properties(&self) -> &VkPhysicalDeviceProperties {
        &self.create_info.physical_device_properties
    }
    pub fn memory_properties(&self) -> &VkPhysicalDeviceMemoryProperties {
        &self.create_info.memory_properties
    }
    pub fn memory_type_properties(&self, index: u32) -> u32 {
        self.create_info.memory_properties.memory_types[index as usize].property_flags
    }
    pub fn set_current_frame_index(&mut self, frame: u32) { self.current_frame_index = frame; }
    pub fn current_frame_index(&self) -> u32 { self.current_frame_index }
    fn heap_of_type(&self, mem_type: u32) -> usize {
        self.create_info.memory_properties.memory_types[mem_type as usize].heap_index as usize
    }
    fn is_integrated_gpu(&self) -> bool {
        self.create_info.physical_device_properties.device_type
            == VkPhysicalDeviceType::IntegratedGpu
    }
    fn granularity(&self) -> u64 {
        self.create_info.physical_device_properties.limits.buffer_image_granularity.max(1)
    }
    /// Preferred block size for a memory type: heap/8 on small heaps,
    /// else the configured large-heap block size, 32-byte aligned.
    pub fn calc_preferred_block_size(&self, mem_type: u32) -> u64 {
        let heap = self.heap_of_type(mem_type);
        let heap_size = self.create_info.memory_properties.memory_heaps[heap].size;
        let base = if heap_size <= VMA_SMALL_HEAP_MAX_SIZE { heap_size / 8 }
                   else { self.preferred_block_size };
        vma_align_up(base.max(1), 32)
    }

    // -- memory type selection ---------------------------------------------
    pub fn find_memory_type_index(&self, memory_type_bits: u32,
                                  info: &VmaAllocationCreateInfo) -> VmaResult<u32> {
        self.find_memory_type_index_inner(memory_type_bits, info, false)
    }
    fn find_memory_type_index_inner(&self, mut memory_type_bits: u32,
                                    info: &VmaAllocationCreateInfo,
                                    host_access: bool) -> VmaResult<u32> {
        if info.memory_type_bits != 0 { memory_type_bits &= info.memory_type_bits; }
        let prefs = find_memory_preferences(self.is_integrated_gpu(), info, host_access)
            .ok_or(VkResult::ErrorFeatureNotPresent)?;
        let count = self.create_info.memory_properties.memory_type_count;
        let mut best: Option<u32> = None;
        let mut min_cost = u32::MAX;
        for i in 0..count {
            if memory_type_bits & (1u32 << i) == 0 { continue; }
            let flags = self.memory_type_properties(i);
            if prefs.required & !flags != 0 { continue; }
            // Cost = missing preferred bits + present not-preferred bits.
            let cost = (prefs.preferred & !flags).count_ones()
                + (flags & prefs.not_preferred).count_ones();
            if cost < min_cost {
                min_cost = cost;
                best = Some(i);
                if cost == 0 { break; }
            }
        }
        best.ok_or(VkResult::ErrorFeatureNotPresent)
    }
    pub fn find_memory_type_index_for_buffer_info(&self, buffer_info: &VkBufferCreateInfo,
                                                  info: &VmaAllocationCreateInfo)
                                                  -> VmaResult<u32> {
        let (_, req, _, _) = InMemoryBackend::new().create_buffer(buffer_info)?;
        self.find_memory_type_index_inner(req.memory_type_bits, info, false)
    }
    pub fn find_memory_type_index_for_image_info(&self, image_info: &VkImageCreateInfo,
                                                 info: &VmaAllocationCreateInfo)
                                                 -> VmaResult<u32> {
        let (_, req, _, _) = InMemoryBackend::new().create_image(image_info)?;
        self.find_memory_type_index_inner(req.memory_type_bits, info, false)
    }

    // -- pools ---------------------------------------------------------------
    pub fn create_pool(&mut self, info: &VmaPoolCreateInfo) -> VmaResult<VmaPool> {
        if info.memory_type_index >= self.create_info.memory_properties.memory_type_count {
            return Err(VkResult::ErrorInitializationFailed);
        }
        if info.max_block_count != 0 && info.min_block_count > info.max_block_count {
            return Err(VkResult::ErrorInitializationFailed);
        }
        let id = self.next_id();
        self.pools.insert(id, PoolRecord { info: *info, name: None, block_ids: Vec::new() });
        // Preallocate min_block_count blocks; roll back on failure.
        for _ in 0..info.min_block_count {
            if let Err(e) = self.create_block(VmaPool(id), info.memory_type_index, false,
                                               info.priority) {
                self.destroy_pool(VmaPool(id));
                return Err(e);
            }
        }
        Ok(VmaPool(id))
    }
    pub fn destroy_pool(&mut self, pool: VmaPool) {
        if let Some(record) = self.pools.remove(&pool.0) {
            let mut ids = record.block_ids;
            // Dedicated blocks belonging to the pool go too.
            ids.extend(self.blocks.iter()
                .filter(|(_, b)| b.pool == pool && b.dedicated).map(|(id, _)| *id));
            for id in ids { self.destroy_block(id); }
            self.allocations.retain(|_, a| a.pool != pool);
        }
    }
    pub fn pool_name(&self, pool: VmaPool) -> Option<&str> {
        self.pools.get(&pool.0).and_then(|p| p.name.as_deref())
    }
    pub fn set_pool_name(&mut self, pool: VmaPool, name: Option<String>) {
        if let Some(p) = self.pools.get_mut(&pool.0) { p.name = name; }
    }
    pub fn check_pool_corruption(&self, pool: VmaPool) -> VmaResult<()> {
        for block in self.blocks.values() {
            if block.pool == pool && !block.metadata.validate() {
                return Err(VkResult::ErrorUnknown);
            }
        }
        Ok(())
    }
    pub fn check_corruption(&self, memory_type_bits: u32) -> VmaResult<()> {
        for block in self.blocks.values() {
            if memory_type_bits & (1u32 << block.memory_type_index) != 0
                && !block.metadata.validate() {
                return Err(VkResult::ErrorUnknown);
            }
        }
        Ok(())
    }

    // -- block management ----------------------------------------------------
    fn pool_block_size(&self, pool: VmaPool, mem_type: u32) -> u64 {
        if !pool.is_null() {
            if let Some(p) = self.pools.get(&pool.0) {
                if p.info.block_size != 0 { return p.info.block_size; }
            }
        }
        self.calc_preferred_block_size(mem_type)
    }
    fn pool_algorithm(&self, pool: VmaPool) -> VmaBlockAlgorithm {
        if !pool.is_null() {
            if let Some(p) = self.pools.get(&pool.0) {
                if p.info.flags & pool_create::LINEAR_ALGORITHM != 0 {
                    return VmaBlockAlgorithm::Linear;
                }
            }
        }
        VmaBlockAlgorithm::Tlsf
    }
    fn pool_granularity(&self, pool: VmaPool) -> u64 {
        if !pool.is_null() {
            if let Some(p) = self.pools.get(&pool.0) {
                if p.info.flags & pool_create::IGNORE_BUFFER_IMAGE_GRANULARITY != 0 {
                    return 1;
                }
            }
        }
        self.granularity()
    }
    /// Create a fresh device-memory block. On OOM the block size is halved
    /// up to 3 times (upstream NEW_BLOCK_SIZE_SHIFT_MAX behaviour), unless
    /// an explicit pool block size or dedicated size forbids shrinking.
    fn create_block_sized(&mut self, pool: VmaPool, mem_type: u32, size: u64,
                          dedicated: bool, priority: f32, allow_shrink: bool)
                          -> VmaResult<u64> {
        let mut attempt_size = size;
        let mut shift = 0;
        loop {
            match self.backend.allocate_memory(mem_type, attempt_size, priority, dedicated) {
                Ok(memory) => {
                    let id = self.next_id();
                    let algorithm = if dedicated { VmaBlockAlgorithm::Tlsf }
                                    else { self.pool_algorithm(pool) };
                    let granularity = self.pool_granularity(pool);
                    self.blocks.insert(id, DeviceMemoryBlock { memory,
                        memory_type_index: mem_type, pool, dedicated,
                        metadata: VmaBlockMetadata::new(attempt_size, algorithm, granularity),
                        map_count: 0, mapped_data: None });
                    if !dedicated {
                        if pool.is_null() {
                            self.default_blocks[mem_type as usize].push(id);
                        } else if let Some(p) = self.pools.get_mut(&pool.0) {
                            p.block_ids.push(id);
                        }
                    }
                    let heap = self.heap_of_type(mem_type);
                    self.heap_usage[heap] += attempt_size;
                    self.device_memory_count += 1;
                    return Ok(id);
                }
                Err(e) => {
                    if allow_shrink && shift < 3 && attempt_size > 1 {
                        attempt_size = (attempt_size / 2).max(1);
                        shift += 1;
                        continue;
                    }
                    return Err(e);
                }
            }
        }
    }
    fn create_block(&mut self, pool: VmaPool, mem_type: u32, dedicated: bool,
                    priority: f32) -> VmaResult<u64> {
        let size = self.pool_block_size(pool, mem_type);
        let explicit = !pool.is_null()
            && self.pools.get(&pool.0).map(|p| p.info.block_size != 0).unwrap_or(false);
        self.create_block_sized(pool, mem_type, size, dedicated, priority, !explicit)
    }
    fn destroy_block(&mut self, block_id: u64) {
        if let Some(block) = self.blocks.remove(&block_id) {
            self.backend.free_memory(block.memory);
            let heap = self.heap_of_type(block.memory_type_index);
            self.heap_usage[heap] -= block.metadata.size;
            self.device_memory_count -= 1;
            if block.pool.is_null() {
                if let Some(list) = self.default_blocks.get_mut(block.memory_type_index as usize) {
                    list.retain(|id| *id != block_id);
                }
            } else if let Some(p) = self.pools.get_mut(&block.pool.0) {
                p.block_ids.retain(|id| *id != block_id);
            }
        }
    }
    /// Free empty non-dedicated blocks beyond the pool minimum (default
    /// pools keep at most one empty block, upstream-style).
    fn prune_empty_blocks(&mut self, pool: VmaPool, mem_type: u32) {
        let (ids, keep_empty): (Vec<u64>, usize) = if pool.is_null() {
            (self.default_blocks[mem_type as usize].clone(), 1)
        } else if let Some(p) = self.pools.get(&pool.0) {
            (p.block_ids.clone(), p.info.min_block_count)
        } else { return; };
        let empty: Vec<u64> = ids.iter().copied()
            .filter(|id| self.blocks.get(id).map(|b| b.metadata.is_empty()).unwrap_or(false))
            .collect();
        let excess = empty.len().saturating_sub(keep_empty);
        // Prefer freeing the largest empty blocks first.
        let mut sorted = empty;
        sorted.sort_by_key(|id| std::cmp::Reverse(
            self.blocks.get(id).map(|b| b.metadata.size).unwrap_or(0)));
        for id in sorted.into_iter().take(excess) { self.destroy_block(id); }
    }

    // -- allocation ------------------------------------------------------------
    fn validate_create_info(&self, info: &VmaAllocationCreateInfo) -> VmaResult<()> {
        let both_host = allocation_create::HOST_ACCESS_SEQUENTIAL_WRITE
            | allocation_create::HOST_ACCESS_RANDOM;
        if info.flags & both_host == both_host {
            return Err(VkResult::ErrorFeatureNotPresent);
        }
        if info.flags & allocation_create::DEDICATED_MEMORY != 0
            && info.flags & allocation_create::NEVER_ALLOCATE != 0 {
            return Err(VkResult::ErrorFeatureNotPresent);
        }
        if !info.pool.is_null() {
            let pool = self.pools.get(&info.pool.0).ok_or(VkResult::ErrorInitializationFailed)?;
            if pool.info.block_size != 0
                && info.flags & allocation_create::DEDICATED_MEMORY != 0 {
                return Err(VkResult::ErrorFeatureNotPresent);
            }
        }
        Ok(())
    }

    pub fn allocate_memory(&mut self, requirements: &VkMemoryRequirements,
                           info: &VmaAllocationCreateInfo) -> VmaResult<VmaAllocation> {
        self.allocate_memory_typed(requirements, info, VmaSuballocationType::Unknown, false)
    }
    pub fn allocate_memory_pages(&mut self, requirements: &VkMemoryRequirements,
                                 info: &VmaAllocationCreateInfo, count: usize)
                                 -> VmaResult<Vec<VmaAllocation>> {
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            match self.allocate_memory(requirements, info) {
                Ok(a) => out.push(a),
                Err(e) => { for a in out { self.free_memory(a); } return Err(e); }
            }
        }
        Ok(out)
    }
    pub fn allocate_memory_for_buffer(&mut self, buffer: VkBuffer,
                                      info: &VmaAllocationCreateInfo)
                                      -> VmaResult<VmaAllocation> {
        let req = self.buffer_requirements(buffer)?;
        self.allocate_memory_typed(&req, info, VmaSuballocationType::Buffer, false)
    }
    pub fn allocate_memory_for_image(&mut self, image: VkImage,
                                     info: &VmaAllocationCreateInfo)
                                     -> VmaResult<VmaAllocation> {
        let req = self.image_requirements(image)?;
        self.allocate_memory_typed(&req, info, VmaSuballocationType::ImageOptimal, false)
    }
    fn buffer_requirements(&mut self, buffer: VkBuffer) -> VmaResult<VkMemoryRequirements> {
        self.backend.buffer_memory_requirements(buffer)
            .ok_or(VkResult::ErrorInitializationFailed)
    }
    fn image_requirements(&mut self, image: VkImage) -> VmaResult<VkMemoryRequirements> {
        self.backend.image_memory_requirements(image)
            .ok_or(VkResult::ErrorInitializationFailed)
    }

    fn allocate_memory_typed(&mut self, requirements: &VkMemoryRequirements,
                             info: &VmaAllocationCreateInfo,
                             suballoc_type: VmaSuballocationType,
                             prefers_dedicated: bool) -> VmaResult<VmaAllocation> {
        if requirements.size == 0 { return Err(VkResult::ErrorInitializationFailed); }
        self.validate_create_info(info)?;
        let mut info = *info;
        if info.usage == VmaMemoryUsage::GpuLazilyAllocated {
            info.flags |= allocation_create::DEDICATED_MEMORY;
        }
        // Resolve memory type: pool pins it, otherwise search, retrying the
        // next-best types if allocation fails (upstream loop).
        let mut tried_bits = 0u32;
        loop {
            let mem_type = if !info.pool.is_null() {
                self.pools[&info.pool.0].info.memory_type_index
            } else {
                let bits = requirements.memory_type_bits & !tried_bits;
                match self.find_memory_type_index_inner(bits, &info, false) {
                    Ok(t) => t,
                    Err(e) => return Err(if tried_bits == 0 { e }
                                         else { VkResult::ErrorOutOfDeviceMemory }),
                }
            };
            match self.allocate_of_type(requirements, &info, mem_type, suballoc_type,
                                        prefers_dedicated) {
                Ok(a) => return Ok(a),
                Err(e) => {
                    if !info.pool.is_null() { return Err(e); }
                    tried_bits |= 1u32 << mem_type;
                    if requirements.memory_type_bits & !tried_bits == 0 { return Err(e); }
                }
            }
        }
    }

    fn allocate_of_type(&mut self, requirements: &VkMemoryRequirements,
                        info: &VmaAllocationCreateInfo, mem_type: u32,
                        suballoc_type: VmaSuballocationType,
                        prefers_dedicated: bool) -> VmaResult<VmaAllocation> {
        let size = requirements.size;
        let mut alignment = requirements.alignment.max(1);
        if !info.pool.is_null() {
            if let Some(p) = self.pools.get(&info.pool.0) {
                alignment = alignment.max(p.info.min_allocation_alignment.max(1));
            }
        }
        let host_visible = self.memory_type_properties(mem_type)
            & vk_mem_prop::HOST_VISIBLE != 0;
        let mapped = info.flags & allocation_create::MAPPED != 0 && host_visible;
        let explicit_pool = !info.pool.is_null()
            && self.pools.get(&info.pool.0).map(|p| p.info.block_size != 0).unwrap_or(false);
        let never = info.flags & allocation_create::NEVER_ALLOCATE != 0;
        let mut dedicated = info.flags & allocation_create::DEDICATED_MEMORY != 0
            || prefers_dedicated;
        // Heuristic: bigger than half the preferred block -> dedicated,
        // unless nearing maxMemoryAllocationCount.
        let preferred = self.pool_block_size(info.pool, mem_type);
        if !explicit_pool && size > preferred / 2 { dedicated = true; }
        let max_count = self.create_info.physical_device_properties.limits
            .max_memory_allocation_count;
        if max_count < u32::MAX / 4 && self.device_memory_count > max_count * 3 / 4
            && info.flags & allocation_create::DEDICATED_MEMORY == 0 {
            dedicated = false;
        }
        if info.flags & allocation_create::WITHIN_BUDGET != 0 {
            let heap = self.heap_of_type(mem_type);
            if self.heap_usage[heap] + size > self.heap_budget(heap) {
                return Err(VkResult::ErrorOutOfDeviceMemory);
            }
        }
        if dedicated && !never {
            match self.allocate_dedicated(info, mem_type, size, suballoc_type, mapped) {
                Ok(a) => return Ok(a),
                Err(e) => {
                    if info.flags & allocation_create::DEDICATED_MEMORY != 0 { return Err(e); }
                    // fall through to suballocation
                }
            }
        }
        // Suballocate from existing blocks.
        let upper = info.flags & allocation_create::UPPER_ADDRESS != 0;
        let strategy = info.flags & allocation_create::STRATEGY_MASK;
        if let Some(a) = self.try_suballocate(info, mem_type, size, alignment,
                                              suballoc_type, strategy, upper, mapped) {
            return Ok(a);
        }
        if never { return Err(VkResult::ErrorOutOfDeviceMemory); }
        // Grow: create new blocks (respecting pool max) until one fits.
        loop {
            if !info.pool.is_null() {
                if let Some(p) = self.pools.get(&info.pool.0) {
                    if p.info.max_block_count != 0 && p.block_ids.len() >= p.info.max_block_count {
                        break;
                    }
                }
            }
            let priority = if info.pool.is_null() { info.priority }
                           else { self.pools[&info.pool.0].info.priority };
            match self.create_block(info.pool, mem_type, false, priority) {
                Ok(_) => {
                    if let Some(a) = self.try_suballocate(info, mem_type, size, alignment,
                                                          suballoc_type, strategy, upper, mapped) {
                        return Ok(a);
                    }
                    // Block too small even empty (alignment/granularity):
                    // stop growing and fall back to dedicated below.
                    break;
                }
                Err(e) => {
                    if !explicit_pool {
                        return self.allocate_dedicated(info, mem_type, size,
                                                       suballoc_type, mapped)
                            .map_err(|_| e);
                    }
                    return Err(e);
                }
            }
        }
        if !explicit_pool {
            return self.allocate_dedicated(info, mem_type, size, suballoc_type, mapped);
        }
        Err(VkResult::ErrorOutOfDeviceMemory)
    }

    fn try_suballocate(&mut self, info: &VmaAllocationCreateInfo, mem_type: u32,
                       size: u64, alignment: u64, suballoc_type: VmaSuballocationType,
                       strategy: u32, upper: bool, mapped: bool) -> Option<VmaAllocation> {
        let block_ids: Vec<u64> = if info.pool.is_null() {
            self.default_blocks[mem_type as usize].clone()
        } else {
            self.pools.get(&info.pool.0).map(|p| p.block_ids.clone()).unwrap_or_default()
        };
        // Try blocks with the most free space first (upstream block order
        // is roughly this via its sorted block vector).
        let mut ordered = block_ids;
        ordered.sort_by_key(|id| std::cmp::Reverse(
            self.blocks.get(id).map(|b| b.metadata.sum_free_size()).unwrap_or(0)));
        for block_id in ordered {
            let alloc_id = self.next_id();
            let offset = {
                let block = self.blocks.get_mut(&block_id)?;
                block.metadata.allocate(alloc_id, size, alignment, suballoc_type, strategy, upper)
            };
            if let Some(offset) = offset {
                if mapped { self.map_block(block_id); }
                self.allocations.insert(alloc_id, AllocationRecord {
                    block_id, offset, size, memory_type_index: mem_type, pool: info.pool,
                    suballoc_type, user_data: info.user_data, name: None, mapped,
                    priority: info.priority,
                    can_alias: info.flags & allocation_create::CAN_ALIAS != 0 });
                return Some(VmaAllocation(alloc_id));
            }
        }
        None
    }

    fn allocate_dedicated(&mut self, info: &VmaAllocationCreateInfo, mem_type: u32,
                          size: u64, suballoc_type: VmaSuballocationType, mapped: bool)
                          -> VmaResult<VmaAllocation> {
        let block_id = self.create_block_sized(info.pool, mem_type, size, true,
                                               info.priority, false)?;
        let alloc_id = self.next_id();
        let offset = {
            let block = self.blocks.get_mut(&block_id).unwrap();
            block.metadata.allocate(alloc_id, size, 1, suballoc_type, 0, false)
        };
        debug_assert_eq!(offset, Some(0));
        if mapped { self.map_block(block_id); }
        self.allocations.insert(alloc_id, AllocationRecord {
            block_id, offset: 0, size, memory_type_index: mem_type, pool: info.pool,
            suballoc_type, user_data: info.user_data, name: None, mapped,
            priority: info.priority,
            can_alias: info.flags & allocation_create::CAN_ALIAS != 0 });
        Ok(VmaAllocation(alloc_id))
    }

    pub fn free_memory(&mut self, allocation: VmaAllocation) {
        if allocation.is_null() { return; }
        if let Some(record) = self.allocations.remove(&allocation.0) {
            let (pool, mem_type, dedicated) = {
                let block = match self.blocks.get_mut(&record.block_id) {
                    Some(b) => b, None => return,
                };
                if record.mapped && block.map_count > 0 { block.map_count -= 1; }
                block.metadata.free(allocation.0);
                (block.pool, block.memory_type_index, block.dedicated)
            };
            if dedicated {
                self.destroy_block(record.block_id);
            } else {
                self.prune_empty_blocks(pool, mem_type);
            }
        }
    }
    pub fn free_memory_pages(&mut self, allocations: &[VmaAllocation]) {
        for a in allocations { self.free_memory(*a); }
    }
    /// Destroying the allocator frees every remaining block (leaks are the
    /// caller's bug; upstream logs them).
    pub fn destroy(mut self) -> usize {
        let leaked = self.allocations.len();
        let ids: Vec<u64> = self.blocks.keys().copied().collect();
        for id in ids { self.destroy_block(id); }
        leaked
    }
    pub fn leaked_allocation_count(&self) -> usize { self.allocations.len() }
    pub fn device_memory_count(&self) -> u32 { self.device_memory_count }

    // -- allocation info / user data -----------------------------------------
    pub fn allocation_info(&self, allocation: VmaAllocation) -> Option<VmaAllocationInfo> {
        let r = self.allocations.get(&allocation.0)?;
        let block = self.blocks.get(&r.block_id)?;
        Some(VmaAllocationInfo { memory_type: r.memory_type_index,
            device_memory: block.memory, offset: r.offset, size: r.size,
            mapped: r.mapped || block.map_count > 0, user_data: r.user_data,
            name: r.name.clone() })
    }
    pub fn allocation_info2(&self, allocation: VmaAllocation) -> Option<VmaAllocationInfo2> {
        let info = self.allocation_info(allocation)?;
        let r = self.allocations.get(&allocation.0)?;
        let block = self.blocks.get(&r.block_id)?;
        Some(VmaAllocationInfo2 { allocation_info: info, block_size: block.metadata.size,
            dedicated_memory: block.dedicated })
    }
    pub fn set_allocation_user_data(&mut self, allocation: VmaAllocation, user_data: usize) {
        if let Some(r) = self.allocations.get_mut(&allocation.0) { r.user_data = user_data; }
    }
    pub fn set_allocation_name(&mut self, allocation: VmaAllocation, name: Option<String>) {
        if let Some(r) = self.allocations.get_mut(&allocation.0) { r.name = name; }
    }
    pub fn allocation_memory_properties(&self, allocation: VmaAllocation) -> u32 {
        self.allocations.get(&allocation.0)
            .map(|r| self.memory_type_properties(r.memory_type_index)).unwrap_or(0)
    }

    // -- mapping / cache operations / copies ---------------------------------
    fn map_block(&mut self, block_id: u64) {
        if let Some(block) = self.blocks.get_mut(&block_id) {
            block.map_count += 1;
            if block.mapped_data.is_none() {
                // Fake-backend host view of the whole block.
                block.mapped_data = Some(vec![0u8; block.metadata.size as usize]);
            }
        }
    }
    /// Map an allocation; returns a mutable slice of its bytes (the Rust
    /// analogue of the mapped pointer). Host-visible types only.
    pub fn map_memory(&mut self, allocation: VmaAllocation) -> VmaResult<&mut [u8]> {
        let (block_id, offset, size, mem_type) = {
            let r = self.allocations.get(&allocation.0)
                .ok_or(VkResult::ErrorInitializationFailed)?;
            (r.block_id, r.offset as usize, r.size as usize, r.memory_type_index)
        };
        if self.memory_type_properties(mem_type) & vk_mem_prop::HOST_VISIBLE == 0 {
            return Err(VkResult::ErrorMemoryMapFailed);
        }
        self.map_block(block_id);
        if let Some(r) = self.allocations.get_mut(&allocation.0) { r.mapped = true; }
        let block = self.blocks.get_mut(&block_id).unwrap();
        let data = block.mapped_data.as_mut().unwrap();
        Ok(&mut data[offset..offset + size])
    }
    pub fn unmap_memory(&mut self, allocation: VmaAllocation) {
        let block_id = match self.allocations.get_mut(&allocation.0) {
            Some(r) => { r.mapped = false; r.block_id }
            None => return,
        };
        if let Some(block) = self.blocks.get_mut(&block_id) {
            if block.map_count > 0 { block.map_count -= 1; }
        }
    }
    fn cache_operation(&mut self, allocations: &[(VmaAllocation, u64, u64)],
                       op: VmaCacheOperation) -> VmaResult<()> {
        let atom = self.create_info.physical_device_properties.limits
            .non_coherent_atom_size.max(1);
        let mut ranges: Vec<(VkDeviceMemory, u64, u64)> = Vec::new();
        for (allocation, offset, size) in allocations {
            let r = match self.allocations.get(&allocation.0) { Some(r) => r, None => continue };
            let props = self.memory_type_properties(r.memory_type_index);
            if props & vk_mem_prop::HOST_VISIBLE == 0
                || props & vk_mem_prop::HOST_COHERENT != 0 { continue; }
            let block = &self.blocks[&r.block_id];
            let start = vma_align_down(r.offset + offset, atom);
            let end = if *size == VK_WHOLE_SIZE { block.metadata.size }
                      else { vma_align_up(r.offset + offset + size, atom)
                                 .min(block.metadata.size) };
            ranges.push((block.memory, start, end - start));
        }
        match op {
            VmaCacheOperation::Flush => self.backend.flush_ranges(&ranges),
            VmaCacheOperation::Invalidate => self.backend.invalidate_ranges(&ranges),
        }
    }
    pub fn flush_allocation(&mut self, a: VmaAllocation, offset: u64, size: u64) -> VmaResult<()> {
        self.cache_operation(&[(a, offset, size)], VmaCacheOperation::Flush)
    }
    pub fn invalidate_allocation(&mut self, a: VmaAllocation, offset: u64, size: u64)
                                 -> VmaResult<()> {
        self.cache_operation(&[(a, offset, size)], VmaCacheOperation::Invalidate)
    }
    pub fn flush_allocations(&mut self, list: &[(VmaAllocation, u64, u64)]) -> VmaResult<()> {
        self.cache_operation(list, VmaCacheOperation::Flush)
    }
    pub fn invalidate_allocations(&mut self, list: &[(VmaAllocation, u64, u64)]) -> VmaResult<()> {
        self.cache_operation(list, VmaCacheOperation::Invalidate)
    }
    pub fn copy_memory_to_allocation(&mut self, src: &[u8], allocation: VmaAllocation,
                                     offset: u64) -> VmaResult<()> {
        let dst = self.map_memory(allocation)?;
        let start = offset as usize;
        if start + src.len() > dst.len() { return Err(VkResult::ErrorInitializationFailed); }
        dst[start..start + src.len()].copy_from_slice(src);
        self.unmap_memory(allocation);
        self.flush_allocation(allocation, offset, src.len() as u64)
    }
    pub fn copy_allocation_to_memory(&mut self, allocation: VmaAllocation, offset: u64,
                                     dst: &mut [u8]) -> VmaResult<()> {
        self.invalidate_allocation(allocation, offset, dst.len() as u64)?;
        let src = self.map_memory(allocation)?;
        let start = offset as usize;
        if start + dst.len() > src.len() { return Err(VkResult::ErrorInitializationFailed); }
        dst.copy_from_slice(&src[start..start + dst.len()]);
        self.unmap_memory(allocation);
        Ok(())
    }

    // -- buffers / images ------------------------------------------------------
    pub fn bind_buffer_memory(&mut self, buffer: VkBuffer, allocation: VmaAllocation)
                              -> VmaResult<()> {
        let info = self.allocation_info(allocation).ok_or(VkResult::ErrorInitializationFailed)?;
        self.backend.bind_buffer_memory(buffer, info.device_memory, info.offset)
    }
    pub fn bind_image_memory(&mut self, image: VkImage, allocation: VmaAllocation)
                             -> VmaResult<()> {
        let info = self.allocation_info(allocation).ok_or(VkResult::ErrorInitializationFailed)?;
        self.backend.bind_image_memory(image, info.device_memory, info.offset)
    }
    pub fn create_buffer(&mut self, buffer_info: &VkBufferCreateInfo,
                         alloc_info: &VmaAllocationCreateInfo)
                         -> VmaResult<(VkBuffer, VmaAllocation)> {
        self.create_buffer_with_alignment(buffer_info, alloc_info, 0)
    }
    pub fn create_buffer_with_alignment(&mut self, buffer_info: &VkBufferCreateInfo,
                                        alloc_info: &VmaAllocationCreateInfo,
                                        min_alignment: u64)
                                        -> VmaResult<(VkBuffer, VmaAllocation)> {
        let (buffer, mut req, requires, prefers) = self.backend.create_buffer(buffer_info)?;
        req.alignment = req.alignment.max(min_alignment);
        match self.allocate_memory_typed(&req, alloc_info, VmaSuballocationType::Buffer,
                                         requires || prefers) {
            Ok(allocation) => {
                if alloc_info.flags & allocation_create::DONT_BIND == 0 {
                    if let Err(e) = self.bind_buffer_memory(buffer, allocation) {
                        self.free_memory(allocation);
                        self.backend.destroy_buffer(buffer);
                        return Err(e);
                    }
                }
                Ok((buffer, allocation))
            }
            Err(e) => { self.backend.destroy_buffer(buffer); Err(e) }
        }
    }
    pub fn create_aliasing_buffer(&mut self, allocation: VmaAllocation,
                                  buffer_info: &VkBufferCreateInfo) -> VmaResult<VkBuffer> {
        let (buffer, _, _, _) = self.backend.create_buffer(buffer_info)?;
        self.bind_buffer_memory(buffer, allocation)?;
        Ok(buffer)
    }
    pub fn destroy_buffer(&mut self, buffer: VkBuffer, allocation: VmaAllocation) {
        self.backend.destroy_buffer(buffer);
        self.free_memory(allocation);
    }
    pub fn create_image(&mut self, image_info: &VkImageCreateInfo,
                        alloc_info: &VmaAllocationCreateInfo)
                        -> VmaResult<(VkImage, VmaAllocation)> {
        let (image, req, requires, prefers) = self.backend.create_image(image_info)?;
        let suballoc_type = match image_info.tiling {
            VkImageTiling::Optimal => VmaSuballocationType::ImageOptimal,
            VkImageTiling::Linear => VmaSuballocationType::ImageLinear,
        };
        match self.allocate_memory_typed(&req, alloc_info, suballoc_type, requires || prefers) {
            Ok(allocation) => {
                if alloc_info.flags & allocation_create::DONT_BIND == 0 {
                    if let Err(e) = self.bind_image_memory(image, allocation) {
                        self.free_memory(allocation);
                        self.backend.destroy_image(image);
                        return Err(e);
                    }
                }
                Ok((image, allocation))
            }
            Err(e) => { self.backend.destroy_image(image); Err(e) }
        }
    }
    pub fn create_aliasing_image(&mut self, allocation: VmaAllocation,
                                 image_info: &VkImageCreateInfo) -> VmaResult<VkImage> {
        let (image, _, _, _) = self.backend.create_image(image_info)?;
        self.bind_image_memory(image, allocation)?;
        Ok(image)
    }
    pub fn destroy_image(&mut self, image: VkImage, allocation: VmaAllocation) {
        self.backend.destroy_image(image);
        self.free_memory(allocation);
    }

    // -- statistics / budget / JSON --------------------------------------------
    pub fn calculate_statistics(&self) -> VmaTotalStatistics {
        let mut total = VmaTotalStatistics::default();
        for block in self.blocks.values() {
            let mut one = VmaDetailedStatistics::default();
            block.metadata.add_to_statistics(&mut one);
            let one = one.finish();
            total.memory_type[block.memory_type_index as usize].merge(&one);
            total.memory_heap[self.heap_of_type(block.memory_type_index)].merge(&one);
            total.total.merge(&one);
        }
        for s in total.memory_type.iter_mut() { *s = s.finish(); }
        for s in total.memory_heap.iter_mut() { *s = s.finish(); }
        total.total = total.total.finish();
        total
    }
    pub fn pool_statistics(&self, pool: VmaPool) -> VmaStatistics {
        self.calculate_pool_statistics(pool).statistics
    }
    pub fn calculate_pool_statistics(&self, pool: VmaPool) -> VmaDetailedStatistics {
        let mut stats = VmaDetailedStatistics::default();
        for block in self.blocks.values() {
            if block.pool == pool { block.metadata.add_to_statistics(&mut stats); }
        }
        stats.finish()
    }
    fn heap_budget(&self, heap: usize) -> u64 {
        if let Some(limit) = self.create_info.heap_size_limits.get(heap) {
            if *limit != 0 { return *limit; }
        }
        self.create_info.memory_properties.memory_heaps[heap].size
    }
    pub fn heap_budgets(&self) -> Vec<VmaBudget> {
        let stats = self.calculate_statistics();
        (0..self.create_info.memory_properties.memory_heap_count as usize).map(|heap| {
            VmaBudget { statistics: stats.memory_heap[heap].statistics,
                usage: self.heap_usage[heap], budget: self.heap_budget(heap) }
        }).collect()
    }
    /// JSON dump of allocator state (the buildStatsString analogue).
    pub fn build_stats_string(&self, detailed: bool) -> String {
        let stats = self.calculate_statistics();
        let mut out = String::from("{\n  \"General\": {");
        out.push_str(&format!(
            "\"APIversion\": {}, \"deviceMemoryBlocks\": {}, \"allocations\": {}}}",
            self.create_info.vulkan_api_version, self.device_memory_count,
            self.allocations.len()));
        out.push_str(&format!(
            ",\n  \"Total\": {{\"BlockCount\": {}, \"AllocationCount\": {}, \
             \"BlockBytes\": {}, \"AllocationBytes\": {}, \"UnusedRangeCount\": {}}}",
            stats.total.statistics.block_count, stats.total.statistics.allocation_count,
            stats.total.statistics.block_bytes, stats.total.statistics.allocation_bytes,
            stats.total.unused_range_count));
        if detailed {
            out.push_str(",\n  \"Blocks\": [");
            let mut first = true;
            for block in self.blocks.values() {
                if !first { out.push(','); }
                first = false;
                out.push_str(&format!(
                    "\n    {{\"MemoryType\": {}, \"Size\": {}, \"Dedicated\": {}, \
                     \"Allocations\": [",
                    block.memory_type_index, block.metadata.size, block.dedicated));
                let mut first_alloc = true;
                for s in block.metadata.suballocations() {
                    if s.is_free() { continue; }
                    if !first_alloc { out.push(','); }
                    first_alloc = false;
                    let name = self.allocations.get(&s.allocation)
                        .and_then(|r| r.name.clone()).unwrap_or_default();
                    out.push_str(&format!(
                        "{{\"Offset\": {}, \"Size\": {}, \"Type\": \"{}\", \"Name\": \"{}\"}}",
                        s.offset, s.size, s.alloc_type.name(), json_escape(&name)));
                }
                out.push_str("]}");
            }
            out.push_str("\n  ]");
        }
        out.push_str("\n}\n");
        out
    }

    // -- defragmentation ---------------------------------------------------------
    pub fn begin_defragmentation(&mut self, info: &VmaDefragmentationInfo)
                                 -> VmaDefragmentationContext {
        VmaDefragmentationContext { info: *info, stats: VmaDefragmentationStats::default(),
            pending: Vec::new(), done: false }
    }
    /// One pass: find allocations sitting after free space in fragmented
    /// blocks and create temporary destination allocations for them.
    /// The caller copies data, marks each move Copy/Ignore/Destroy, then
    /// calls `end_defragmentation_pass`.
    pub fn begin_defragmentation_pass(&mut self, ctx: &mut VmaDefragmentationContext)
                                      -> VmaResult<Vec<VmaDefragmentationMove>> {
        if ctx.done { return Ok(Vec::new()); }
        let extensive = ctx.info.flags & defragmentation_flag::ALGORITHM_EXTENSIVE != 0;
        let full = extensive || ctx.info.flags & defragmentation_flag::ALGORITHM_FULL != 0;
        // Candidate sources: live allocations in blocks that contain free
        // space before them (or, when full/extensive, any allocation in a
        // block that is not completely full).
        let mut candidates: Vec<(u64, u64)> = Vec::new(); // (wasted_before, alloc_id)
        for block in self.blocks.values() {
            if block.dedicated { continue; }
            if !ctx.info.pool.is_null() && block.pool != ctx.info.pool { continue; }
            if block.metadata.algorithm == VmaBlockAlgorithm::Linear && !full { continue; }
            let mut free_before = 0u64;
            for s in block.metadata.suballocations() {
                if s.is_free() { free_before += s.size; }
                else if free_before > 0 || (full && block.metadata.sum_free_size() > 0) {
                    candidates.push((free_before, s.allocation));
                }
            }
        }
        // Largest waste first; fast algorithm takes only the worst few.
        candidates.sort_by_key(|c| std::cmp::Reverse(c.0));
        if ctx.info.flags & defragmentation_flag::ALGORITHM_FAST != 0 {
            candidates.truncate(4);
        }
        let mut moves = Vec::new();
        let mut bytes = 0u64;
        for (_, alloc_id) in candidates {
            if ctx.info.max_allocations_per_pass != 0
                && moves.len() as u32 >= ctx.info.max_allocations_per_pass { break; }
            let (size, mem_type, pool, suballoc_type, priority) =
                match self.allocations.get(&alloc_id) {
                    Some(r) => (r.size, r.memory_type_index, r.pool, r.suballoc_type, r.priority),
                    None => continue,
                };
            if ctx.info.max_bytes_per_pass != 0 && bytes + size > ctx.info.max_bytes_per_pass {
                continue;
            }
            // Destination: same pool/type, never allocate a new block for
            // balanced/fast passes (that would not reduce fragmentation).
            let mut dst_info = VmaAllocationCreateInfo { pool, priority,
                usage: VmaMemoryUsage::Unknown, ..Default::default() };
            if !full { dst_info.flags |= allocation_create::NEVER_ALLOCATE; }
            let req = VkMemoryRequirements { size, alignment: 1,
                memory_type_bits: 1u32 << mem_type };
            let dst = match self.allocate_memory_typed(&req, &dst_info, suballoc_type, false) {
                Ok(d) => d,
                Err(_) => continue,
            };
            // Skip no-op moves (same block, not to a lower offset).
            let src = &self.allocations[&alloc_id];
            let dst_rec = &self.allocations[&dst.0];
            if src.block_id == dst_rec.block_id && dst_rec.offset >= src.offset {
                self.free_memory(dst);
                continue;
            }
            bytes += size;
            moves.push(VmaDefragmentationMove {
                operation: VmaDefragmentationMoveOperation::Copy,
                src_allocation: VmaAllocation(alloc_id), dst_tmp_allocation: dst });
        }
        if moves.is_empty() { ctx.done = true; }
        ctx.pending = moves.clone();
        Ok(moves)
    }
    pub fn end_defragmentation_pass(&mut self, ctx: &mut VmaDefragmentationContext,
                                    moves: &[VmaDefragmentationMove]) {
        let blocks_before = self.device_memory_count;
        let heap_bytes_before: u64 = self.heap_usage.iter().sum();
        for m in moves {
            match m.operation {
                VmaDefragmentationMoveOperation::Ignore => {
                    self.free_memory(m.dst_tmp_allocation);
                }
                VmaDefragmentationMoveOperation::Destroy => {
                    self.free_memory(m.src_allocation);
                    self.free_memory(m.dst_tmp_allocation);
                }
                VmaDefragmentationMoveOperation::Copy => {
                    // Promote the destination into the source handle so the
                    // caller's VmaAllocation stays valid at its new home.
                    if let (Some(src), Some(dst)) = (
                        self.allocations.remove(&m.src_allocation.0),
                        self.allocations.remove(&m.dst_tmp_allocation.0)) {
                        let size = src.size;
                        // Re-key the block suballocation to the src id.
                        if let Some(block) = self.blocks.get_mut(&dst.block_id) {
                            for s in block.metadata.suballocations.iter_mut() {
                                if s.allocation == m.dst_tmp_allocation.0 {
                                    s.allocation = m.src_allocation.0;
                                }
                            }
                        }
                        if let Some(block) = self.blocks.get_mut(&src.block_id) {
                            block.metadata.free(m.src_allocation.0);
                            if src.mapped && block.map_count > 0 { block.map_count -= 1; }
                        }
                        let (pool, mem_type) = (src.pool, src.memory_type_index);
                        self.allocations.insert(m.src_allocation.0, AllocationRecord {
                            block_id: dst.block_id, offset: dst.offset, size,
                            memory_type_index: dst.memory_type_index, pool: dst.pool,
                            suballoc_type: src.suballoc_type, user_data: src.user_data,
                            name: src.name, mapped: src.mapped, priority: src.priority,
                            can_alias: src.can_alias });
                        ctx.stats.bytes_moved += size;
                        ctx.stats.allocations_moved += 1;
                        self.prune_empty_blocks(pool, mem_type);
                    }
                }
            }
        }
        let freed = blocks_before.saturating_sub(self.device_memory_count);
        ctx.stats.device_memory_blocks_freed += freed;
        let heap_bytes_after: u64 = self.heap_usage.iter().sum();
        ctx.stats.bytes_freed += heap_bytes_before.saturating_sub(heap_bytes_after);
        ctx.pending.clear();
    }
    pub fn end_defragmentation(&mut self, ctx: VmaDefragmentationContext)
                               -> VmaDefragmentationStats {
        let mut ctx = ctx;
        if !ctx.pending.is_empty() {
            let pending = ctx.pending.clone();
            let ignored: Vec<VmaDefragmentationMove> = pending.iter().map(|m| {
                VmaDefragmentationMove { operation: VmaDefragmentationMoveOperation::Ignore,
                    ..*m }
            }).collect();
            self.end_defragmentation_pass(&mut ctx, &ignored);
        }
        ctx.stats
    }
}

pub struct VmaDefragmentationContext {
    info: VmaDefragmentationInfo,
    stats: VmaDefragmentationStats,
    pending: Vec<VmaDefragmentationMove>,
    done: bool,
}
impl VmaDefragmentationContext {
    pub fn is_done(&self) -> bool { self.done }
    pub fn stats(&self) -> VmaDefragmentationStats { self.stats }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Virtual allocator: same metadata algorithms over a bare address range.
// ---------------------------------------------------------------------------
pub struct VmaVirtualBlock {
    metadata: VmaBlockMetadata,
    allocations: HashMap<u64, (u64, u64, usize)>, // id -> (offset, size, user_data)
    next_id: u64,
}
impl VmaVirtualBlock {
    pub fn create(info: &VmaVirtualBlockCreateInfo) -> VmaResult<Self> {
        if info.size == 0 { return Err(VkResult::ErrorInitializationFailed); }
        let algorithm = if info.flags & virtual_block_create::LINEAR_ALGORITHM != 0 {
            VmaBlockAlgorithm::Linear
        } else { VmaBlockAlgorithm::Tlsf };
        Ok(Self { metadata: VmaBlockMetadata::new(info.size, algorithm, 1),
            allocations: HashMap::new(), next_id: 1 })
    }
    pub fn is_empty(&self) -> bool { self.allocations.is_empty() }
    pub fn allocate(&mut self, info: &VmaVirtualAllocationCreateInfo)
                    -> VmaResult<(VmaVirtualAllocation, u64)> {
        if info.size == 0 { return Err(VkResult::ErrorInitializationFailed); }
        let id = self.next_id;
        let upper = info.flags & virtual_allocation_create::UPPER_ADDRESS != 0;
        let offset = self.metadata.allocate(id, info.size, info.alignment.max(1),
            VmaSuballocationType::Unknown,
            info.flags & virtual_allocation_create::STRATEGY_MASK, upper)
            .ok_or(VkResult::ErrorOutOfDeviceMemory)?;
        self.next_id += 1;
        self.allocations.insert(id, (offset, info.size, info.user_data));
        Ok((VmaVirtualAllocation(id), offset))
    }
    pub fn free(&mut self, allocation: VmaVirtualAllocation) {
        if self.allocations.remove(&allocation.0).is_some() {
            self.metadata.free(allocation.0);
        }
    }
    pub fn clear(&mut self) {
        self.allocations.clear();
        self.metadata.clear();
    }
    pub fn allocation_info(&self, allocation: VmaVirtualAllocation)
                           -> Option<VmaVirtualAllocationInfo> {
        self.allocations.get(&allocation.0).map(|(offset, size, user_data)| {
            VmaVirtualAllocationInfo { offset: *offset, size: *size, user_data: *user_data }
        })
    }
    pub fn set_allocation_user_data(&mut self, allocation: VmaVirtualAllocation,
                                    user_data: usize) {
        if let Some(entry) = self.allocations.get_mut(&allocation.0) { entry.2 = user_data; }
    }
    pub fn statistics(&self) -> VmaStatistics { self.detailed_statistics().statistics }
    pub fn detailed_statistics(&self) -> VmaDetailedStatistics {
        let mut stats = VmaDetailedStatistics::default();
        self.metadata.add_to_statistics(&mut stats);
        stats.finish()
    }
    pub fn build_stats_string(&self, detailed: bool) -> String {
        let stats = self.detailed_statistics();
        let mut out = format!(
            "{{\"Size\": {}, \"AllocationCount\": {}, \"AllocationBytes\": {}, \
             \"UnusedRangeCount\": {}",
            self.metadata.size, stats.statistics.allocation_count,
            stats.statistics.allocation_bytes, stats.unused_range_count);
        if detailed {
            out.push_str(", \"Allocations\": [");
            let mut first = true;
            for s in self.metadata.suballocations() {
                if s.is_free() { continue; }
                if !first { out.push(','); }
                first = false;
                out.push_str(&format!("{{\"Offset\": {}, \"Size\": {}}}", s.offset, s.size));
            }
            out.push(']');
        }
        out.push_str("}\n");
        out
    }
}

// ---------------------------------------------------------------------------
// Convenience constructor with a typical discrete-GPU memory layout, plus
// free-function spellings of the main entry points.
// ---------------------------------------------------------------------------
pub fn typical_discrete_memory_properties() -> VkPhysicalDeviceMemoryProperties {
    use vk_mem_prop::*;
    let mut props = VkPhysicalDeviceMemoryProperties::default();
    props.memory_heap_count = 2;
    props.memory_heaps[0] = VkMemoryHeap { size: 8 * 1024 * 1024 * 1024, flags: vk_heap::DEVICE_LOCAL };
    props.memory_heaps[1] = VkMemoryHeap { size: 16 * 1024 * 1024 * 1024, flags: 0 };
    props.memory_type_count = 4;
    props.memory_types[0] = VkMemoryType { property_flags: DEVICE_LOCAL, heap_index: 0 };
    props.memory_types[1] = VkMemoryType { property_flags: HOST_VISIBLE | HOST_COHERENT, heap_index: 1 };
    props.memory_types[2] = VkMemoryType {
        property_flags: DEVICE_LOCAL | HOST_VISIBLE | HOST_COHERENT, heap_index: 0 };
    props.memory_types[3] = VkMemoryType {
        property_flags: HOST_VISIBLE | HOST_COHERENT | HOST_CACHED, heap_index: 1 };
    props
}
pub fn vma_create_allocator(info: VmaAllocatorCreateInfo,
                            backend: Box<dyn VulkanBackend>) -> VmaResult<VmaAllocator> {
    VmaAllocator::create(info, backend)
}
pub fn vma_create_virtual_block(info: &VmaVirtualBlockCreateInfo) -> VmaResult<VmaVirtualBlock> {
    VmaVirtualBlock::create(info)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allocator() -> VmaAllocator {
        let mut info = VmaAllocatorCreateInfo::default();
        info.memory_properties = typical_discrete_memory_properties();
        info.preferred_large_heap_block_size = 1024 * 1024; // 1 MiB blocks
        info.physical_device_properties.limits.buffer_image_granularity = 1;
        VmaAllocator::create(info, Box::new(InMemoryBackend::new())).unwrap()
    }
    fn req(size: u64) -> VkMemoryRequirements {
        VkMemoryRequirements { size, alignment: 16, memory_type_bits: 0xF }
    }
    fn gpu_only() -> VmaAllocationCreateInfo {
        VmaAllocationCreateInfo { usage: VmaMemoryUsage::GpuOnly, ..Default::default() }
    }

    #[test]
    fn flag_values_match_header() {
        assert_eq!(allocation_create::DEDICATED_MEMORY, 1);
        assert_eq!(allocation_create::STRATEGY_MASK, 0x7_0000);
        assert_eq!(pool_create::LINEAR_ALGORITHM, 4);
        assert_eq!(VmaMemoryUsage::AutoPreferHost as u32, 9);
        assert_eq!(VMA_DEFAULT_LARGE_HEAP_BLOCK_SIZE, 256 * 1024 * 1024);
    }

    #[test]
    fn memory_type_selection_by_usage() {
        let a = allocator();
        // GPU-only prefers device-local type 0.
        assert_eq!(a.find_memory_type_index(0xF, &gpu_only()).unwrap(), 0);
        // CPU-only requires host visible+coherent; type 1 is first match
        // with zero cost (no preferred flags).
        let cpu = VmaAllocationCreateInfo { usage: VmaMemoryUsage::CpuOnly, ..Default::default() };
        assert_eq!(a.find_memory_type_index(0xF, &cpu).unwrap(), 1);
        // GPU-to-CPU prefers cached: type 3.
        let readback = VmaAllocationCreateInfo { usage: VmaMemoryUsage::GpuToCpu, ..Default::default() };
        assert_eq!(a.find_memory_type_index(0xF, &readback).unwrap(), 3);
        // Restricted bits are honoured.
        assert_eq!(a.find_memory_type_index(0b0010, &gpu_only()).unwrap(), 1);
        // Impossible required flags fail.
        let bad = VmaAllocationCreateInfo { required_flags: vk_mem_prop::LAZILY_ALLOCATED,
            ..Default::default() };
        assert_eq!(a.find_memory_type_index(0xF, &bad), Err(VkResult::ErrorFeatureNotPresent));
    }

    #[test]
    fn suballocation_reuses_freed_space() {
        let mut a = allocator();
        let x = a.allocate_memory(&req(4096), &gpu_only()).unwrap();
        let y = a.allocate_memory(&req(4096), &gpu_only()).unwrap();
        let xi = a.allocation_info(x).unwrap();
        let yi = a.allocation_info(y).unwrap();
        assert_eq!(xi.device_memory, yi.device_memory); // same block
        assert!(yi.offset >= xi.offset + 4096);
        a.free_memory(x);
        let z = a.allocate_memory(&req(2048), &gpu_only()).unwrap();
        assert_eq!(a.allocation_info(z).unwrap().offset, xi.offset); // hole reused
        let stats = a.calculate_statistics();
        assert_eq!(stats.total.statistics.allocation_count, 2);
        assert_eq!(stats.total.statistics.allocation_bytes, 4096 + 2048);
        a.free_memory(y);
        a.free_memory(z);
        assert_eq!(a.leaked_allocation_count(), 0);
    }

    #[test]
    fn large_allocation_is_dedicated() {
        let mut a = allocator();
        // > half of the 1 MiB preferred block.
        let big = a.allocate_memory(&req(600_000), &gpu_only()).unwrap();
        let info = a.allocation_info2(big).unwrap();
        assert!(info.dedicated_memory);
        assert_eq!(info.block_size, 600_000);
        a.free_memory(big);
        assert_eq!(a.device_memory_count(), 0);
    }

    #[test]
    fn never_allocate_and_mapped_copy() {
        let mut a = allocator();
        let mut info = VmaAllocationCreateInfo { usage: VmaMemoryUsage::CpuToGpu,
            flags: allocation_create::NEVER_ALLOCATE, ..Default::default() };
        assert!(a.allocate_memory(&req(1024), &info).is_err());
        info.flags = allocation_create::MAPPED;
        let alloc = a.allocate_memory(&req(1024), &info).unwrap();
        a.copy_memory_to_allocation(b"hello vma", alloc, 8).unwrap();
        let mut buf = [0u8; 9];
        a.copy_allocation_to_memory(alloc, 8, &mut buf).unwrap();
        assert_eq!(&buf, b"hello vma");
        a.free_memory(alloc);
    }

    #[test]
    fn linear_pool_stack_and_upper_address() {
        let mut a = allocator();
        let pool = a.create_pool(&VmaPoolCreateInfo { memory_type_index: 1,
            flags: pool_create::LINEAR_ALGORITHM, block_size: 64 * 1024,
            max_block_count: 1, ..Default::default() }).unwrap();
        let info = VmaAllocationCreateInfo { pool, ..Default::default() };
        let x = a.allocate_memory(&req(1000), &info).unwrap();
        let y = a.allocate_memory(&req(1000), &info).unwrap();
        assert!(a.allocation_info(y).unwrap().offset > a.allocation_info(x).unwrap().offset);
        let upper_info = VmaAllocationCreateInfo { pool,
            flags: allocation_create::UPPER_ADDRESS, ..Default::default() };
        let z = a.allocate_memory(&req(1000), &upper_info).unwrap();
        assert!(a.allocation_info(z).unwrap().offset >= 64 * 1024 - 1024);
        // Freeing the stack top lets the next allocation reuse its space.
        let y_off = a.allocation_info(y).unwrap().offset;
        a.free_memory(y);
        let w = a.allocate_memory(&req(500), &info).unwrap();
        assert_eq!(a.allocation_info(w).unwrap().offset, y_off);
        a.destroy_pool(pool);
    }

    #[test]
    fn buffer_and_image_creation() {
        let mut a = allocator();
        let (buffer, alloc) = a.create_buffer(
            &VkBufferCreateInfo { size: 8192, usage: vk_buffer_usage::VERTEX,
                sharing_mode_exclusive: true }, &gpu_only()).unwrap();
        assert_eq!(a.allocation_info(alloc).unwrap().size, 8192);
        a.destroy_buffer(buffer, alloc);
        let (image, alloc) = a.create_image(&VkImageCreateInfo {
            extent: VkExtent3D { width: 64, height: 64, depth: 1 },
            usage: vk_image_usage::SAMPLED, ..Default::default() }, &gpu_only()).unwrap();
        assert_eq!(a.allocation_info(alloc).unwrap().size, 64 * 64 * 4);
        a.destroy_image(image, alloc);
        assert_eq!(a.leaked_allocation_count(), 0);
    }

    #[test]
    fn virtual_allocator() {
        let mut block = VmaVirtualBlock::create(&VmaVirtualBlockCreateInfo {
            size: 1 << 20, flags: 0 }).unwrap();
        assert!(block.is_empty());
        let (x, x_off) = block.allocate(&VmaVirtualAllocationCreateInfo {
            size: 4096, alignment: 256, flags: 0, user_data: 7 }).unwrap();
        let (y, _) = block.allocate(&VmaVirtualAllocationCreateInfo {
            size: 4096, alignment: 256, flags: 0, user_data: 0 }).unwrap();
        assert_eq!(x_off, 0);
        assert_eq!(block.allocation_info(x).unwrap().user_data, 7);
        block.free(x);
        let (_, z_off) = block.allocate(&VmaVirtualAllocationCreateInfo {
            size: 1024, alignment: 16, flags: 0, user_data: 0 }).unwrap();
        assert_eq!(z_off, 0);
        assert_eq!(block.statistics().allocation_count, 2);
        block.clear();
        assert!(block.is_empty());
        let _ = y;
    }

    #[test]
    fn defragmentation_moves_allocation_down() {
        let mut a = allocator();
        let x = a.allocate_memory(&req(256 * 1024), &gpu_only()).unwrap();
        let y = a.allocate_memory(&req(256 * 1024), &gpu_only()).unwrap();
        a.free_memory(x); // hole before y
        let y_off = a.allocation_info(y).unwrap().offset;
        assert!(y_off > 0);
        let mut ctx = a.begin_defragmentation(&VmaDefragmentationInfo::default());
        let moves = a.begin_defragmentation_pass(&mut ctx).unwrap();
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0].src_allocation, y);
        a.end_defragmentation_pass(&mut ctx, &moves);
        assert_eq!(a.allocation_info(y).unwrap().offset, 0);
        let stats = a.end_defragmentation(ctx);
        assert_eq!(stats.allocations_moved, 1);
        a.free_memory(y);
    }

    #[test]
    fn granularity_conflict_table() {
        use VmaSuballocationType::*;
        assert!(vma_is_buffer_image_granularity_conflict(Buffer, ImageOptimal));
        assert!(!vma_is_buffer_image_granularity_conflict(Buffer, ImageLinear));
        assert!(vma_is_buffer_image_granularity_conflict(ImageLinear, ImageOptimal));
        assert!(!vma_is_buffer_image_granularity_conflict(Free, ImageOptimal));
        assert!(vma_is_buffer_image_granularity_conflict(Unknown, Buffer));
    }

    #[test]
    fn stats_json_and_budget() {
        let mut a = allocator();
        let x = a.allocate_memory(&req(4096), &gpu_only()).unwrap();
        a.set_allocation_name(x, Some("test\"alloc".to_string()));
        let json = a.build_stats_string(true);
        assert!(json.contains("\"AllocationCount\": 1"));
        assert!(json.contains("test\\\"alloc"));
        let budgets = a.heap_budgets();
        assert_eq!(budgets.len(), 2);
        assert!(budgets[0].usage >= 1024 * 1024);
        a.free_memory(x);
    }
}
