//! Scheduler interface: selects render-graph nodes and reorders them so
//! transfers/dispatches sit outside rendering scopes where possible.
//! (Dependency-driven pruning of unneeded nodes is not implemented
//! upstream yet; selection is all nodes in insertion order.)

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/vk_scheduler.hh";
pub const ORIGINAL_LINES: u32 = 117;
pub const STATUS: &str = "written";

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
pub type ResourceHandle = u64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceWithStamp { pub handle: ResourceHandle, pub stamp: u64 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferLink { pub resource: ResourceWithStamp, pub vk_access_flags: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageLink { pub resource: ResourceWithStamp, pub vk_access_flags: u32 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexRange { pub start: i64, pub size: i64 }
impl IndexRange {
    pub fn from_begin_size(start: i64, size: i64) -> Self { Self { start, size } }
    pub fn is_empty(&self) -> bool { self.size == 0 }
    pub fn as_range(&self) -> std::ops::Range<usize> {
        self.start as usize..(self.start + self.size) as usize
    }
}

#[derive(Clone, Debug, Default)]
pub struct NodeLinks { pub buffers: IndexRange, pub images: IndexRange }

#[derive(Clone, Debug, Default)]
pub struct VkRenderGraphNode {
    pub node_type: VkNodeType,
    pub links: NodeLinks,
}

/// Minimal graph view the scheduler reads: nodes plus their links.
#[derive(Clone, Debug, Default)]
pub struct VkRenderGraph {
    pub nodes: Vec<VkRenderGraphNode>,
    pub buffer_links: Vec<BufferLink>,
    pub image_links: Vec<ImageLink>,
}
impl VkRenderGraph {
    pub fn linked_buffers(&self, node: &VkRenderGraphNode) -> &[BufferLink] {
        &self.buffer_links[node.links.buffers.as_range()]
    }
    pub fn linked_images(&self, node: &VkRenderGraphNode) -> &[ImageLink] {
        &self.image_links[node.links.images.as_range()]
    }
}

/// Selects and reorders graph nodes for submission. Selection is currently
/// "all nodes, insertion order" (dependency pruning is future work); the
/// reordering moves initial transfers first and pushes transfer/dispatch
/// work out of rendering scopes where that is safe.
#[derive(Clone, Debug, Default)]
pub struct VkScheduler {
    result: Vec<NodeHandle>,
}

impl VkScheduler {
    /// Result is cached in the scheduler and invalidated by the next call.
    pub fn select_nodes(&mut self, render_graph: &VkRenderGraph) -> &[NodeHandle] {
        self.result.clear();
        self.result.extend(0..render_graph.nodes.len() as NodeHandle);
        self.reorder_nodes(render_graph);
        &self.result
    }

    fn reorder_nodes(&mut self, render_graph: &VkRenderGraph) {
        self.move_initial_transfer_to_start(render_graph);
        self.move_transfer_and_dispatch_outside_rendering_scope(render_graph);
    }

    /// First (begin, end) index pair of a rendering scope in `search_range`.
    fn find_rendering_scope(
        &self,
        render_graph: &VkRenderGraph,
        search_range: IndexRange,
    ) -> Option<(i64, i64)> {
        let mut rendering_start: i64 = -1;
        for index in search_range.start..search_range.start + search_range.size {
            let node = &render_graph.nodes[self.result[index as usize] as usize];
            if node.node_type == VkNodeType::BeginRendering {
                rendering_start = index;
            }
            if node.node_type == VkNodeType::EndRendering && rendering_start != -1 {
                return Some((rendering_start, index));
            }
        }
        debug_assert_eq!(rendering_start, -1, "unmatched begin-rendering node");
        None
    }

    fn foreach_rendering_scope<F: FnMut(&mut Self, i64, i64)>(
        &mut self,
        render_graph: &VkRenderGraph,
        mut func: F,
    ) {
        let mut search = IndexRange::from_begin_size(0, self.result.len() as i64);
        while let Some((start, end)) = self.find_rendering_scope(render_graph, search) {
            func(self, start, end);
            search = IndexRange::from_begin_size(end + 1, self.result.len() as i64 - end - 1);
        }
    }

    /// Transfers writing a resource for the first time (stamp 0 on every
    /// linked resource) can run before everything else, reducing pipeline
    /// switches between drawing work.
    fn move_initial_transfer_to_start(&mut self, render_graph: &VkRenderGraph) {
        let mut data_transfers: Vec<NodeHandle> = Vec::with_capacity(self.result.len());
        let mut other_nodes: Vec<NodeHandle> = Vec::with_capacity(self.result.len());
        for &index in &self.result {
            let node = &render_graph.nodes[index as usize];
            let buffers = render_graph.linked_buffers(node);
            let images = render_graph.linked_images(node);
            let initial = match node.node_type {
                VkNodeType::CopyBuffer => {
                    buffers[0].resource.stamp == 0 && buffers[1].resource.stamp == 0
                }
                VkNodeType::CopyBufferToImage | VkNodeType::CopyImageToBuffer => {
                    buffers[0].resource.stamp == 0 && images[0].resource.stamp == 0
                }
                VkNodeType::FillBuffer | VkNodeType::UpdateBuffer => {
                    buffers[0].resource.stamp == 0
                }
                _ => false,
            };
            if initial {
                data_transfers.push(index);
            } else {
                other_nodes.push(index);
            }
        }
        self.result[..data_transfers.len()].copy_from_slice(&data_transfers);
        self.result[data_transfers.len()..].copy_from_slice(&other_nodes);
    }

    /// Shrink each rendering scope to its graphics nodes: non-rendering
    /// nodes at the edges swap outside, and buffer updates whose buffer no
    /// earlier in-scope node touched move before the scope entirely.
    fn move_transfer_and_dispatch_outside_rendering_scope(
        &mut self,
        render_graph: &VkRenderGraph,
    ) {
        let mut pre_rendering_scope: Vec<NodeHandle> = Vec::new();
        let mut rendering_scope: Vec<NodeHandle> = Vec::new();
        let mut used_buffers: std::collections::HashSet<ResourceHandle> =
            std::collections::HashSet::new();

        self.foreach_rendering_scope(render_graph, |scheduler, start, end| {
            let (mut start_index, mut end_index) = (start, end);
            // End-rendering directly after the last graphics node.
            let mut index = end_index - 1;
            while index >= start_index {
                let node = &render_graph.nodes[scheduler.result[index as usize] as usize];
                if node.node_type.is_rendering() {
                    break;
                }
                scheduler.result.swap(end_index as usize, index as usize);
                end_index -= 1;
                index -= 1;
            }
            // Begin-rendering directly before the first graphics node.
            let mut index = start_index + 1;
            while index < end_index {
                let node = &render_graph.nodes[scheduler.result[index as usize] as usize];
                if node.node_type.is_rendering() {
                    break;
                }
                scheduler.result.swap(start_index as usize, index as usize);
                start_index += 1;
                index += 1;
            }

            pre_rendering_scope.clear();
            rendering_scope.clear();
            used_buffers.clear();
            for index in (start_index + 1)..end_index {
                let node_handle = scheduler.result[index as usize];
                let node = &render_graph.nodes[node_handle as usize];
                let mut add_to_rendering_scope = !rendering_scope.is_empty();
                if node.node_type == VkNodeType::UpdateBuffer {
                    let first_buffer =
                        render_graph.buffer_links[node.links.buffers.start as usize];
                    if !used_buffers.contains(&first_buffer.resource.handle) {
                        pre_rendering_scope.push(node_handle);
                        add_to_rendering_scope = false;
                        if rendering_scope.is_empty() {
                            rendering_scope.extend_from_slice(
                                &scheduler.result
                                    [start_index as usize..index as usize],
                            );
                        }
                    }
                }
                if add_to_rendering_scope {
                    rendering_scope.push(node_handle);
                }
                for link in render_graph.linked_buffers(node) {
                    used_buffers.insert(link.resource.handle);
                }
            }
            if !pre_rendering_scope.is_empty() {
                let at = start_index as usize;
                scheduler.result[at..at + pre_rendering_scope.len()]
                    .copy_from_slice(&pre_rendering_scope);
                let at = at + pre_rendering_scope.len();
                scheduler.result[at..at + rendering_scope.len()]
                    .copy_from_slice(&rendering_scope);
            }
        });
    }

    pub fn debug_print(&self, render_graph: &VkRenderGraph) -> String {
        let mut out = String::new();
        let mut indent = 0i32;
        for &node_handle in &self.result {
            let node = &render_graph.nodes[node_handle as usize];
            if node.node_type == VkNodeType::EndRendering {
                indent -= 1;
            }
            for _ in 0..indent {
                out.push_str("  ");
            }
            out.push_str(node.node_type.name());
            out.push('\n');
            if node.node_type == VkNodeType::BeginRendering {
                indent += 1;
            }
        }
        out.push('\n');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(node_type: VkNodeType) -> VkRenderGraphNode {
        VkRenderGraphNode { node_type, links: NodeLinks::default() }
    }
    fn node_with_buffer(node_type: VkNodeType, graph: &mut VkRenderGraph, handle: u64, stamp: u64) -> VkRenderGraphNode {
        let start = graph.buffer_links.len() as i64;
        graph.buffer_links.push(BufferLink { resource: ResourceWithStamp { handle, stamp }, vk_access_flags: 0 });
        VkRenderGraphNode {
            node_type,
            links: NodeLinks { buffers: IndexRange::from_begin_size(start, 1), images: IndexRange::default() },
        }
    }

    #[test]
    fn initial_copy_moves_before_rendering_scope() {
        let mut graph = VkRenderGraph::default();
        graph.nodes.push(node(VkNodeType::BeginRendering));
        // Copy with both stamps 0 (two buffer links).
        let start = graph.buffer_links.len() as i64;
        graph.buffer_links.push(BufferLink { resource: ResourceWithStamp { handle: 1, stamp: 0 }, vk_access_flags: 0x800 });
        graph.buffer_links.push(BufferLink { resource: ResourceWithStamp { handle: 2, stamp: 0 }, vk_access_flags: 0x1000 });
        graph.nodes.push(VkRenderGraphNode {
            node_type: VkNodeType::CopyBuffer,
            links: NodeLinks { buffers: IndexRange::from_begin_size(start, 2), images: IndexRange::default() },
        });
        graph.nodes.push(node(VkNodeType::EndRendering));
        let mut scheduler = VkScheduler::default();
        assert_eq!(scheduler.select_nodes(&graph), [1, 0, 2]);
    }

    #[test]
    fn update_of_unused_buffer_moves_before_scope() {
        let mut graph = VkRenderGraph::default();
        graph.nodes.push(node(VkNodeType::BeginRendering));
        let update = node_with_buffer(VkNodeType::UpdateBuffer, &mut graph, 7, 1);
        graph.nodes.push(update);
        graph.nodes.push(node(VkNodeType::Draw));
        graph.nodes.push(node(VkNodeType::EndRendering));
        let mut scheduler = VkScheduler::default();
        let order = scheduler.select_nodes(&graph).to_vec();
        assert_eq!(order, [1, 0, 2, 3]);
        assert!(scheduler.debug_print(&graph).contains("BEGIN_RENDERING"));
    }
}
