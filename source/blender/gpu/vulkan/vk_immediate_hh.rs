//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_immediate.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_immediate.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 52;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Immediate-mode vertex streaming state: one active staging buffer with
/// a write cursor; sub-buffers are carved out per draw.
#[derive(Debug, Default)]
pub struct VkImmediate {
    pub active_buffer: u64,
    pub buffer_capacity: u64,
    pub buffer_offset: u64,
    pub current_subbuffer_len: u64,
    pub vertex_attribute_count: usize,
    pub begun: bool,
    pub draws: u64,
}
impl VkImmediate {
    pub fn new() -> Self { Self::default() }
    pub fn begin(&mut self) {
        self.begun = true;
        self.current_subbuffer_len = 0;
    }
    pub fn end(&mut self) {
        self.begun = false;
        self.draws += 1;
    }
    /// (buffer, offset) pair for the current sub-buffer.
    pub fn active_buffer(&self) -> (u64, u64) {
        (self.active_buffer, self.buffer_offset)
    }
    pub fn buffer_bytes_free(&self) -> u64 {
        self.buffer_capacity.saturating_sub(self.buffer_offset + self.current_subbuffer_len)
    }
    /// Ensure `bytes_needed` fit with `offset_alignment`; returns true when
    /// a new (larger) buffer must be allocated by the caller.
    pub fn ensure_space(&mut self, bytes_needed: u64, offset_alignment: u64) -> bool {
        let align = offset_alignment.max(1);
        let aligned_offset = (self.buffer_offset + self.current_subbuffer_len + align - 1)
            / align * align;
        if self.active_buffer == 0 || aligned_offset + bytes_needed > self.buffer_capacity {
            return true;
        }
        self.buffer_offset = aligned_offset;
        self.current_subbuffer_len = bytes_needed;
        false
    }
    pub fn set_buffer(&mut self, handle: u64, capacity: u64) {
        self.active_buffer = handle;
        self.buffer_capacity = capacity;
        self.buffer_offset = 0;
        self.current_subbuffer_len = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn carving() {
        let mut imm = VkImmediate::new();
        assert!(imm.ensure_space(64, 16));
        imm.set_buffer(1, 1024);
        assert!(!imm.ensure_space(64, 16));
        assert_eq!(imm.buffer_bytes_free(), 1024 - 64);
        assert!(!imm.ensure_space(32, 16));
        assert_eq!(imm.buffer_offset, 64);
        assert!(imm.ensure_space(4096, 16));
    }
}
