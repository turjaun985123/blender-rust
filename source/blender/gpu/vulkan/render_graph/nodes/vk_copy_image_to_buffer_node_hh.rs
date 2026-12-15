//! Render-graph node `VKCopyImageToBufferNode` (COPY_IMAGE_TO_BUFFER).
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/nodes/vk_copy_image_to_buffer_node.hh";
pub const ORIGINAL_LINES: u32 = 82;
pub const STATUS: &str = "written-partial: Vulkan handles/structs are stand-ins; commands and links are recorded by name with their access/layout flags";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceWithHandle { pub resource_handle: u64, pub vk_handle: u64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourceAccessInfo { pub links: Vec<&'static str> }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VKCopyImageToBufferData {
    pub src_image: u64,
    pub dst_buffer: ResourceWithHandle,
    pub region: u64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VKCopyImageToBufferCreateInfo {
    pub node_data: VKCopyImageToBufferData,
    pub vk_image_aspects: u32,
}

pub type CreateInfo = VKCopyImageToBufferCreateInfo;
pub type Data = VKCopyImageToBufferData;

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
pub const IMAGE_LAYOUTS: &[&str] = &["VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL"];

pub struct VKCopyImageToBufferNode;
impl VKCopyImageToBufferNode {
    pub const NODE_TYPE: &'static str = "COPY_IMAGE_TO_BUFFER";
    pub const BASE: &'static str = "VKNodeInfo";
    pub const PIPELINE_STAGE: &'static str = "VK_PIPELINE_STAGE_TRANSFER_BIT";
    pub const RESOURCE_USAGES: &'static str = "VKResourceType::IMAGE | VKResourceType::BUFFER";

    pub fn set_node_data(node: &mut NodeSlot, storage: &mut Storage, create_info: &CreateInfo) {
        node.storage_index = storage.append_and_get_index(create_info.node_data.clone());
        let _ = storage;
    }

    pub fn build_links(links: &mut Links, create_info: &CreateInfo) {
        let _ = create_info;
        links.images.push(Link { access: ACCESS_FLAGS.join(" | "), stamp_write: true });
        links.buffers.push(Link { access: ACCESS_FLAGS.join(" | "), stamp_write: true });
    }

    pub fn build_commands(command_buffer: &mut CommandBuffer, data: &mut Data,
                          _storage_push_constants: &[u8]) {
        command_buffer.record("copy_image_to_buffer");
        let _ = data;
    }
}
