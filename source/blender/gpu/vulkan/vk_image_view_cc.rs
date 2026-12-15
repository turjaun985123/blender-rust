//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_image_view.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_image_view.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 65;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: view creation modelled as create-info derivation; no vkCreateImageView";

/// Component swizzle values (VkComponentSwizzle).
pub mod swizzle {
    pub const IDENTITY: u32 = 0;
    pub const ZERO: u32 = 1;
    pub const ONE: u32 = 2;
    pub const R: u32 = 3;
    pub const G: u32 = 4;
    pub const B: u32 = 5;
    pub const A: u32 = 6;
}
pub fn swizzle_from_char(c: u8) -> u32 {
    match c {
        b'r' => swizzle::R, b'g' => swizzle::G, b'b' => swizzle::B,
        b'a' => swizzle::A, b'0' => swizzle::ZERO, b'1' => swizzle::ONE,
        _ => swizzle::IDENTITY,
    }
}

/// Subresource range derived for view creation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SubresourceRange {
    pub aspect_mask: u32,
    pub base_mip_level: u32,
    pub level_count: u32,
    pub base_array_layer: u32,
    pub layer_count: u32,
}

/// Create-info record the implementation would hand to Vulkan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageViewCreateInfo {
    pub image: u64,
    pub view_type: u32,
    pub format: u32,
    pub components: [u32; 4],
    pub subresource_range: SubresourceRange,
}

pub fn build_create_info(
    image: u64, view_type: u32, format: u32, swizzle_chars: [u8; 4],
    aspect_mask: u32, mip_start: u32, mip_count: u32, layer_start: u32, layer_count: u32,
) -> ImageViewCreateInfo {
    ImageViewCreateInfo {
        image, view_type, format,
        components: swizzle_chars.map(swizzle_from_char),
        subresource_range: SubresourceRange {
            aspect_mask, base_mip_level: mip_start, level_count: mip_count.max(1),
            base_array_layer: layer_start, layer_count: layer_count.max(1),
        },
    }
}

/// Move semantics: the source handle is nulled after transfer.
#[derive(Debug, Default)]
pub struct ImageViewHandle { pub handle: u64, pub format: u32 }
impl ImageViewHandle {
    pub fn take(&mut self) -> ImageViewHandle {
        ImageViewHandle { handle: std::mem::take(&mut self.handle), format: self.format }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn create_info() {
        let info = build_create_info(7, 1, 44, *b"bgra", 1, 0, 1, 0, 1);
        assert_eq!(info.components, [swizzle::B, swizzle::G, swizzle::R, swizzle::A]);
        let mut h = ImageViewHandle { handle: 5, format: 44 };
        let moved = h.take();
        assert_eq!(h.handle, 0);
        assert_eq!(moved.handle, 5);
    }
}
