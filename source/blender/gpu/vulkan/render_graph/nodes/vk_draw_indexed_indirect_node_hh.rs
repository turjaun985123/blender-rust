//! Render-graph node `VKDrawIndexedIndirectNode` (DRAW_INDEXED_INDIRECT).
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/nodes/vk_draw_indexed_indirect_node.hh";
pub const ORIGINAL_LINES: u32 = 120;
pub const STATUS: &str = "written-partial: Vulkan handles/structs are stand-ins; commands and links are recorded by name with their access/layout flags";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceWithHandle { pub resource_handle: u64, pub vk_handle: u64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourceAccessInfo { pub links: Vec<&'static str> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VKIndexBufferBinding { pub handle: u64, pub load_op: u32, pub geometry_count: u32, pub extent: [u32; 3], pub src_mip_level: u32, pub dst_mip_level: u32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VKPipelineDataGraphics { pub handle: u64, pub load_op: u32, pub geometry_count: u32, pub extent: [u32; 3], pub src_mip_level: u32, pub dst_mip_level: u32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VKVertexBufferBindings { pub handle: u64, pub load_op: u32, pub geometry_count: u32, pub extent: [u32; 3], pub src_mip_level: u32, pub dst_mip_level: u32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VKDrawIndexedIndirectData {
    pub graphics: VKPipelineDataGraphics,
    pub index_buffer: VKIndexBufferBinding,
    pub vertex_buffers: VKVertexBufferBindings,
    pub indirect_buffer: ResourceWithHandle,
    pub offset: u64,
    pub draw_count: u32,
    pub stride: u32,
}
impl VKDrawIndexedIndirectData {
    pub fn reset(&mut self) { *self = Self::default(); }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VKDrawIndexedIndirectCreateInfo {
    pub resources: ResourceAccessInfo,
}

pub type CreateInfo = VKDrawIndexedIndirectCreateInfo;
pub type Data = VKDrawIndexedIndirectData;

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

pub const ACCESS_FLAGS: &[&str] = &["VK_ACCESS_INDIRECT_COMMAND_READ_BIT"];
pub const IMAGE_LAYOUTS: &[&str] = &[];

pub struct VKDrawIndexedIndirectNode;
impl VKDrawIndexedIndirectNode {
    pub const NODE_TYPE: &'static str = "DRAW_INDEXED_INDIRECT";
    pub const BASE: &'static str = "VKDrawNodeInfo";
    pub const PIPELINE_STAGE: &'static str = "VK_PIPELINE_STAGE_ALL_GRAPHICS_BIT";
    pub const RESOURCE_USAGES: &'static str = "VKResourceType::IMAGE | VKResourceType::BUFFER";

    pub fn set_node_data(node: &mut NodeSlot, storage: &mut Storage, create_info: &CreateInfo) {
        let _ = (node, storage, create_info);
        let _ = storage;
    }

    pub fn alloc_node_data<'a>(storage: &'a mut Storage, index: &mut i64) -> &'a mut Data {
        let data = storage.alloc(index);
        Self::reset_data(data);
        data
    }
    pub fn reset_data(data: &mut Data) { *data = Data::default(); }
    pub fn storage_data<'a>(storage: &'a mut Storage, index: i64) -> &'a mut Data {
        &mut storage.items[index as usize]
    }

    pub fn build_links(links: &mut Links, create_info: &CreateInfo, data: &Data) {
        let _ = (create_info, data);
        links.calls.push("create_info.resources.build_links");
        links.calls.push("vk_index_buffer_binding_build_links");
        links.calls.push("vk_vertex_buffer_bindings_build_links");
        links.buffers.push(Link { access: ACCESS_FLAGS.join(" | "), stamp_write: false });
    }

    pub fn build_commands(command_buffer: &mut CommandBuffer, data: &mut Data,
                          _storage_push_constants: &[u8]) {
        command_buffer.record("vk_pipeline_dynamic_graphics_build_commands");
        command_buffer.record("vk_pipeline_data_build_commands");
        command_buffer.record("vk_index_buffer_binding_build_commands");
        command_buffer.record("vk_vertex_buffer_bindings_build_commands");
        if command_buffer.use_multi_draw_indirect {
            command_buffer.record_with("draw_indexed_indirect", data.offset, data.draw_count, data.stride);
        } else {
            for i in 0..data.draw_count {
                command_buffer.record_with("draw_indexed_indirect", data.offset + i as u64 * data.stride as u64, 1, data.stride);
            }
        }
        let _ = data;
    }
}
