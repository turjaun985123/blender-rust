//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_index_buffer.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_index_buffer.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 77;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Index element types (VkIndexType values).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IndexType { #[default] Uint16 = 0, Uint32 = 1, NoneKhr = 1_000_160_000 }
impl IndexType {
    pub fn byte_size(self) -> u64 {
        match self { Self::Uint16 => 2, Self::Uint32 => 4, Self::NoneKhr => 0 }
    }
    pub fn from_byte_size(size: u64) -> Self {
        if size <= 2 { Self::Uint16 } else { Self::Uint32 }
    }
}

/// GPU index buffer state.
#[derive(Debug, Default)]
pub struct VkIndexBuffer {
    pub buffer: u64,
    pub device_address: u64,
    pub index_count: u64,
    pub index_type: IndexType,
    pub allocated_size: u64,
    pub data_uploaded: bool,
    pub dirty: bool,
    pub host_data: Vec<u32>,
}
impl VkIndexBuffer {
    pub fn new(index_count: u64, index_type: IndexType) -> Self {
        Self { index_count, index_type, dirty: true, ..Self::default() }
    }
    pub fn vk_handle(&self) -> u64 { self.buffer }
    pub fn has_device_address(&self) -> bool { self.device_address != 0 }
    pub fn device_address_get(&self) -> u64 { self.device_address }
    pub fn vk_index_type(&self) -> IndexType { self.index_type }
    pub fn allocated_size_get(&self) -> u64 { self.allocated_size }
    pub fn needed_size(&self) -> u64 { self.index_count * self.index_type.byte_size() }
    pub fn allocate(&mut self, handle: u64, device_address: u64) {
        self.buffer = handle;
        self.device_address = device_address;
        self.allocated_size = self.needed_size();
    }
    pub fn ensure_updated(&mut self) {
        if self.dirty {
            self.data_uploaded = true;
            self.dirty = false;
        }
    }
    pub fn update_sub(&mut self, start: usize, data: &[u32]) {
        if self.host_data.len() < start + data.len() {
            self.host_data.resize(start + data.len(), 0);
        }
        self.host_data[start..start + data.len()].copy_from_slice(data);
        self.dirty = true;
    }
    pub fn read(&self, out: &mut [u32]) {
        let n = out.len().min(self.host_data.len());
        out[..n].copy_from_slice(&self.host_data[..n]);
    }
    /// Remove primitive-restart sentinel indices (max value for the type).
    pub fn strip_restart_indices(&mut self) {
        let sentinel = match self.index_type {
            IndexType::Uint16 => 0xffff,
            _ => 0xffff_ffff,
        };
        self.host_data.retain(|i| *i != sentinel);
        self.index_count = self.host_data.len() as u64;
        self.dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn index_buffer() {
        let mut buf = VkIndexBuffer::new(4, IndexType::Uint16);
        assert_eq!(buf.needed_size(), 8);
        buf.allocate(3, 0x1000);
        assert!(buf.has_device_address());
        buf.update_sub(0, &[0, 1, 0xffff, 2]);
        buf.strip_restart_indices();
        assert_eq!(buf.host_data, vec![0, 1, 2]);
        buf.ensure_updated();
        assert!(buf.data_uploaded && !buf.dirty);
    }
}
