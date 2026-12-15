//! Turning node access descriptions into render-graph links: writers get
//! the current stamp and bump it, readers share the current stamp.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/vk_resource_access_info.cc";
pub const ORIGINAL_LINES: u32 = 86;
pub const STATUS: &str = "written";

pub type VkAccessFlags = u32;
pub type VkImageAspectFlags = u32;
pub type ResourceHandle = u64;
pub type VkImage = u64;

pub const VK_ACCESS_SHADER_READ_BIT: VkAccessFlags = 0x20;
pub const VK_ACCESS_SHADER_WRITE_BIT: VkAccessFlags = 0x40;
pub const VK_ACCESS_INPUT_ATTACHMENT_READ_BIT: VkAccessFlags = 0x10;
pub const VK_ACCESS_COLOR_ATTACHMENT_READ_BIT: VkAccessFlags = 0x80;
pub const VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT: VkAccessFlags = 0x100;
pub const VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT: VkAccessFlags = 0x200;
pub const VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT: VkAccessFlags = 0x400;
pub const VK_ACCESS_WRITE_MASK: VkAccessFlags =
    0x40 | 0x100 | 0x400 | 0x1000 | 0x4000;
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkSubImageRange {
    pub mipmap_level: u32,
    pub mipmap_count: u32,
    pub layer_base: u32,
    pub layer_count: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VkImageAccess {
    pub vk_image: VkImage,
    pub vk_access_flags: VkAccessFlags,
    pub vk_image_aspect: VkImageAspectFlags,
    pub subimage: VkSubImageRange,
}

impl VkImageAccess {
    /// Layout implied by the access flags. Shader access stays in the
    /// general layout (read-only optimisation is an upstream TODO); color
    /// attachments use the local-read layout when the device supports it,
    /// so they can be read back as input attachments within the scope.
    pub fn to_vk_image_layout(&self, supports_local_read: bool) -> VkImageLayout {
        let flags = self.vk_access_flags;
        if flags & (VK_ACCESS_SHADER_READ_BIT | VK_ACCESS_SHADER_WRITE_BIT) != 0 {
            return VkImageLayout::General;
        }
        if flags
            & (VK_ACCESS_INPUT_ATTACHMENT_READ_BIT
                | VK_ACCESS_COLOR_ATTACHMENT_READ_BIT
                | VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT)
            != 0
        {
            return if supports_local_read {
                VkImageLayout::RenderingLocalReadKhr
            } else {
                VkImageLayout::ColorAttachmentOptimal
            };
        }
        if flags
            & (VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT
                | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT)
            != 0
        {
            return match self.vk_image_aspect {
                VK_IMAGE_ASPECT_DEPTH_BIT => VkImageLayout::DepthAttachmentOptimal,
                VK_IMAGE_ASPECT_STENCIL_BIT => VkImageLayout::StencilAttachmentOptimal,
                aspect => {
                    debug_assert_eq!(aspect, VK_IMAGE_ASPECT_DEPTH_BIT | VK_IMAGE_ASPECT_STENCIL_BIT);
                    VkImageLayout::DepthStencilAttachmentOptimal
                }
            };
        }
        debug_assert!(false, "access flags imply no layout");
        VkImageLayout::Undefined
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VkBufferAccess {
    pub handle: ResourceHandle,
    pub vk_access_flags: VkAccessFlags,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceWithStamp {
    pub handle: ResourceHandle,
    pub stamp: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferLink {
    pub resource: ResourceWithStamp,
    pub vk_access_flags: VkAccessFlags,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageLink {
    pub resource: ResourceWithStamp,
    pub vk_access_flags: VkAccessFlags,
    pub vk_image_layout: VkImageLayout,
    pub vk_image_aspect: VkImageAspectFlags,
    pub subimage: VkSubImageRange,
}
#[derive(Clone, Debug, Default)]
pub struct VkRenderGraphLinks {
    pub buffers: Vec<BufferLink>,
    pub images: Vec<ImageLink>,
}

/// Stamp source the link builder needs from the resource tracker.
pub trait StampTracker {
    fn get_buffer(&self, handle: ResourceHandle) -> ResourceWithStamp;
    fn get_buffer_and_increase_stamp(&mut self, handle: ResourceHandle) -> ResourceWithStamp;
    fn get_image(&self, image: VkImage) -> ResourceWithStamp;
    fn get_image_and_increase_stamp(&mut self, image: VkImage) -> ResourceWithStamp;
    fn use_dynamic_rendering_local_read(&self) -> bool;
}

#[derive(Clone, Debug, Default)]
pub struct VkResourceAccessInfo {
    pub buffers: Vec<VkBufferAccess>,
    pub images: Vec<VkImageAccess>,
}

impl VkResourceAccessInfo {
    pub fn build_links<T: StampTracker>(&self, resources: &mut T, links: &mut VkRenderGraphLinks) {
        for access in &self.buffers {
            let resource = if access.vk_access_flags & VK_ACCESS_WRITE_MASK != 0 {
                resources.get_buffer_and_increase_stamp(access.handle)
            } else {
                resources.get_buffer(access.handle)
            };
            links.buffers.push(BufferLink { resource, vk_access_flags: access.vk_access_flags });
        }
        let supports_local_read = resources.use_dynamic_rendering_local_read();
        for access in &self.images {
            let layout = access.to_vk_image_layout(supports_local_read);
            let resource = if access.vk_access_flags & VK_ACCESS_WRITE_MASK != 0 {
                resources.get_image_and_increase_stamp(access.vk_image)
            } else {
                resources.get_image(access.vk_image)
            };
            links.images.push(ImageLink {
                resource,
                vk_access_flags: access.vk_access_flags,
                vk_image_layout: layout,
                vk_image_aspect: access.vk_image_aspect,
                subimage: access.subimage,
            });
        }
    }

    pub fn reset(&mut self) {
        self.images.clear();
        self.buffers.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct FakeTracker {
        stamps: HashMap<u64, u64>,
        local_read: bool,
    }
    impl FakeTracker {
        fn bump(&mut self, key: u64) -> ResourceWithStamp {
            let stamp = self.stamps.entry(key).or_insert(0);
            let out = ResourceWithStamp { handle: key, stamp: *stamp };
            *stamp += 1;
            out
        }
        fn peek(&self, key: u64) -> ResourceWithStamp {
            ResourceWithStamp { handle: key, stamp: *self.stamps.get(&key).unwrap_or(&0) }
        }
    }
    impl StampTracker for FakeTracker {
        fn get_buffer(&self, h: ResourceHandle) -> ResourceWithStamp { self.peek(h) }
        fn get_buffer_and_increase_stamp(&mut self, h: ResourceHandle) -> ResourceWithStamp { self.bump(h) }
        fn get_image(&self, i: VkImage) -> ResourceWithStamp { self.peek(i) }
        fn get_image_and_increase_stamp(&mut self, i: VkImage) -> ResourceWithStamp { self.bump(i) }
        fn use_dynamic_rendering_local_read(&self) -> bool { self.local_read }
    }

    fn image_access(flags: VkAccessFlags, aspect: VkImageAspectFlags) -> VkImageAccess {
        VkImageAccess { vk_image: 1, vk_access_flags: flags, vk_image_aspect: aspect, subimage: VkSubImageRange::default() }
    }

    #[test]
    fn layout_choice() {
        assert_eq!(image_access(VK_ACCESS_SHADER_READ_BIT, 1).to_vk_image_layout(true), VkImageLayout::General);
        assert_eq!(image_access(VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT, 1).to_vk_image_layout(true), VkImageLayout::RenderingLocalReadKhr);
        assert_eq!(image_access(VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT, 1).to_vk_image_layout(false), VkImageLayout::ColorAttachmentOptimal);
        assert_eq!(image_access(VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT, 2).to_vk_image_layout(false), VkImageLayout::DepthAttachmentOptimal);
        assert_eq!(image_access(VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT, 4).to_vk_image_layout(false), VkImageLayout::StencilAttachmentOptimal);
        assert_eq!(image_access(VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT, 6).to_vk_image_layout(false), VkImageLayout::DepthStencilAttachmentOptimal);
    }

    #[test]
    fn writers_bump_stamp_readers_share_it() {
        let mut info = VkResourceAccessInfo::default();
        info.buffers.push(VkBufferAccess { handle: 5, vk_access_flags: 0x1000 });
        info.buffers.push(VkBufferAccess { handle: 5, vk_access_flags: 0x800 });
        let mut tracker = FakeTracker::default();
        let mut links = VkRenderGraphLinks::default();
        info.build_links(&mut tracker, &mut links);
        assert_eq!(links.buffers[0].resource.stamp, 0);
        assert_eq!(links.buffers[1].resource.stamp, 1);
        info.reset();
        assert!(info.buffers.is_empty() && info.images.is_empty());
    }
}
