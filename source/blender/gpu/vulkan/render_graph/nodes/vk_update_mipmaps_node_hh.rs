//! Render-graph node `VKUpdateMipmapsNode` (UPDATE_MIPMAPS).
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/nodes/vk_update_mipmaps_node.hh";
pub const ORIGINAL_LINES: u32 = 145;
pub const STATUS: &str = "written-partial: Vulkan handles/structs are stand-ins; commands and links are recorded by name with their access/layout flags";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceWithHandle { pub resource_handle: u64, pub vk_handle: u64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourceAccessInfo { pub links: Vec<&'static str> }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VKUpdateMipmapsData {
    pub vk_image: u64,
    pub vk_image_aspect: u32,
    pub mipmaps: i32,
    pub layer_count: i32,
    pub l0_size: [i32; 3],
}

pub type CreateInfo = VKUpdateMipmapsData;
pub type Data = VKUpdateMipmapsData;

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
pub const IMAGE_LAYOUTS: &[&str] = &["VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL"];

pub struct VKUpdateMipmapsNode;
impl VKUpdateMipmapsNode {
    pub const NODE_TYPE: &'static str = "UPDATE_MIPMAPS";
    pub const BASE: &'static str = "VKNodeInfo";
    pub const PIPELINE_STAGE: &'static str = "VK_PIPELINE_STAGE_TRANSFER_BIT";
    pub const RESOURCE_USAGES: &'static str = "VKResourceType::IMAGE";

    pub fn set_node_data(node: &mut NodeSlot, storage: &mut Storage, create_info: &CreateInfo) {
        node.data = Some(create_info.clone());
        let _ = storage;
    }

    pub fn build_links(links: &mut Links, create_info: &CreateInfo) {
        let _ = create_info;
        links.images.push(Link { access: ACCESS_FLAGS.join(" | "), stamp_write: true });
    }

    pub fn build_commands(command_buffer: &mut CommandBuffer, data: &mut Data,
                          _storage_push_constants: &[u8]) {
        for _step in Self::blit_steps(data) {
            command_buffer.record("pipeline_barrier");
            command_buffer.record("blit_image");
        }
        command_buffer.record("pipeline_barrier");
        let _ = data;
    }

    /// (src_mip, dst_mip, src_size, dst_size) per blit step.
    pub fn blit_steps(data: &VKUpdateMipmapsData) -> Vec<(i32, i32, [i32; 3], [i32; 3])> {
        let mut steps = Vec::new();
        let mut dst_size = data.l0_size;
        for src_mipmap in 0..(data.mipmaps - 1).max(0) {
            let src_size = dst_size;
            dst_size = [ (src_size[0] / 2).max(1), (src_size[1] / 2).max(1), (src_size[2] / 2).max(1) ];
            steps.push((src_mipmap, src_mipmap + 1, src_size, dst_size));
        }
        steps
    }
}
