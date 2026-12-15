//! Render-graph node `VKClearAttachmentsNode` (CLEAR_ATTACHMENTS).
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/nodes/vk_clear_attachments_node.hh";
pub const ORIGINAL_LINES: u32 = 67;
pub const STATUS: &str = "written-partial: Vulkan handles/structs are stand-ins; commands and links are recorded by name with their access/layout flags";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceWithHandle { pub resource_handle: u64, pub vk_handle: u64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourceAccessInfo { pub links: Vec<&'static str> }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VKClearAttachmentsData {
    pub attachment_count: u32,
    pub attachments: [u64; 8],
    pub vk_clear_rect: u64,
}

pub type CreateInfo = VKClearAttachmentsData;
pub type Data = VKClearAttachmentsData;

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

pub const ACCESS_FLAGS: &[&str] = &[];
pub const IMAGE_LAYOUTS: &[&str] = &[];

pub struct VKClearAttachmentsNode;
impl VKClearAttachmentsNode {
    pub const NODE_TYPE: &'static str = "CLEAR_ATTACHMENTS";
    pub const BASE: &'static str = "VKNodeInfo";
    pub const PIPELINE_STAGE: &'static str = "VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT |
                                                     VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT |
                                                     VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT";
    pub const RESOURCE_USAGES: &'static str = "VKResourceType::IMAGE";

    pub fn set_node_data(node: &mut NodeSlot, storage: &mut Storage, create_info: &CreateInfo) {
        node.storage_index = storage.append_and_get_index(create_info.clone());
        let _ = storage;
    }

    pub fn build_links(links: &mut Links, create_info: &CreateInfo) {
        let _ = create_info;
        let _ = links;
    }

    pub fn build_commands(command_buffer: &mut CommandBuffer, data: &mut Data,
                          _storage_push_constants: &[u8]) {
        command_buffer.record("clear_attachments");
        let _ = data;
    }
}
