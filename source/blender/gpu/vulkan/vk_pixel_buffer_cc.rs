//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_pixel_buffer.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_pixel_buffer.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 122;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: mapping modelled on host storage; no VMA map/export calls";

/// Implementation-side pixel buffer.
#[derive(Debug, Default)]
pub struct PixelBufferImpl {
    pub handle: u64,
    pub size: usize,
    pub initialized: bool,
    pub memory_export: bool,
    pub map_count: u64,
    pub exported_handle: u64,
    data: Vec<u8>,
}
impl PixelBufferImpl {
    pub fn new(size: usize) -> Self {
        Self { size, data: vec![0; size], ..Self::default() }
    }
    pub fn create(&mut self, handle: u64, memory_export: bool) {
        self.handle = handle;
        self.memory_export = memory_export;
        self.initialized = true;
        if memory_export { self.exported_handle = handle; }
    }
    pub fn map(&mut self) -> Option<&mut [u8]> {
        if !self.initialized { return None; }
        self.map_count += 1;
        Some(&mut self.data)
    }
    pub fn unmap(&mut self) {}
    pub fn get_native_handle(&self) -> u64 { self.exported_handle }
    pub fn get_size(&self) -> usize { self.size }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn impl_buffer() {
        let mut pb = PixelBufferImpl::new(8);
        pb.create(3, false);
        assert_eq!(pb.get_native_handle(), 0);
        pb.map().unwrap()[1] = 4;
        assert_eq!(pb.map_count, 1);
        assert_eq!(pb.get_size(), 8);
    }
}
