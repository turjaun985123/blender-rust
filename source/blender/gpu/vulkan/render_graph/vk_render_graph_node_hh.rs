// Render-graph node storage: small nodes in a flat vector, large payloads
// in per-type storage, dispatch by node type for links/commands/freeing.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/vk_render_graph_node.hh";
pub const ORIGINAL_LINES: u32 = 444;
pub const STATUS: &str = "written-partial: per-node Data/CreateInfo payloads modelled as one plain NodeData record; node build_commands dispatch to a CommandSink instead of each node header's vkCmd* recording";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VkNodeType {
    #[default]
    Unused,
    BeginQuery,
    BeginRendering,
    BlitImage,
    BuildAccelerationStructure,
    ClearAttachments,
    ClearColorImage,
    ClearDepthStencilImage,
    CopyBuffer,
    CopyImage,
    CopyImageToBuffer,
    CopyBufferToImage,
    Dispatch,
    DispatchIndirect,
    Draw,
    DrawIndexed,
    DrawIndexedIndirect,
    DrawIndirect,
    EndQuery,
    EndRendering,
    FillBuffer,
    ResetQueryPool,
    Synchronization,
    SynchronizeReadback,
    UpdateBuffer,
    UpdateMipmaps,
}
impl VkNodeType {
    pub fn name(self) -> &'static str {
        match self {
            Self::Unused => "UNUSED",
            Self::BeginQuery => "BEGIN_QUERY",
            Self::BeginRendering => "BEGIN_RENDERING",
            Self::BlitImage => "BLIT_IMAGE",
            Self::BuildAccelerationStructure => "BUILD_ACCELERATION_STRUCTURE",
            Self::ClearAttachments => "CLEAR_ATTACHMENTS",
            Self::ClearColorImage => "CLEAR_COLOR_IMAGE",
            Self::ClearDepthStencilImage => "CLEAR_DEPTH_STENCIL_IMAGE",
            Self::CopyBuffer => "COPY_BUFFER",
            Self::CopyImage => "COPY_IMAGE",
            Self::CopyImageToBuffer => "COPY_IMAGE_TO_BUFFER",
            Self::CopyBufferToImage => "COPY_BUFFER_TO_IMAGE",
            Self::Dispatch => "DISPATCH",
            Self::DispatchIndirect => "DISPATCH_INDIRECT",
            Self::Draw => "DRAW",
            Self::DrawIndexed => "DRAW_INDEXED",
            Self::DrawIndexedIndirect => "DRAW_INDEXED_INDIRECT",
            Self::DrawIndirect => "DRAW_INDIRECT",
            Self::EndQuery => "END_QUERY",
            Self::EndRendering => "END_RENDERING",
            Self::FillBuffer => "FILL_BUFFER",
            Self::ResetQueryPool => "RESET_QUERY_POOL",
            Self::Synchronization => "SYNCHRONIZATION",
            Self::SynchronizeReadback => "SYNCHRONIZE_READBACK",
            Self::UpdateBuffer => "UPDATE_BUFFER",
            Self::UpdateMipmaps => "UPDATE_MIPMAPS",
        }
    }
    /// Pipeline stage the node's command belongs to (barrier masks).
    pub fn pipeline_stage(self) -> u32 {
        match self {
            Self::Unused => 0,
            Self::BeginQuery => 0,
            Self::BeginRendering => 0x8000,
            Self::BlitImage => 0x1000,
            Self::BuildAccelerationStructure => 0x0200_0000,
            Self::ClearAttachments => 0x400 | 0x100 | 0x200,
            Self::ClearColorImage => 0x1000,
            Self::ClearDepthStencilImage => 0x1000,
            Self::CopyBuffer => 0x1000,
            Self::CopyImage => 0x1000,
            Self::CopyImageToBuffer => 0x1000,
            Self::CopyBufferToImage => 0x1000,
            Self::Dispatch => 0x800,
            Self::DispatchIndirect => 0x800 | 0x2,
            Self::Draw => 0x8000,
            Self::DrawIndexed => 0x8000,
            Self::DrawIndexedIndirect => 0x8000,
            Self::DrawIndirect => 0x8000,
            Self::EndQuery => 0,
            Self::EndRendering => 0x8000,
            Self::FillBuffer => 0x1000,
            Self::ResetQueryPool => 0,
            Self::Synchronization => 0x10000,
            Self::SynchronizeReadback => 0x4000,
            Self::UpdateBuffer => 0x1000,
            Self::UpdateMipmaps => 0x1000,
        }
    }
    pub fn is_within_rendering(self) -> bool {
        matches!(self, Self::ClearAttachments | Self::Draw | Self::DrawIndexed | Self::DrawIndexedIndirect | Self::DrawIndirect)
    }
    pub fn is_rendering(self) -> bool {
        matches!(self, Self::BeginRendering | Self::EndRendering) || self.is_within_rendering()
    }
}
impl std::fmt::Display for VkNodeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(self.name()) }
}

pub type NodeHandle = u64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexRange { pub start: i64, pub size: i64 }
impl IndexRange {
    pub fn from_begin_end(start: i64, end: i64) -> Self { Self { start, size: end - start } }
    pub fn from_begin_size(start: i64, size: i64) -> Self { Self { start, size } }
    pub fn is_empty(&self) -> bool { self.size == 0 }
}

/// Block-allocated node-data storage. Reset only rewinds the counter, so
/// capacity (and the slots) are reused by the next graph; growth happens in
/// `BLOCK_SIZE` chunks.
#[derive(Clone, Debug)]
pub struct VkNodeStorage<T: Default + Clone, const BLOCK_SIZE: usize = 1024> {
    data: Vec<T>,
    next: i64,
}
impl<T: Default + Clone, const BLOCK_SIZE: usize> Default for VkNodeStorage<T, BLOCK_SIZE> {
    fn default() -> Self { Self { data: Vec::new(), next: 0 } }
}
impl<T: Default + Clone, const BLOCK_SIZE: usize> VkNodeStorage<T, BLOCK_SIZE> {
    pub fn alloc(&mut self) -> (i64, &mut T) {
        if self.next as usize >= self.data.len() {
            self.data.resize(self.data.len() + BLOCK_SIZE, T::default());
        }
        let index = self.next;
        self.next += 1;
        (index, &mut self.data[index as usize])
    }
    pub fn reset(&mut self) { self.next = 0; }
    pub fn size(&self) -> i64 { self.next }
    pub fn capacity(&self) -> i64 { self.data.capacity() as i64 }
}
impl<T: Default + Clone, const BLOCK_SIZE: usize> std::ops::Index<i64> for VkNodeStorage<T, BLOCK_SIZE> {
    type Output = T;
    fn index(&self, index: i64) -> &T { &self.data[index as usize] }
}
impl<T: Default + Clone, const BLOCK_SIZE: usize> std::ops::IndexMut<i64> for VkNodeStorage<T, BLOCK_SIZE> {
    fn index_mut(&mut self, index: i64) -> &mut T { &mut self.data[index as usize] }
}

/// Opaque per-node payloads. Large payloads live in graph storage (below);
/// small ones are stored inline in the node. Fields that only the command
/// builder interprets are kept as plain records.
#[derive(Clone, Debug, Default)]
pub struct NodeData {
    pub handles: [u64; 4],
    pub counts: [u32; 6],
    pub offsets: [i64; 4],
    pub flags: u32,
    pub bytes: Vec<u8>,
}

/// Storage for payloads too large to sit inside a node (over a cache line),
/// plus the shared push-constant byte pool.
#[derive(Clone, Debug, Default)]
pub struct VkRenderGraphStorage {
    pub begin_rendering: Vec<NodeData>,
    pub clear_attachments: Vec<NodeData>,
    pub blit_image: Vec<NodeData>,
    pub copy_buffer_to_image: Vec<NodeData>,
    pub copy_image: Vec<NodeData>,
    pub copy_image_to_buffer: Vec<NodeData>,
    pub draw: VkNodeStorage<NodeData>,
    pub draw_indexed: VkNodeStorage<NodeData>,
    pub draw_indexed_indirect: VkNodeStorage<NodeData>,
    pub draw_indirect: VkNodeStorage<NodeData>,
    pub copy_buffer: VkNodeStorage<NodeData>,
    pub push_constants: Vec<u8>,
    pub build_acceleration_structure: Vec<NodeData>,
}
impl VkRenderGraphStorage {
    pub fn reset(&mut self) {
        self.begin_rendering.clear();
        self.clear_attachments.clear();
        self.blit_image.clear();
        self.copy_buffer_to_image.clear();
        self.copy_image.clear();
        self.copy_image_to_buffer.clear();
        self.draw.reset();
        self.draw_indexed.reset();
        self.draw_indexed_indirect.reset();
        self.draw_indirect.reset();
        self.copy_buffer.reset();
        self.push_constants.clear();
        self.build_acceleration_structure.clear();
        self.build_acceleration_structure.shrink_to_fit();
    }
    fn storage_for_mut(&mut self, node_type: VkNodeType) -> Option<&mut VkNodeStorage<NodeData>> {
        match node_type {
            VkNodeType::Draw => Some(&mut self.draw),
            VkNodeType::DrawIndexed => Some(&mut self.draw_indexed),
            VkNodeType::DrawIndexedIndirect => Some(&mut self.draw_indexed_indirect),
            VkNodeType::DrawIndirect => Some(&mut self.draw_indirect),
            VkNodeType::CopyBuffer => Some(&mut self.copy_buffer),
            _ => None,
        }
    }
    fn vec_for_mut(&mut self, node_type: VkNodeType) -> Option<&mut Vec<NodeData>> {
        match node_type {
            VkNodeType::BeginRendering => Some(&mut self.begin_rendering),
            VkNodeType::ClearAttachments => Some(&mut self.clear_attachments),
            VkNodeType::BlitImage => Some(&mut self.blit_image),
            VkNodeType::CopyBufferToImage => Some(&mut self.copy_buffer_to_image),
            VkNodeType::CopyImage => Some(&mut self.copy_image),
            VkNodeType::CopyImageToBuffer => Some(&mut self.copy_image_to_buffer),
            VkNodeType::BuildAccelerationStructure => Some(&mut self.build_acceleration_structure),
            _ => None,
        }
    }
    /// Whether this node type keeps its payload in graph storage.
    pub fn uses_storage(node_type: VkNodeType) -> bool {
        matches!(
            node_type,
            VkNodeType::BeginRendering
                | VkNodeType::ClearAttachments
                | VkNodeType::BlitImage
                | VkNodeType::CopyBufferToImage
                | VkNodeType::CopyImage
                | VkNodeType::CopyImageToBuffer
                | VkNodeType::BuildAccelerationStructure
                | VkNodeType::Draw
                | VkNodeType::DrawIndexed
                | VkNodeType::DrawIndexedIndirect
                | VkNodeType::DrawIndirect
                | VkNodeType::CopyBuffer
        )
    }
}

/// Command sink a node records into (the command-buffer interface).
pub trait CommandSink {
    fn record(&mut self, node_type: VkNodeType, data: &NodeData, push_constants: &[u8]);
}

/// Bound-pipeline cache state threaded through command building.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkBoundPipelines {
    pub graphics_pipeline: u64,
    pub compute_pipeline: u64,
}

/// One graph node. Kept small (upstream asserts at most 104 bytes): either
/// an inline payload or an index into graph storage, plus link ranges.
#[derive(Clone, Debug)]
pub struct VkRenderGraphNode {
    pub node_type: VkNodeType,
    pub inline_data: NodeData,
    pub storage_index: i64,
    pub links_buffers: IndexRange,
    pub links_images: IndexRange,
}
impl Default for VkRenderGraphNode {
    fn default() -> Self {
        Self {
            node_type: VkNodeType::Unused,
            inline_data: NodeData::default(),
            storage_index: -1,
            links_buffers: IndexRange::default(),
            links_images: IndexRange::default(),
        }
    }
}

/// Static description of a node kind, mirroring the upstream node-info
/// template parameters (type, create info, data, stage, resource kinds).
pub trait NodeInfo {
    type CreateInfo;
    type Data;
    const NODE_TYPE: VkNodeType;
    const PIPELINE_STAGE: u32;
    /// Bitmask: 1 = images, 2 = buffers.
    const RESOURCE_USAGES: u32;
    fn set_node_data(node: &mut VkRenderGraphNode, storage: &mut VkRenderGraphStorage, create_info: &Self::CreateInfo);
    fn build_links(
        resources: &mut dyn StampSource,
        links: &mut LinkLists,
        create_info: &Self::CreateInfo,
    );
}

/// Stamp/link plumbing the node-info implementations need.
pub trait StampSource {
    fn buffer_stamp(&mut self, handle: u64, write: bool) -> (u64, u64);
    fn image_stamp(&mut self, image: u64, write: bool) -> (u64, u64);
}
#[derive(Clone, Debug, Default)]
pub struct LinkLists {
    pub buffers: Vec<(u64, u64, u32)>,
    pub images: Vec<(u64, u64, u32, i32, u32)>,
}

impl VkRenderGraphNode {
    /// Fill a fresh (unused) node from create info via its node-info type.
    pub fn set_node_data<N: NodeInfo>(&mut self, storage: &mut VkRenderGraphStorage, create_info: &N::CreateInfo) {
        debug_assert_eq!(self.node_type, VkNodeType::Unused);
        self.node_type = N::NODE_TYPE;
        N::set_node_data(self, storage, create_info);
    }

    /// Append this node's links and remember the ranges they occupy.
    pub fn build_links<N: NodeInfo>(
        &mut self,
        resources: &mut dyn StampSource,
        links: &mut LinkLists,
        create_info: &N::CreateInfo,
    ) {
        let buffer_start = links.buffers.len() as i64;
        let image_start = links.images.len() as i64;
        N::build_links(resources, links, create_info);
        self.links_buffers = IndexRange::from_begin_end(buffer_start, links.buffers.len() as i64);
        self.links_images = IndexRange::from_begin_end(image_start, links.images.len() as i64);
    }

    /// Allocate the payload slot for in-place filling (draw-style nodes);
    /// the caller writes into it, then finalizes to build links.
    pub fn alloc_node_data<'a>(
        &'a mut self,
        node_type: VkNodeType,
        storage: &'a mut VkRenderGraphStorage,
    ) -> &'a mut NodeData {
        debug_assert_eq!(self.node_type, VkNodeType::Unused);
        self.node_type = node_type;
        // Match on the storage class first: probing with `if let Some(..)`
        // would keep the first `storage` borrow live across the second
        // probe (the returned payload may come from either), which the
        // borrow checker rejects.
        match node_type {
            VkNodeType::Draw
            | VkNodeType::DrawIndexed
            | VkNodeType::DrawIndexedIndirect
            | VkNodeType::DrawIndirect
            | VkNodeType::CopyBuffer => {
                let slot = storage
                    .storage_for_mut(node_type)
                    .expect("block-storage node type");
                let (index, data) = slot.alloc();
                self.storage_index = index;
                data
            }
            VkNodeType::BeginRendering
            | VkNodeType::ClearAttachments
            | VkNodeType::BlitImage
            | VkNodeType::CopyBufferToImage
            | VkNodeType::CopyImage
            | VkNodeType::CopyImageToBuffer
            | VkNodeType::BuildAccelerationStructure => {
                let vec = storage.vec_for_mut(node_type).expect("vec-storage node type");
                let index = vec.len();
                self.storage_index = index as i64;
                vec.push(NodeData::default());
                &mut vec[index]
            }
            _ => &mut self.inline_data,
        }
    }

    pub fn finalize_node<N: NodeInfo>(
        &mut self,
        resources: &mut dyn StampSource,
        links: &mut LinkLists,
        create_info: &N::CreateInfo,
    ) {
        let buffer_start = links.buffers.len() as i64;
        let image_start = links.images.len() as i64;
        N::build_links(resources, links, create_info);
        self.links_buffers = IndexRange::from_begin_end(buffer_start, links.buffers.len() as i64);
        self.links_images = IndexRange::from_begin_end(image_start, links.images.len() as i64);
    }

    pub fn pipeline_stage_get(&self) -> u32 {
        self.node_type.pipeline_stage()
    }

    fn payload<'a>(&'a self, storage: &'a VkRenderGraphStorage) -> &'a NodeData {
        let index = self.storage_index;
        match self.node_type {
            VkNodeType::BeginRendering => &storage.begin_rendering[index as usize],
            VkNodeType::ClearAttachments => &storage.clear_attachments[index as usize],
            VkNodeType::BlitImage => &storage.blit_image[index as usize],
            VkNodeType::CopyBufferToImage => &storage.copy_buffer_to_image[index as usize],
            VkNodeType::CopyImage => &storage.copy_image[index as usize],
            VkNodeType::CopyImageToBuffer => &storage.copy_image_to_buffer[index as usize],
            VkNodeType::BuildAccelerationStructure => {
                &storage.build_acceleration_structure[index as usize]
            }
            VkNodeType::Draw => &storage.draw[index],
            VkNodeType::DrawIndexed => &storage.draw_indexed[index],
            VkNodeType::DrawIndexedIndirect => &storage.draw_indexed_indirect[index],
            VkNodeType::DrawIndirect => &storage.draw_indirect[index],
            VkNodeType::CopyBuffer => &storage.copy_buffer[index],
            _ => &self.inline_data,
        }
    }

    /// Record this node's command. Barriers are the builder's job and must
    /// already have been emitted. Unused nodes record nothing.
    pub fn build_commands(
        &self,
        command_buffer: &mut dyn CommandSink,
        storage: &VkRenderGraphStorage,
        _bound_pipelines: &mut VkBoundPipelines,
    ) {
        if self.node_type == VkNodeType::Unused {
            return;
        }
        command_buffer.record(self.node_type, self.payload(storage), &storage.push_constants);
    }

    /// Release owned payload data. Only update-buffer owns heap data
    /// upstream; every other node type is plain data.
    pub fn free_data(&mut self) {
        if self.node_type == VkNodeType::UpdateBuffer {
            self.inline_data.bytes.clear();
            self.inline_data.bytes.shrink_to_fit();
        }
    }

    pub fn reset(&mut self) {
        self.free_data();
        self.node_type = VkNodeType::Unused;
        self.storage_index = -1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Log(Vec<VkNodeType>);
    impl CommandSink for Log {
        fn record(&mut self, node_type: VkNodeType, _data: &NodeData, _pc: &[u8]) {
            self.0.push(node_type);
        }
    }

    #[test]
    fn storage_reuses_slots_after_reset() {
        let mut storage: VkNodeStorage<u32, 4> = VkNodeStorage::default();
        for expected in 0..5 {
            let (index, slot) = storage.alloc();
            assert_eq!(index, expected);
            *slot = expected as u32;
        }
        assert_eq!(storage.size(), 5);
        storage.reset();
        assert_eq!(storage.size(), 0);
        let (index, _) = storage.alloc();
        assert_eq!(index, 0);
    }

    #[test]
    fn node_dispatch_and_reset() {
        let mut storage = VkRenderGraphStorage::default();
        let mut node = VkRenderGraphNode::default();
        node.alloc_node_data(VkNodeType::Draw, &mut storage).counts[0] = 4;
        assert_eq!(node.pipeline_stage_get(), 0x8000);
        let mut log = Log::default();
        let mut bound = VkBoundPipelines::default();
        node.build_commands(&mut log, &storage, &mut bound);
        assert_eq!(log.0, [VkNodeType::Draw]);
        node.reset();
        assert_eq!(node.node_type, VkNodeType::Unused);
        assert_eq!(node.storage_index, -1);
        assert!(VkRenderGraphStorage::uses_storage(VkNodeType::CopyBuffer));
        assert!(!VkRenderGraphStorage::uses_storage(VkNodeType::FillBuffer));
    }
}
