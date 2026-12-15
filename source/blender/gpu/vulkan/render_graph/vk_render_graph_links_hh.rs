//! Render-graph resource links: which resources a node touches and how.
//! Inputs link to resources read, outputs to resources modified; all links
//! live in one pair of vectors and nodes store index ranges into them.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/vk_render_graph_links.hh";
pub const ORIGINAL_LINES: u32 = 99;
pub const STATUS: &str = "written";

pub type VkAccessFlags = u32;
pub type ResourceHandle = u64;
pub const VK_ACCESS_SHADER_WRITE_BIT: VkAccessFlags = 0x40;
pub const VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT: VkAccessFlags = 0x100;
pub const VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT: VkAccessFlags = 0x400;
pub const VK_ACCESS_TRANSFER_WRITE_BIT: VkAccessFlags = 0x1000;
pub const VK_ACCESS_HOST_WRITE_BIT: VkAccessFlags = 0x4000;
/// Access bits that count as writing a resource.
pub const VK_ACCESS_WRITE_MASK: VkAccessFlags = VK_ACCESS_SHADER_WRITE_BIT
    | VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT
    | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT
    | VK_ACCESS_TRANSFER_WRITE_BIT
    | VK_ACCESS_HOST_WRITE_BIT;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ResourceWithStamp {
    pub handle: ResourceHandle,
    pub stamp: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkImageLayout {
    Undefined = 0,
    General = 1,
    ColorAttachmentOptimal = 2,
    DepthStencilAttachmentOptimal = 3,
    DepthStencilReadOnlyOptimal = 4,
    ShaderReadOnlyOptimal = 5,
    TransferSrcOptimal = 6,
    TransferDstOptimal = 7,
    Preinitialized = 8,
    DepthReadOnlyStencilAttachmentOptimal = 9,
    DepthAttachmentStencilReadOnlyOptimal = 10,
    DepthAttachmentOptimal = 1_000_241_001,
    StencilAttachmentOptimal = 1_000_241_003,
    PresentSrcKhr = 1_000_001_002,
    RenderingLocalReadKhr = 1_000_232_000,
}

pub type VkImageAspectFlags = u32;
pub const VK_IMAGE_ASPECT_NONE: VkImageAspectFlags = 0;
pub const VK_IMAGE_ASPECT_COLOR_BIT: VkImageAspectFlags = 0x1;
pub const VK_IMAGE_ASPECT_DEPTH_BIT: VkImageAspectFlags = 0x2;
pub const VK_IMAGE_ASPECT_STENCIL_BIT: VkImageAspectFlags = 0x4;
pub const VK_REMAINING_MIP_LEVELS: u32 = u32::MAX;
pub const VK_REMAINING_ARRAY_LAYERS: u32 = u32::MAX;

/// Layers/mip levels a link covers; defaults mean "the whole image".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VkSubImageRange {
    pub mipmap_level: u32,
    pub mipmap_count: u32,
    pub layer_base: u32,
    pub layer_count: u32,
}
impl Default for VkSubImageRange {
    fn default() -> Self {
        Self { mipmap_level: 0, mipmap_count: VK_REMAINING_MIP_LEVELS, layer_base: 0, layer_count: VK_REMAINING_ARRAY_LAYERS }
    }
}

/// One node's access to one resource; barrier generation reads the flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VkRenderGraphResource {
    pub resource: ResourceWithStamp,
    pub vk_access_flags: VkAccessFlags,
}
impl VkRenderGraphResource {
    pub fn has_write_access(&self) -> bool {
        self.vk_access_flags & VK_ACCESS_WRITE_MASK != 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VkRenderGraphBuffer {
    pub base: VkRenderGraphResource,
}
impl std::ops::Deref for VkRenderGraphBuffer {
    type Target = VkRenderGraphResource;
    fn deref(&self) -> &Self::Target { &self.base }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VkRenderGraphImage {
    pub base: VkRenderGraphResource,
    /// Layout the image must be in for this access; barriers transition to it.
    pub vk_image_layout: VkImageLayout,
    pub vk_image_aspect: VkImageAspectFlags,
    /// Sub-range bound, for layer-level layout tracking inside a scope.
    pub subimage: VkSubImageRange,
}
impl std::ops::Deref for VkRenderGraphImage {
    type Target = VkRenderGraphResource;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl Default for VkRenderGraphImage {
    fn default() -> Self {
        Self {
            base: VkRenderGraphResource { resource: ResourceWithStamp::default(), vk_access_flags: 0 },
            vk_image_layout: VkImageLayout::Undefined,
            vk_image_aspect: VK_IMAGE_ASPECT_NONE,
            subimage: VkSubImageRange::default(),
        }
    }
}

/// All links of the graph; nodes index into these instead of owning links,
/// which keeps node storage small and reallocations rare.
#[derive(Clone, Debug, Default)]
pub struct VkRenderGraphLinks {
    pub buffers: Vec<VkRenderGraphBuffer>,
    pub images: Vec<VkRenderGraphImage>,
}
impl VkRenderGraphLinks {
    pub fn clear(&mut self) {
        self.buffers.clear();
        self.images.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn write_mask_classifies_access() {
        let read = VkRenderGraphResource { resource: ResourceWithStamp { handle: 1, stamp: 0 }, vk_access_flags: 0x20 };
        assert!(!read.has_write_access());
        assert!(VkRenderGraphResource { vk_access_flags: VK_ACCESS_TRANSFER_WRITE_BIT, ..read }.has_write_access());
    }
    #[test]
    fn clear_empties_both_lists() {
        let mut links = VkRenderGraphLinks::default();
        links.images.push(VkRenderGraphImage::default());
        links.clear();
        assert!(links.buffers.is_empty() && links.images.is_empty());
    }
}
