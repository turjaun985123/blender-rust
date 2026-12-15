//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_immediate.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_immediate.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 169;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: draw recording and buffer growth modelled; no vertex upload to GPU buffer";

/// Growth policy for the immediate staging buffer: double until it fits,
/// with a floor so tiny draws do not thrash allocations.
pub fn new_buffer_size(current: u64, needed: u64) -> u64 {
    let mut size = current.max(64 * 1024);
    while size < needed {
        size = size.saturating_mul(2);
    }
    size
}

/// Immediate draw bookkeeping.
#[derive(Debug, Default)]
pub struct ImmediateImpl {
    pub buffer_handle: u64,
    pub capacity: u64,
    pub offset: u64,
    pub subbuffer_len: u64,
    pub vertex_count: u32,
    pub primitive_type: u32,
    pub draws: u64,
    pub reallocations: u64,
    next_handle: u64,
}
impl ImmediateImpl {
    pub fn new() -> Self { Self { next_handle: 1, ..Self::default() } }
    fn allocate(&mut self, size: u64) {
        self.buffer_handle = self.next_handle;
        self.next_handle += 1;
        self.capacity = size;
        self.offset = 0;
        self.reallocations += 1;
    }
    /// Reserve space for `vertex_count` vertices of `stride` bytes.
    /// Returns the byte offset of the reserved region.
    pub fn reserve(&mut self, vertex_count: u32, stride: u64, alignment: u64) -> u64 {
        let bytes = vertex_count as u64 * stride;
        let align = alignment.max(1);
        let aligned = (self.offset + self.subbuffer_len + align - 1) / align * align;
        if self.buffer_handle == 0 || aligned + bytes > self.capacity {
            let size = new_buffer_size(self.capacity, bytes);
            self.allocate(size);
            self.subbuffer_len = bytes;
            self.vertex_count = vertex_count;
            return 0;
        }
        self.offset = aligned;
        self.subbuffer_len = bytes;
        self.vertex_count = vertex_count;
        self.offset
    }
    pub fn draw(&mut self, primitive_type: u32) {
        self.primitive_type = primitive_type;
        self.draws += 1;
    }
    pub fn end(&mut self) {
        self.subbuffer_len = 0;
        self.vertex_count = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn growth() {
        assert_eq!(new_buffer_size(0, 10), 64 * 1024);
        assert_eq!(new_buffer_size(64 * 1024, 200 * 1024), 256 * 1024);
        let mut imm = ImmediateImpl::new();
        assert_eq!(imm.reserve(3, 16, 16), 0);
        assert_eq!(imm.reserve(3, 16, 16), 48);
        imm.draw(3);
        assert_eq!(imm.draws, 1);
    }
}
