//! Render-graph node `VKBeginRenderingNode` (BEGIN_RENDERING).
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/nodes/vk_begin_rendering_node.hh";
pub const ORIGINAL_LINES: u32 = 141;
pub const STATUS: &str = "written-partial: Vulkan handles/structs are stand-ins; commands and links are recorded by name with their access/layout flags";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceWithHandle { pub resource_handle: u64, pub vk_handle: u64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourceAccessInfo { pub links: Vec<&'static str> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderingAttachmentInfo { pub handle: u64, pub load_op: u32, pub geometry_count: u32, pub extent: [u32; 3], pub src_mip_level: u32, pub dst_mip_level: u32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderingInfo { pub handle: u64, pub load_op: u32, pub geometry_count: u32, pub extent: [u32; 3], pub src_mip_level: u32, pub dst_mip_level: u32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VKBeginRenderingData {
    pub color_attachments: [RenderingAttachmentInfo; 8],
    pub depth_attachment: RenderingAttachmentInfo,
    pub stencil_attachment: RenderingAttachmentInfo,
    pub vk_rendering_info: RenderingInfo,
    pub has_color_attachments: bool,
    pub has_depth_attachment: bool,
    pub has_stencil_attachment: bool,
    pub color_attachment_count: u32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VKBeginRenderingCreateInfo {
    pub node_data: VKBeginRenderingData,
    pub resources: ResourceAccessInfo,
}

pub type CreateInfo = VKBeginRenderingCreateInfo;
pub type Data = VKBeginRenderingData;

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

pub struct VKBeginRenderingNode;
impl VKBeginRenderingNode {
    pub const NODE_TYPE: &'static str = "BEGIN_RENDERING";
    pub const BASE: &'static str = "VKNodeInfo";
    pub const PIPELINE_STAGE: &'static str = "VK_PIPELINE_STAGE_ALL_GRAPHICS_BIT";
    pub const RESOURCE_USAGES: &'static str = "VKResourceType::IMAGE";

    pub fn set_node_data(node: &mut NodeSlot, storage: &mut Storage, create_info: &CreateInfo) {
        node.storage_index = storage.append_and_get_index(create_info.node_data.clone());
        let _ = storage;
    }

    pub fn build_links(links: &mut Links, create_info: &CreateInfo) {
        let _ = create_info;
        links.calls.push("create_info.resources.build_links");
    }

    pub fn build_commands(command_buffer: &mut CommandBuffer, data: &mut Data,
                          _storage_push_constants: &[u8]) {
        // Attachment pointers are re-bound to the stored arrays here in the
        // original; the stand-in keeps presence flags instead.
        command_buffer.record("begin_rendering");
        let _ = data;
    }

    /// Restarting a render pass turns clear/dont-care loads into loads.
    pub fn reconfigure_for_restart(data: &mut VKBeginRenderingData) {
        fn reconfigure(load_op: &mut u32) {
            // VK_ATTACHMENT_LOAD_OP_CLEAR = 1, DONT_CARE = 2, LOAD = 0.
            if *load_op == 1 || *load_op == 2 { *load_op = 0; }
        }
        if data.has_stencil_attachment { reconfigure(&mut data.stencil_attachment.load_op); }
        if data.has_depth_attachment { reconfigure(&mut data.depth_attachment.load_op); }
        for i in 0..(data.color_attachment_count as usize).min(8) {
            reconfigure(&mut data.color_attachments[i].load_op);
        }
    }
}
