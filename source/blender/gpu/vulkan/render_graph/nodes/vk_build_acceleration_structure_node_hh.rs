// Render-graph node `VKBuildAccelerationStructureNode` (BUILD_ACCELERATION_STRUCTURE).
//
// Self-contained Rust equivalent: driver/GPU objects are stand-ins and
// driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/nodes/vk_build_acceleration_structure_node.hh";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written-partial: Vulkan handles/structs are stand-ins; commands and links are recorded by name with their access/layout flags";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceWithHandle { pub resource_handle: u64, pub vk_handle: u64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourceAccessInfo { pub links: Vec<&'static str> }

/// Stand-in for `VkAccelerationStructureBuildGeometryInfoKHR`: only the
/// fields this node writes (`geometryCount`, `pGeometries` as a raw
/// address) are modelled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkAccelerationStructureBuildGeometryInfoKHR {
    pub geometry_count: u32,
    pub p_geometries: u64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VKBuildAccelerationStructureData {
    pub vk_acceleration_structure_build_geometry_info: VkAccelerationStructureBuildGeometryInfoKHR,
    pub vk_acceleration_structure_geometries: Vec<u64>,
    pub vk_acceleration_structure_build_range_infos: Vec<u64>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VKBuildAccelerationStructureCreateInfo {
    pub node_data: VKBuildAccelerationStructureData,
    pub src_buffers: Vec<ResourceWithHandle>,
    pub src_acceleration_structures: Vec<ResourceWithHandle>,
    pub dst_acceleration_structure: ResourceWithHandle,
    pub scratch_buffer: ResourceWithHandle,
}

pub type CreateInfo = VKBuildAccelerationStructureCreateInfo;
pub type Data = VKBuildAccelerationStructureData;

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

pub const ACCESS_FLAGS: &[&str] = &["VK_ACCESS_ACCELERATION_STRUCTURE_READ_BIT_KHR", "VK_ACCESS_ACCELERATION_STRUCTURE_WRITE_BIT_KHR", "VK_ACCESS_SHADER_READ_BIT"];
pub const IMAGE_LAYOUTS: &[&str] = &[];

pub struct VKBuildAccelerationStructureNode;
impl VKBuildAccelerationStructureNode {
    pub const NODE_TYPE: &'static str = "BUILD_ACCELERATION_STRUCTURE";
    pub const BASE: &'static str = "VKNodeInfo";
    pub const PIPELINE_STAGE: &'static str = "VK_PIPELINE_STAGE_ACCELERATION_STRUCTURE_BUILD_BIT_KHR";
    pub const RESOURCE_USAGES: &'static str = "VKResourceType::BUFFER";

    pub fn set_node_data(node: &mut NodeSlot, storage: &mut Storage, create_info: &CreateInfo) {
        node.storage_index = storage.append_and_get_index(create_info.node_data.clone());
        let _ = storage;
    }

    pub fn build_links(links: &mut Links, create_info: &CreateInfo) {
        let _ = create_info;
        for _ in &create_info.src_buffers { links.buffers.push(Link { access: "VK_ACCESS_SHADER_READ_BIT".into(), stamp_write: false }); }
        for _ in &create_info.src_acceleration_structures { links.buffers.push(Link { access: "VK_ACCESS_ACCELERATION_STRUCTURE_READ_BIT_KHR".into(), stamp_write: false }); }
        links.buffers.push(Link { access: "VK_ACCESS_ACCELERATION_STRUCTURE_WRITE_BIT_KHR".into(), stamp_write: true });
        links.buffers.push(Link { access: "VK_ACCESS_ACCELERATION_STRUCTURE_READ_BIT_KHR | VK_ACCESS_ACCELERATION_STRUCTURE_WRITE_BIT_KHR".into(), stamp_write: true });
    }

    pub fn build_commands(command_buffer: &mut CommandBuffer, data: &mut Data,
                          _storage_push_constants: &[u8]) {
        data.vk_acceleration_structure_build_geometry_info.geometry_count =
            data.vk_acceleration_structure_geometries.len() as u32;
        data.vk_acceleration_structure_build_geometry_info.p_geometries =
            data.vk_acceleration_structure_geometries.as_ptr() as u64;
        command_buffer.record("build_acceleration_structure");
        let _ = data;
    }
}
