//! vk_buffer port over local stand-ins (see STATUS).

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_buffer.cc";
pub const ORIGINAL_LINES: u32 = 301;
pub const STATUS: &str = "written-partial: vmaCreateBufferWithAlignment/map/flush and timeline waits substituted by device stand-in; sizing/failure/readback logic ported";

pub type ResourceHandle = u64;
pub type TimelineValue = u64;
pub const VK_WHOLE_SIZE: u64 = u64::MAX;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkBufferHandle(pub u64);

#[derive(Clone, Copy, Debug, Default)]
pub struct BufferCreateInfo {
    pub usage: u32,
    pub allocation_flags: u32,
    pub export_memory: bool,
    pub alignment: u64,
}
pub mod buffer_usage {
    pub const TRANSFER_SRC: u32 = 0x1;
    pub const TRANSFER_DST: u32 = 0x2;
    pub const UNIFORM_TEXEL_BUFFER: u32 = 0x4;
    pub const STORAGE_TEXEL_BUFFER: u32 = 0x8;
    pub const UNIFORM_BUFFER: u32 = 0x10;
    pub const STORAGE_BUFFER: u32 = 0x20;
    pub const INDEX_BUFFER: u32 = 0x40;
    pub const VERTEX_BUFFER: u32 = 0x80;
    pub const INDIRECT_BUFFER: u32 = 0x100;
    pub const SHADER_DEVICE_ADDRESS: u32 = 0x20000;
}
pub mod allocation_flags {
    pub const HOST_ACCESS_SEQUENTIAL_WRITE: u32 = 0x400;
    pub const HOST_ACCESS_RANDOM: u32 = 0x800;
    pub const DEDICATED_MEMORY: u32 = 0x1;
}

/// Allocator/device stand-in with failure knobs mirroring VMA results.
#[derive(Clone, Debug)]
pub struct BufferDevice {
    pub maintenance4_max_buffer_size: Option<u64>,
    pub allocation_succeeds: bool,
    pub host_visible: bool,
    pub map_succeeds: bool,
    pub flush_succeeds: bool,
    pub invalidate_succeeds: bool,
    pub external_memory: bool,
    pub debug_gpu: bool,
    pub queue_family_index: u32,
    pub next_handle: u64,
    pub registered: Vec<(ResourceHandle, VkBufferHandle)>,
    pub deregistered: Vec<ResourceHandle>,
    pub stamp_bumps: Vec<ResourceHandle>,
    pub labels: Vec<String>,
}
impl Default for BufferDevice {
    fn default() -> Self {
        Self {
            maintenance4_max_buffer_size: None,
            allocation_succeeds: true,
            host_visible: true,
            map_succeeds: true,
            flush_succeeds: true,
            invalidate_succeeds: true,
            external_memory: false,
            debug_gpu: false,
            queue_family_index: 0,
            next_handle: 1,
            registered: Vec::new(),
            deregistered: Vec::new(),
            stamp_bumps: Vec::new(),
            labels: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BufferNode {
    UpdateBuffer { dst: ResourceHandle, data: Vec<u8> },
    FillBuffer { dst: ResourceHandle, data: u32, size: u64 },
    SynchronizeReadback { buffer: ResourceHandle },
}

#[derive(Default)]
pub struct VkBuffer {
    size: u64,
    alloc_size: u64,
    resource_handle: ResourceHandle,
    vk_handle: VkBufferHandle,
    allocation_failed: bool,
    mapped: Option<Vec<u8>>,
    device_address: u64,
    export_memory: bool,
    debug_name: String,
    pub nodes: Vec<BufferNode>,
    pub async_timeline: TimelineValue,
    pub rendering_end_count: u32,
    pub flush_count: u32,
}

pub fn ceil_to_multiple(value: u64, multiple: u64) -> u64 {
    value.div_ceil(multiple) * multiple
}

impl VkBuffer {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn is_allocated(&self) -> bool {
        self.vk_handle.0 != 0
    }
    pub fn create(
        &mut self,
        device: &mut BufferDevice,
        size: u64,
        info: BufferCreateInfo,
        debug_name: &str,
    ) -> bool {
        debug_assert!(!self.is_allocated());
        debug_assert!(self.mapped.is_none());
        if self.allocation_failed {
            return false;
        }
        self.size = size;
        self.alloc_size = ceil_to_multiple(size.max(16), 16);
        self.export_memory = info.export_memory;
        self.debug_name = debug_name.to_string();
        if let Some(max_size) = device.maintenance4_max_buffer_size {
            if self.alloc_size > max_size {
                self.size = 0;
                self.alloc_size = 0;
                self.allocation_failed = true;
                return false;
            }
        }
        if !device.allocation_succeeds {
            self.size = 0;
            self.alloc_size = 0;
            self.allocation_failed = true;
            return false;
        }
        self.vk_handle = VkBufferHandle(device.next_handle);
        device.next_handle += 1;
        self.resource_handle = self.vk_handle.0;
        device.registered.push((self.resource_handle, self.vk_handle));
        if info.usage & buffer_usage::SHADER_DEVICE_ADDRESS != 0 {
            self.device_address = 0x1000_0000 + self.vk_handle.0 * 0x1000;
        }
        if device.debug_gpu && !debug_name.is_empty() {
            device.labels.push(debug_name.to_string());
        }
        let host_access = info.allocation_flags
            & (allocation_flags::HOST_ACCESS_RANDOM
                | allocation_flags::HOST_ACCESS_SEQUENTIAL_WRITE)
            != 0;
        if host_access && device.host_visible {
            self.map(device)
        } else {
            true
        }
    }
    fn map(&mut self, device: &BufferDevice) -> bool {
        if !device.map_succeeds {
            return false;
        }
        self.mapped = Some(vec![0; self.alloc_size as usize]);
        true
    }
    fn unmap(&mut self) {
        self.mapped = None;
    }
    pub fn is_mapped(&self) -> bool {
        self.mapped.is_some()
    }
    pub fn mapped_memory_get(&mut self) -> &mut [u8] {
        self.mapped.as_deref_mut().expect("buffer is not mapped")
    }
    pub fn size_get(&self) -> u64 { self.size }
    pub fn allocated_size_get(&self) -> u64 { self.alloc_size }
    pub fn resource_handle_get(&self) -> ResourceHandle { self.resource_handle }
    pub fn vk_handle_get(&self) -> VkBufferHandle { self.vk_handle }
    pub fn device_address_get(&self) -> u64 { self.device_address }
    pub fn has_device_address(&self) -> bool { self.device_address != 0 }
    pub fn export_memory_get(&self) -> bool { self.export_memory }
    pub fn is_async_readback_pending(&self) -> bool { self.async_timeline != 0 }

    pub fn update_immediately(&mut self, data: &[u8]) {
        self.update_sub_immediately(0, data);
    }
    pub fn update_sub_immediately(&mut self, offset: u64, data: &[u8]) {
        let mapped = self.mapped.as_deref_mut().expect("update needs mapped buffer");
        mapped[offset as usize..offset as usize + data.len()].copy_from_slice(data);
    }
    pub fn tag_host_written(&self, device: &mut BufferDevice) {
        device.stamp_bumps.push(self.resource_handle);
    }
    pub fn update_render_graph(&mut self, data: &[u8]) {
        debug_assert!(data.len() <= 65536);
        debug_assert!(data.len() % 4 == 0);
        self.nodes.push(BufferNode::UpdateBuffer {
            dst: self.resource_handle,
            data: data.to_vec(),
        });
    }
    pub fn clear(&mut self, clear_value: u32) {
        self.nodes.push(BufferNode::FillBuffer {
            dst: self.resource_handle,
            data: clear_value,
            size: self.alloc_size,
        });
    }
    pub fn flush(&self, device: &BufferDevice) -> bool {
        device.flush_succeeds
    }
    pub fn flush_mapped_memory(&self, device: &BufferDevice) -> bool {
        device.flush_succeeds
    }
    pub fn invalidate_mapped_memory(&self, device: &BufferDevice) -> bool {
        device.invalidate_succeeds
    }
    pub fn async_flush_to_host(&mut self) -> TimelineValue {
        self.rendering_end_count += 1;
        self.nodes.push(BufferNode::SynchronizeReadback { buffer: self.resource_handle });
        self.flush_count += 1;
        self.async_timeline = self.flush_count as TimelineValue;
        self.async_timeline
    }
    pub fn read_async(&mut self, device: &BufferDevice, out: &mut [u8]) -> bool {
        if self.mapped.is_none() {
            return false;
        }
        if self.async_timeline == 0 {
            self.async_flush_to_host();
        }
        self.async_timeline = 0;
        if !self.invalidate_mapped_memory(device) {
            return false;
        }
        let mapped = self.mapped.as_deref().unwrap();
        out.copy_from_slice(&mapped[..out.len()]);
        true
    }
    pub fn read(&mut self, device: &BufferDevice, out: &mut [u8]) -> bool {
        if !self.is_allocated() || self.mapped.is_none() || self.is_async_readback_pending() {
            return false;
        }
        self.rendering_end_count += 1;
        self.nodes.push(BufferNode::SynchronizeReadback { buffer: self.resource_handle });
        self.flush_count += 1;
        if !self.invalidate_mapped_memory(device) {
            return false;
        }
        let mapped = self.mapped.as_deref().unwrap();
        out.copy_from_slice(&mapped[..out.len()]);
        true
    }
    /// Exported device memory handle; allocation offset must be zero.
    pub fn export_memory_handle(&self, allocation_offset: u64) -> Option<u64> {
        if allocation_offset != 0 {
            debug_assert!(false, "exported allocation must start at zero");
            return None;
        }
        Some(self.vk_handle.0)
    }
    pub fn free(&mut self, device: &mut BufferDevice) -> bool {
        if self.is_mapped() {
            self.unmap();
        }
        if self.resource_handle != 0 {
            device.deregistered.push(self.resource_handle);
        }
        self.resource_handle = 0;
        self.vk_handle = VkBufferHandle(0);
        self.device_address = 0;
        true
    }
}
impl Drop for VkBuffer {
    fn drop(&mut self) {
        // Upstream destructor frees; here state is plain memory.
        self.mapped = None;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct VkBufferWithOffset {
    pub buffer: ResourceHandle,
    pub offset: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host_buffer(device: &mut BufferDevice, size: u64) -> VkBuffer {
        let mut buffer = VkBuffer::new();
        let info = BufferCreateInfo {
            usage: buffer_usage::STORAGE_BUFFER | buffer_usage::SHADER_DEVICE_ADDRESS,
            allocation_flags: allocation_flags::HOST_ACCESS_RANDOM,
            ..Default::default()
        };
        assert!(buffer.create(device, size, info, "test"));
        buffer
    }

    #[test]
    fn create_rounds_and_maps() {
        let mut device = BufferDevice::default();
        let mut buffer = host_buffer(&mut device, 20);
        assert_eq!(buffer.allocated_size_get(), 32);
        assert!(buffer.is_mapped());
        assert!(buffer.has_device_address());
        buffer.update_immediately(&[1, 2, 3, 4]);
        let mut out = [0u8; 4];
        assert!(buffer.read(&device, &mut out));
        assert_eq!(out, [1, 2, 3, 4]);
        assert!(buffer.free(&mut device));
        assert_eq!(device.deregistered.len(), 1);
    }

    #[test]
    fn allocation_failure_is_sticky() {
        let mut device = BufferDevice { allocation_succeeds: false, ..Default::default() };
        let mut buffer = VkBuffer::new();
        assert!(!buffer.create(&mut device, 64, BufferCreateInfo::default(), "x"));
        device.allocation_succeeds = true;
        assert!(!buffer.create(&mut device, 64, BufferCreateInfo::default(), "x"));
    }

    #[test]
    fn maintenance4_limit() {
        let mut device = BufferDevice {
            maintenance4_max_buffer_size: Some(64),
            ..Default::default()
        };
        let mut buffer = VkBuffer::new();
        assert!(!buffer.create(&mut device, 128, BufferCreateInfo::default(), "x"));
        assert_eq!(buffer.size_get(), 0);
    }

    #[test]
    fn graph_updates_and_clear() {
        let mut device = BufferDevice::default();
        let mut buffer = host_buffer(&mut device, 64);
        buffer.update_render_graph(&[9, 9, 9, 9]);
        buffer.clear(42);
        assert!(matches!(buffer.nodes[0], BufferNode::UpdateBuffer { .. }));
        assert!(matches!(buffer.nodes[1], BufferNode::FillBuffer { data: 42, size: 64, .. }));
    }
}
