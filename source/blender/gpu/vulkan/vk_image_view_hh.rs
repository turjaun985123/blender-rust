//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_image_view.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_image_view.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 69;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Whether the view is arrayed (VKImageViewArrayed).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ImageViewArrayed { #[default] NotArrayed, Arrayed }

/// Usage categories for image views.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ImageViewUsage { #[default] ShaderRead, ShaderWrite, Attachment, Readback }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct IndexRange { pub start: i32, pub size: i32 }
impl IndexRange {
    pub fn new(start: i32, size: i32) -> Self { Self { start, size } }
    pub fn end(&self) -> i32 { self.start + self.size }
    pub fn is_empty(&self) -> bool { self.size <= 0 }
}

/// Identity of an image view; equality drives the texture view cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VkImageViewInfo {
    pub usage: ImageViewUsage,
    pub layer_range: IndexRange,
    pub mip_range: IndexRange,
    pub swizzle_data: u32,
    pub arrayed: ImageViewArrayed,
    pub vk_format: u32,
    pub vk_image_aspects: u32,
}
impl VkImageViewInfo {
    pub fn swizzle(&self) -> [u8; 4] { self.swizzle_data.to_le_bytes() }
    pub fn set_swizzle(&mut self, swizzle: [u8; 4]) {
        self.swizzle_data = u32::from_le_bytes(swizzle);
    }
    /// VkImageViewType derived from layer count and arrayed flag
    /// (2D = 1, 2D_ARRAY = 5, 3D = 2, CUBE = 3, CUBE_ARRAY = 6).
    pub fn view_type(&self, is_3d: bool, is_cube: bool) -> u32 {
        if is_3d { return 2; }
        if is_cube {
            return if self.layer_range.size > 6 { 6 } else { 3 };
        }
        if self.arrayed == ImageViewArrayed::Arrayed || self.layer_range.size > 1 { 5 } else { 1 }
    }
}
impl Default for VkImageViewInfo {
    fn default() -> Self {
        Self {
            usage: ImageViewUsage::ShaderRead,
            layer_range: IndexRange::new(0, 1),
            mip_range: IndexRange::new(0, 1),
            swizzle_data: u32::from_le_bytes(*b"rgba"),
            arrayed: ImageViewArrayed::NotArrayed,
            vk_format: 0,
            vk_image_aspects: 1,
        }
    }
}

/// Created image view handle plus its info.
#[derive(Clone, Debug)]
pub struct VkImageView {
    handle: u64,
    format: u32,
    pub info: VkImageViewInfo,
    pub name: String,
}
impl VkImageView {
    pub fn new(handle: u64, info: VkImageViewInfo, name: impl Into<String>) -> Self {
        Self { handle, format: info.vk_format, info, name: name.into() }
    }
    pub fn vk_handle(&self) -> u64 {
        debug_assert!(self.handle != 0);
        self.handle
    }
    pub fn vk_format(&self) -> u32 { self.format }
    pub fn is_valid(&self) -> bool { self.handle != 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn info_equality_and_swizzle() {
        let mut a = VkImageViewInfo::default();
        let b = a;
        assert_eq!(a, b);
        a.set_swizzle(*b"bgra");
        assert_ne!(a, b);
        assert_eq!(a.swizzle(), *b"bgra");
        assert_eq!(a.view_type(false, false), 1);
        a.layer_range = IndexRange::new(0, 4);
        assert_eq!(a.view_type(false, false), 5);
    }
}
