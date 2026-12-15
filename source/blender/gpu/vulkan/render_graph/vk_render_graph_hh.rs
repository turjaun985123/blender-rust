//! Render graph: nodes referring to resources they read/modify, with
//! versioned links; submission selects nodes (scheduler), then records
//! barriers and commands (command builder). Threading: the tracker mutex
//! is held briefly while adding nodes, longer during execution.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/vk_render_graph.hh";
pub const ORIGINAL_LINES: u32 = 404;
pub const STATUS: &str = "written-partial: per-node CreateInfo overloads collapsed into add_node(node_type, data, build_links closure); tracker owned instead of borrowed";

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

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub type NodeHandle = u64;
pub type ResourceHandle = u64;
pub type DebugGroupNameId = i64;
pub type DebugGroupId = i64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexRange { pub start: i64, pub size: i64 }
impl IndexRange {
    pub fn from_begin_size(start: i64, size: i64) -> Self { Self { start, size } }
    pub fn from_begin_end(start: i64, end: i64) -> Self { Self { start, size: end - start } }
    pub fn as_range(&self) -> std::ops::Range<usize> {
        self.start as usize..(self.start + self.size) as usize
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceWithStamp { pub handle: ResourceHandle, pub stamp: u64 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferLink { pub resource: ResourceWithStamp, pub vk_access_flags: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageLink {
    pub resource: ResourceWithStamp,
    pub vk_access_flags: u32,
    pub vk_image_layout: i32,
    pub vk_image_aspect: u32,
}
#[derive(Clone, Debug, Default)]
pub struct VkRenderGraphLinks {
    pub buffers: Vec<BufferLink>,
    pub images: Vec<ImageLink>,
}
impl VkRenderGraphLinks {
    pub fn clear(&mut self) { self.buffers.clear(); self.images.clear(); }
}

/// Payload record for storage-backed nodes (see node header port).
#[derive(Clone, Debug, Default)]
pub struct NodeData {
    pub handles: [u64; 4],
    pub counts: [u32; 6],
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, Default)]
pub struct VkNodeStorage {
    pub data: Vec<NodeData>,
    pub next: i64,
}
impl VkNodeStorage {
    pub fn alloc(&mut self) -> (i64, &mut NodeData) {
        if self.next as usize >= self.data.len() {
            self.data.resize(self.data.len() + 1024, NodeData::default());
        }
        let index = self.next;
        self.next += 1;
        (index, &mut self.data[index as usize])
    }
    pub fn reset(&mut self) { self.next = 0; }
    pub fn size(&self) -> i64 { self.next }
    pub fn capacity(&self) -> usize { self.data.capacity() }
}

#[derive(Clone, Debug, Default)]
pub struct VkRenderGraphStorage {
    pub begin_rendering: Vec<NodeData>,
    pub clear_attachments: Vec<NodeData>,
    pub blit_image: Vec<NodeData>,
    pub copy_buffer_to_image: Vec<NodeData>,
    pub copy_image: Vec<NodeData>,
    pub copy_image_to_buffer: Vec<NodeData>,
    pub draw: VkNodeStorage,
    pub draw_indexed: VkNodeStorage,
    pub draw_indexed_indirect: VkNodeStorage,
    pub draw_indirect: VkNodeStorage,
    pub copy_buffer: VkNodeStorage,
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
}

#[derive(Clone, Debug)]
pub struct VkRenderGraphNode {
    pub node_type: VkNodeType,
    pub inline_data: NodeData,
    pub storage_index: i64,
    pub links_buffers: IndexRange,
    pub links_images: IndexRange,
    /// Synchronization nodes: reset tracked layout to undefined afterwards.
    pub reset_layout_to_undefined: bool,
}
impl Default for VkRenderGraphNode {
    fn default() -> Self {
        Self {
            node_type: VkNodeType::Unused,
            inline_data: NodeData::default(),
            storage_index: -1,
            links_buffers: IndexRange::default(),
            links_images: IndexRange::default(),
            reset_layout_to_undefined: false,
        }
    }
}
impl VkRenderGraphNode {
    pub fn free_data(&mut self) {
        if self.node_type == VkNodeType::UpdateBuffer {
            self.inline_data.bytes.clear();
        }
    }
}

/// Resource tracker stand-in: ref counts plus the device mutex. The graph
/// borrows it upstream; here it is owned so the file stands alone.
#[derive(Debug, Default)]
pub struct VkResourceStateTracker {
    pub ref_counts: Vec<i32>,
    pub mutex: Arc<Mutex<()>>,
    pub use_dynamic_rendering_local_read: bool,
}
impl VkResourceStateTracker {
    pub fn resource_count(&self) -> usize { self.ref_counts.len() }
    pub fn ref_resource_impl(&mut self, handle: ResourceHandle) {
        self.ref_counts[handle as usize] += 1;
    }
    pub fn deref_resources(&mut self, usages: &[bool]) {
        for (handle, used) in usages.iter().enumerate() {
            if *used {
                self.ref_counts[handle] -= 1;
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DebugGroup {
    pub name: String,
    pub color: [f32; 4],
}
impl Eq for DebugGroup {}
impl std::hash::Hash for DebugGroup {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.name.hash(state);
        for component in self.color {
            component.to_bits().hash(state);
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DebugState {
    pub groups: Vec<DebugGroup>,
    group_ids: HashMap<DebugGroup, DebugGroupNameId>,
    pub group_stack: Vec<DebugGroupNameId>,
    pub group_used: bool,
    pub used_groups: Vec<Vec<DebugGroupNameId>>,
    pub node_group_map: Vec<DebugGroupId>,
}
impl DebugState {
    fn index_of_or_add(&mut self, group: DebugGroup) -> DebugGroupNameId {
        if let Some(id) = self.group_ids.get(&group) {
            return *id;
        }
        let id = self.groups.len() as DebugGroupNameId;
        self.group_ids.insert(group.clone(), id);
        self.groups.push(group);
        id
    }
    fn clear(&mut self) {
        self.node_group_map.clear();
        self.used_groups.clear();
        self.group_stack.clear();
        self.groups.clear();
        self.group_ids.clear();
        self.group_used = false;
    }
}

/// Handle to in-place node data allocated from the graph; fill it, then
/// finalize with the node's create info to build its links.
pub struct VkNodeData<'a> {
    pub node_handle: NodeHandle,
    pub data: &'a mut NodeData,
}

/// Graph of GPU commands: nodes plus resource links, serialized into a
/// command buffer at submission (scheduler orders, builder barriers).
/// Adding nodes takes the tracker mutex briefly; execution holds it longer.
pub struct VkRenderGraph {
    pub nodes: Vec<VkRenderGraphNode>,
    pub links: VkRenderGraphLinks,
    pub storage: VkRenderGraphStorage,
    pub resources: VkResourceStateTracker,
    resource_usages: Vec<bool>,
    pub debug: DebugState,
    /// Mirrors the global `--debug-gpu` flag for debug-group recording.
    pub debug_gpu: bool,
}

pub const GPU_DEBUG_GROUP_COLOR_DEFAULT: [f32; 4] = [0.0, 0.0, 0.0, 0.0];

impl VkRenderGraph {
    pub fn new(resources: VkResourceStateTracker) -> Self {
        Self {
            nodes: Vec::new(),
            links: VkRenderGraphLinks::default(),
            storage: VkRenderGraphStorage::default(),
            resources,
            resource_usages: Vec::new(),
            debug: DebugState::default(),
            debug_gpu: false,
        }
    }

    fn record_debug_group(&mut self, node_handle: NodeHandle) {
        if !self.debug_gpu {
            return;
        }
        if !self.debug.group_used {
            self.debug.group_used = true;
            let stack = self.debug.group_stack.clone();
            self.debug.used_groups.push(stack);
        }
        if self.nodes.len() > self.debug.node_group_map.len() {
            self.debug.node_group_map.resize(self.nodes.len(), -1);
        }
        self.debug.node_group_map[node_handle as usize] =
            self.debug.used_groups.len() as DebugGroupId - 1;
    }

    fn ref_resources(&mut self, node: &VkRenderGraphNode) {
        debug_assert!(self.resource_usages.len() <= self.resources.resource_count());
        self.resource_usages.resize(self.resources.resource_count(), false);
        let handles: Vec<ResourceHandle> = self.links.buffers[node.links_buffers.as_range()]
            .iter()
            .map(|link| link.resource.handle)
            .chain(
                self.links.images[node.links_images.as_range()]
                    .iter()
                    .map(|link| link.resource.handle),
            )
            .collect();
        for handle in handles {
            if self.resource_usages[handle as usize] {
                continue;
            }
            self.resource_usages[handle as usize] = true;
            self.resources.ref_resource_impl(handle);
        }
    }

    fn build_links_for(
        &mut self,
        node_handle: NodeHandle,
        build: impl FnOnce(&mut VkResourceStateTracker, &mut VkRenderGraphLinks),
    ) {
        let buffer_start = self.links.buffers.len() as i64;
        let image_start = self.links.images.len() as i64;
        build(&mut self.resources, &mut self.links);
        let node = &mut self.nodes[node_handle as usize];
        node.links_buffers =
            IndexRange::from_begin_end(buffer_start, self.links.buffers.len() as i64);
        node.links_images =
            IndexRange::from_begin_end(image_start, self.links.images.len() as i64);
    }

    /// Add a node: store payload, build links, reference its resources.
    /// `build_links` stands in for the node-info link builder.
    pub fn add_node(
        &mut self,
        node_type: VkNodeType,
        data: NodeData,
        build_links: impl FnOnce(&mut VkResourceStateTracker, &mut VkRenderGraphLinks),
    ) -> NodeHandle {
        let mutex = self.resources.mutex.clone();
        let _lock = mutex.lock().unwrap();
        let node_handle = self.nodes.len() as NodeHandle;
        self.nodes.push(VkRenderGraphNode {
            node_type,
            inline_data: data,
            ..VkRenderGraphNode::default()
        });
        self.build_links_for(node_handle, build_links);
        let node = self.nodes[node_handle as usize].clone();
        self.ref_resources(&node);
        self.record_debug_group(node_handle);
        node_handle
    }

    /// Allocate a storage-backed node for in-place filling.
    pub fn alloc_node(&mut self, node_type: VkNodeType) -> (NodeHandle, &mut NodeData) {
        let node_handle = self.nodes.len() as NodeHandle;
        self.nodes.push(VkRenderGraphNode {
            node_type,
            ..VkRenderGraphNode::default()
        });
        macro_rules! alloc_from {
            ($field:ident) => {{
                let (index, _) = self.storage.$field.alloc();
                self.nodes[node_handle as usize].storage_index = index;
                return (node_handle, &mut self.storage.$field.data[index as usize]);
            }};
        }
        match node_type {
            VkNodeType::Draw => alloc_from!(draw),
            VkNodeType::DrawIndexed => alloc_from!(draw_indexed),
            VkNodeType::DrawIndexedIndirect => alloc_from!(draw_indexed_indirect),
            VkNodeType::DrawIndirect => alloc_from!(draw_indirect),
            VkNodeType::CopyBuffer => alloc_from!(copy_buffer),
            _ => (node_handle, &mut self.nodes[node_handle as usize].inline_data),
        }
    }

    pub fn finalize_node(
        &mut self,
        node_handle: NodeHandle,
        build_links: impl FnOnce(&mut VkResourceStateTracker, &mut VkRenderGraphLinks),
    ) {
        let mutex = self.resources.mutex.clone();
        let _lock = mutex.lock().unwrap();
        self.record_debug_group(node_handle);
        self.build_links_for(node_handle, build_links);
        let node = self.nodes[node_handle as usize].clone();
        self.ref_resources(&node);
    }

    /// Mutable copy-buffer payload, so a streaming copy can be extended
    /// instead of adding another node (fewer barriers).
    pub fn get_copy_buffer_data(&mut self, node_handle: NodeHandle) -> &mut NodeData {
        let node = &self.nodes[node_handle as usize];
        debug_assert_eq!(node.node_type, VkNodeType::CopyBuffer);
        let index = node.storage_index;
        &mut self.storage.copy_buffer.data[index as usize]
    }

    /// Copy push constants into graph storage; returns their byte range.
    pub fn copy_push_constants(&mut self, push_constants: &[u8]) -> IndexRange {
        let start = self.storage.push_constants.len() as i64;
        self.storage.push_constants.extend_from_slice(push_constants);
        IndexRange::from_begin_size(start, push_constants.len() as i64)
    }

    pub fn debug_group_begin(&mut self, name: &str, color: [f32; 4]) {
        let mut use_color = color;
        if color == GPU_DEBUG_GROUP_COLOR_DEFAULT && !self.debug.group_stack.is_empty() {
            let parent = *self.debug.group_stack.last().unwrap();
            use_color = self.debug.groups[parent as usize].color;
        }
        let name_id = self.debug.index_of_or_add(DebugGroup {
            name: name.to_string(),
            color: use_color,
        });
        self.debug.group_stack.push(name_id);
        self.debug.group_used = false;
    }

    pub fn debug_group_end(&mut self) {
        self.debug.group_stack.pop();
        self.debug.group_used = false;
    }

    /// `/outer/inner` path for a node, empty unless debug groups are on.
    pub fn full_debug_group(&self, node_handle: NodeHandle) -> String {
        if !self.debug_gpu {
            return String::new();
        }
        let debug_group = self.debug.node_group_map[node_handle as usize];
        if debug_group == -1 {
            return String::new();
        }
        let mut out = String::new();
        for name_id in &self.debug.used_groups[debug_group as usize] {
            out.push('/');
            out.push_str(&self.debug.groups[*name_id as usize].name);
        }
        out
    }

    pub fn next_node_handle(&self) -> NodeHandle {
        self.nodes.len() as NodeHandle
    }
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn debug_print(&self, node_handle: NodeHandle) -> String {
        format!("NODE:\n  type:{}\n", self.nodes[node_handle as usize].node_type)
    }

    /// Clear nodes/links/storage and release resource references.
    pub fn reset(&mut self) {
        self.deref_resources();
        self.links.clear();
        for node in &mut self.nodes {
            node.free_data();
        }
        self.nodes.clear();
        self.storage.reset();
        self.debug.clear();
    }

    /// Release the graph's reference to each in-use resource; call once
    /// after submission so zero-ref resources become discardable.
    pub fn deref_resources(&mut self) {
        self.resources.deref_resources(&self.resource_usages);
        for used in &mut self.resource_usages {
            *used = false;
        }
    }

    pub fn memstats(&self) -> String {
        let mut out = format!(
            "memstats nodes: ({}/{}), links(buffer): ({}/{}), links(images): ({}/{})\n",
            self.nodes.len(),
            self.nodes.capacity(),
            self.links.buffers.len(),
            self.links.buffers.capacity(),
            self.links.images.len(),
            self.links.images.capacity(),
        );
        let storages: [(&str, usize, usize); 10] = [
            ("begin_rendering", self.storage.begin_rendering.len(), self.storage.begin_rendering.capacity()),
            ("clear_attachments", self.storage.clear_attachments.len(), self.storage.clear_attachments.capacity()),
            ("blit_image", self.storage.blit_image.len(), self.storage.blit_image.capacity()),
            ("copy_buffer_to_image", self.storage.copy_buffer_to_image.len(), self.storage.copy_buffer_to_image.capacity()),
            ("copy_image", self.storage.copy_image.len(), self.storage.copy_image.capacity()),
            ("copy_image_to_buffer", self.storage.copy_image_to_buffer.len(), self.storage.copy_image_to_buffer.capacity()),
            ("draw", self.storage.draw.size() as usize, self.storage.draw.capacity()),
            ("draw_indexed", self.storage.draw_indexed.size() as usize, self.storage.draw_indexed.capacity()),
            ("draw_indexed_indirect", self.storage.draw_indexed_indirect.size() as usize, self.storage.draw_indexed_indirect.capacity()),
            ("draw_indirect", self.storage.draw_indirect.size() as usize, self.storage.draw_indirect.capacity()),
        ];
        for (name, size, capacity) in storages {
            out.push_str(&format!(" {name} : ({size} / {capacity})\n "));
        }
        out
    }

    pub fn linked_images(&self, node: &VkRenderGraphNode) -> &[ImageLink] {
        &self.links.images[node.links_images.as_range()]
    }
    pub fn linked_images_by_handle(&self, node_handle: NodeHandle) -> &[ImageLink] {
        self.linked_images(&self.nodes[node_handle as usize])
    }
    pub fn linked_buffers(&self, node: &VkRenderGraphNode) -> &[BufferLink] {
        &self.links.buffers[node.links_buffers.as_range()]
    }
    pub fn linked_buffers_by_handle(&self, node_handle: NodeHandle) -> &[BufferLink] {
        self.linked_buffers(&self.nodes[node_handle as usize])
    }
}

/// Node kinds with a dedicated `add_node` overload upstream.
pub const ADD_NODE_KINDS: &[VkNodeType] = &[
    VkNodeType::BeginQuery,
    VkNodeType::BeginRendering,
    VkNodeType::BuildAccelerationStructure,
    VkNodeType::EndQuery,
    VkNodeType::EndRendering,
    VkNodeType::ClearAttachments,
    VkNodeType::ClearColorImage,
    VkNodeType::ClearDepthStencilImage,
    VkNodeType::FillBuffer,
    VkNodeType::CopyBufferToImage,
    VkNodeType::CopyImage,
    VkNodeType::CopyImageToBuffer,
    VkNodeType::BlitImage,
    VkNodeType::Dispatch,
    VkNodeType::DispatchIndirect,
    VkNodeType::ResetQueryPool,
    VkNodeType::UpdateBuffer,
    VkNodeType::UpdateMipmaps,
    VkNodeType::Synchronization,
    VkNodeType::SynchronizeReadback,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn graph_with_resources(count: usize) -> VkRenderGraph {
        let mut resources = VkResourceStateTracker::default();
        resources.ref_counts = vec![1; count];
        VkRenderGraph::new(resources)
    }

    #[test]
    fn add_node_refs_resources_once_and_reset_releases() {
        let mut graph = graph_with_resources(2);
        graph.debug_gpu = true;
        graph.debug_group_begin("outer", [1.0, 0.0, 0.0, 1.0]);
        let handle = graph.add_node(VkNodeType::FillBuffer, NodeData::default(), |_, links| {
            links.buffers.push(BufferLink {
                resource: ResourceWithStamp { handle: 0, stamp: 0 },
                vk_access_flags: 0x1000,
            });
            links.buffers.push(BufferLink {
                resource: ResourceWithStamp { handle: 0, stamp: 1 },
                vk_access_flags: 0x1000,
            });
        });
        assert_eq!(graph.resources.ref_counts[0], 2);
        assert_eq!(graph.full_debug_group(handle), "/outer");
        assert_eq!(graph.next_node_handle(), 1);
        assert!(graph.memstats().contains("nodes: (1/"));
        graph.reset();
        assert!(graph.is_empty());
        assert_eq!(graph.resources.ref_counts[0], 1);
    }

    #[test]
    fn alloc_finalize_and_push_constants() {
        let mut graph = graph_with_resources(1);
        let (handle, data) = graph.alloc_node(VkNodeType::CopyBuffer);
        data.counts[0] = 32;
        graph.finalize_node(handle, |_, links| {
            links.buffers.push(BufferLink::default());
        });
        graph.get_copy_buffer_data(handle).counts[0] = 64;
        assert_eq!(graph.storage.copy_buffer.data[0].counts[0], 64);
        let range = graph.copy_push_constants(&[1, 2, 3, 4]);
        assert_eq!(range, IndexRange::from_begin_size(0, 4));
        assert_eq!(ADD_NODE_KINDS.len(), 20);
    }
}
