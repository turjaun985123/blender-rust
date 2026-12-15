//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_pixel_buffer.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_pixel_buffer.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 43;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Host-visible pixel buffer used for texture upload/download.
#[derive(Debug)]
pub struct VkPixelBuffer {
    pub buffer: u64,
    pub size: usize,
    pub buffer_initialized: bool,
    pub buffer_memory_export: bool,
    pub mapped: bool,
    data: Vec<u8>,
}
impl VkPixelBuffer {
    pub fn new(size: usize) -> Self {
        Self {
            buffer: 0, size, buffer_initialized: false,
            buffer_memory_export: false, mapped: false, data: vec![0; size],
        }
    }
    pub fn create(&mut self, handle: u64, memory_export: bool) {
        self.buffer = handle;
        self.buffer_memory_export = memory_export;
        self.buffer_initialized = true;
    }
    pub fn map(&mut self) -> Option<&mut [u8]> {
        if !self.buffer_initialized { return None; }
        self.mapped = true;
        Some(&mut self.data)
    }
    pub fn unmap(&mut self) { self.mapped = false; }
    pub fn get_size(&self) -> usize { self.size }
    /// Native handle for external sharing; 0 when not exported.
    pub fn get_native_handle(&self) -> u64 {
        if self.buffer_memory_export { self.buffer } else { 0 }
    }
    pub fn buffer_get(&self) -> u64 { self.buffer }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pixel_buffer() {
        let mut pb = VkPixelBuffer::new(16);
        assert!(pb.map().is_none());
        pb.create(5, true);
        pb.map().unwrap()[0] = 9;
        pb.unmap();
        assert_eq!(pb.get_size(), 16);
        assert_eq!(pb.get_native_handle(), 5);
    }
}
