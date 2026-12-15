//! Access descriptions for draw/dispatch nodes. Bound resources live in the
//! state manager; a node records how it touches them here, and building its
//! render-graph links turns these entries into versioned links.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/vk_resource_access_info.hh";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written";

pub type VkAccessFlags = u32;
pub type VkImageAspectFlags = u32;
pub type ResourceHandle = u64;
/// Opaque image handle stand-in (driver handle value).
pub type VkImage = u64;

pub const VK_IMAGE_ASPECT_COLOR_BIT: VkImageAspectFlags = 0x1;
pub const VK_IMAGE_ASPECT_DEPTH_BIT: VkImageAspectFlags = 0x2;
pub const VK_IMAGE_ASPECT_STENCIL_BIT: VkImageAspectFlags = 0x4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkImageLayout {
    Undefined = 0,
    General = 1,
    ColorAttachmentOptimal = 2,
    DepthStencilAttachmentOptimal = 3,
    DepthAttachmentOptimal = 1_000_241_001,
    StencilAttachmentOptimal = 1_000_241_003,
    RenderingLocalReadKhr = 1_000_232_000,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VkSubImageRange {
    pub mipmap_level: u32,
    pub mipmap_count: u32,
    pub layer_base: u32,
    pub layer_count: u32,
}
impl Default for VkSubImageRange {
    fn default() -> Self {
        Self { mipmap_level: 0, mipmap_count: u32::MAX, layer_base: 0, layer_count: u32::MAX }
    }
}

/// How a node accesses one image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VkImageAccess {
    pub vk_image: VkImage,
    pub vk_access_flags: VkAccessFlags,
    pub vk_image_aspect: VkImageAspectFlags,
    /// Sub-range tracked inside a rendering scope; whole image by default.
    pub subimage: VkSubImageRange,
}

/// How a node accesses one buffer (already a tracked-resource handle).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VkBufferAccess {
    pub handle: ResourceHandle,
    pub vk_access_flags: VkAccessFlags,
}

/// All resource accesses of one draw/dispatch node. Non-copyable upstream;
/// here it is simply not `Copy`.
#[derive(Clone, Debug, Default)]
pub struct VkResourceAccessInfo {
    pub buffers: Vec<VkBufferAccess>,
    pub images: Vec<VkImageAccess>,
}

impl VkResourceAccessInfo {
    pub fn is_empty(&self) -> bool {
        self.buffers.is_empty() && self.images.is_empty()
    }
    /// Behaviour (layout choice, link building, reset) is defined with the
    /// implementation file; see `vk_resource_access_info_cc`.
    pub fn counts(&self) -> (usize, usize) {
        (self.buffers.len(), self.images.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_cover_whole_image() {
        let access = VkImageAccess {
            vk_image: 7,
            vk_access_flags: 0x20,
            vk_image_aspect: VK_IMAGE_ASPECT_COLOR_BIT,
            subimage: VkSubImageRange::default(),
        };
        assert_eq!(access.subimage.mipmap_count, u32::MAX);
        assert!(VkResourceAccessInfo::default().is_empty());
    }
}
