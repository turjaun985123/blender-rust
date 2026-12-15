//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_memory.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_memory.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 30;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Information about an exported buffer/image allocation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkMemoryExport {
    /// Exported OS handle value.
    pub handle: u64,
    /// Allocated memory size (may exceed the request due to alignment).
    pub memory_size: u64,
    /// Offset of the specific buffer/image inside the allocation.
    pub memory_offset: u64,
}
impl VkMemoryExport {
    pub fn is_valid(&self) -> bool { self.handle != 0 && self.memory_size > 0 }
    pub fn end_offset(&self) -> u64 { self.memory_offset + self.memory_size }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn export_info() {
        let e = VkMemoryExport { handle: 9, memory_size: 4096, memory_offset: 256 };
        assert!(e.is_valid());
        assert_eq!(e.end_offset(), 4352);
        assert!(!VkMemoryExport::default().is_valid());
    }
}
