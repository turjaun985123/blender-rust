// Render-graph node `VKCopyImageNode` (COPY_IMAGE).
//
// Self-contained Rust equivalent: driver/GPU objects are stand-ins and
// driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/nodes/vk_copy_image_node.hh";
pub const ORIGINAL_LINES: u32 = 103;
pub const STATUS: &str = "written-partial: Vulkan handles/structs are stand-ins; commands and links are recorded by name with their access/layout flags";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceWithHandle { pub resource_handle: u64, pub vk_handle: u64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourceAccessInfo { pub links: Vec<&'static str> }

/// Stand-ins for the Vulkan copy-region structs, mirroring the shapes
/// used by the command-buffer wrapper port.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkImageSubresourceLayers {
    pub aspect_mask: u32, pub mip_level: u32, pub base_array_layer: u32, pub layer_count: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkOffset3d { pub x: i32, pub y: i32, pub z: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkExtent3d { pub width: u32, pub height: u32, pub depth: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkImageCopy {
    pub src_subresource: VkImageSubresourceLayers,
    pub src_offset: VkOffset3d,
    pub dst_subresource: VkImageSubresourceLayers,
    pub dst_offset: VkOffset3d,
    pub extent: VkExtent3d,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VKCopyImageData {
    pub src_image: u64,
    pub dst_image: u64,
    pub region: VkImageCopy,
    pub mip_levels: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VKCopyImageCreateInfo {
    pub node_data: VKCopyImageData,
    pub vk_image_aspect: u32,
}

pub type CreateInfo = VKCopyImageCreateInfo;
pub type Data = VKCopyImageData;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeSlot { pub storage_index: i64, pub data: Option<Data> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Storage { pub items: Vec<Data> }
impl Storage {
    pub fn append_and_get_index(&mut self, data: Data) -> i64 {
        self.items.push(data);
        (self.items.len() - 1) as i64
    }
    pub fn alloc(&mut self, index: &mut i64) -> &mut Data {
        self.items.push(Data::default());
        *index = (self.items.len() - 1) as i64;
        self.items.last_mut().expect("just pushed")
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Link { pub access: String, pub stamp_write: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Links { pub buffers: Vec<Link>, pub images: Vec<Link>, pub calls: Vec<&'static str> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandBuffer {
    pub use_multi_draw_indirect: bool,
    pub commands: Vec<(&'static str, u64, u32, u32)>,
}
impl CommandBuffer {
    pub fn record(&mut self, name: &'static str) { self.commands.push((name, 0, 0, 0)); }
    pub fn record_with(&mut self, name: &'static str, a: u64, b: u32, c: u32) {
        self.commands.push((name, a, b, c));
    }
}

pub const ACCESS_FLAGS: &[&str] = &["VK_ACCESS_TRANSFER_READ_BIT", "VK_ACCESS_TRANSFER_WRITE_BIT"];
pub const IMAGE_LAYOUTS: &[&str] = &["VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL", "VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL"];

pub struct VKCopyImageNode;
impl VKCopyImageNode {
    pub const NODE_TYPE: &'static str = "COPY_IMAGE";
    pub const BASE: &'static str = "VKNodeInfo";
    pub const PIPELINE_STAGE: &'static str = "VK_PIPELINE_STAGE_TRANSFER_BIT";
    pub const RESOURCE_USAGES: &'static str = "VKResourceType::IMAGE";

    pub fn set_node_data(node: &mut NodeSlot, storage: &mut Storage, create_info: &CreateInfo) {
        node.storage_index = storage.append_and_get_index(create_info.node_data.clone());
        let _ = storage;
    }

    pub fn build_links(links: &mut Links, create_info: &CreateInfo) {
        let _ = create_info;
        links.images.push(Link { access: ACCESS_FLAGS.join(" | "), stamp_write: true });
        links.images.push(Link { access: ACCESS_FLAGS.join(" | "), stamp_write: true });
    }

    pub fn build_commands(command_buffer: &mut CommandBuffer, data: &mut Data,
                          _storage_push_constants: &[u8]) {
        let regions = Self::expanded_regions(data);
        command_buffer.record_with("copy_image", regions.len() as u64, data.mip_levels as u32, 0);
        let _ = data;
    }

    /// One region per mip level, extents halved (clamped to 1), mip levels offset.
    pub fn expanded_regions(data: &VKCopyImageData) -> Vec<VkImageCopy> {
        let mut regions = vec![data.region.clone(); data.mip_levels.max(0) as usize];
        if regions.is_empty() { return regions; }
        let src = regions[0].clone();
        for (index, region) in regions.iter_mut().enumerate().skip(1) {
            region.extent = VkExtent3d {
                width: (src.extent.width >> index).max(1),
                height: (src.extent.height >> index).max(1),
                depth: (src.extent.depth >> index).max(1),
            };
            region.src_subresource.mip_level = src.src_subresource.mip_level + index as u32;
            region.dst_subresource.mip_level = src.dst_subresource.mip_level + index as u32;
        }
        regions
    }
}
