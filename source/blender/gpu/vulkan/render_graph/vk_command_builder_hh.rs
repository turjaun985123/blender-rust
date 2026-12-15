//! Command builder interface: execution groups, pre/post/within-scope
//! barriers, sub-resource image tracking and debug-group activation.
//! Declared-but-undefined upstream layer-tracking helpers are not ported
//! (no definitions exist); ImageTracker is the live mechanism.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/vk_command_builder.hh";
pub const ORIGINAL_LINES: u32 = 408;
pub const STATUS: &str = "written-partial: graph/resources/command buffer as local stand-ins; layer_tracking_* declarations have no upstream definitions and are omitted";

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
// Access bits
pub const VK_ACCESS_INDIRECT_COMMAND_READ_BIT: u32 = 0x1;
pub const VK_ACCESS_INDEX_READ_BIT: u32 = 0x2;
pub const VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT: u32 = 0x4;
pub const VK_ACCESS_UNIFORM_READ_BIT: u32 = 0x8;
pub const VK_ACCESS_INPUT_ATTACHMENT_READ_BIT: u32 = 0x10;
pub const VK_ACCESS_SHADER_READ_BIT: u32 = 0x20;
pub const VK_ACCESS_SHADER_WRITE_BIT: u32 = 0x40;
pub const VK_ACCESS_COLOR_ATTACHMENT_READ_BIT: u32 = 0x80;
pub const VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT: u32 = 0x100;
pub const VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT: u32 = 0x200;
pub const VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT: u32 = 0x400;
pub const VK_ACCESS_TRANSFER_READ_BIT: u32 = 0x800;
pub const VK_ACCESS_TRANSFER_WRITE_BIT: u32 = 0x1000;
pub const VK_ACCESS_HOST_READ_BIT: u32 = 0x2000;
pub const VK_ACCESS_HOST_WRITE_BIT: u32 = 0x4000;
pub const VK_ACCESS_MEMORY_READ_BIT: u32 = 0x8000;
pub const VK_ACCESS_MEMORY_WRITE_BIT: u32 = 0x10000;
pub const VK_ACCESS_NONE: u32 = 0;
pub const VK_ACCESS_WRITE_MASK: u32 = VK_ACCESS_SHADER_WRITE_BIT
    | VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT
    | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT
    | VK_ACCESS_TRANSFER_WRITE_BIT
    | VK_ACCESS_HOST_WRITE_BIT;
// Pipeline stages
pub const VK_PIPELINE_STAGE_NONE: u32 = 0;
pub const VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT: u32 = 0x1;
pub const VK_PIPELINE_STAGE_DRAW_INDIRECT_BIT: u32 = 0x2;
pub const VK_PIPELINE_STAGE_VERTEX_INPUT_BIT: u32 = 0x4;
pub const VK_PIPELINE_STAGE_VERTEX_SHADER_BIT: u32 = 0x8;
pub const VK_PIPELINE_STAGE_TESSELLATION_CONTROL_SHADER_BIT: u32 = 0x10;
pub const VK_PIPELINE_STAGE_TESSELLATION_EVALUATION_SHADER_BIT: u32 = 0x20;
pub const VK_PIPELINE_STAGE_GEOMETRY_SHADER_BIT: u32 = 0x40;
pub const VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT: u32 = 0x80;
pub const VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT: u32 = 0x100;
pub const VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT: u32 = 0x200;
pub const VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT: u32 = 0x400;
pub const VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT: u32 = 0x800;
pub const VK_PIPELINE_STAGE_TRANSFER_BIT: u32 = 0x1000;
pub const VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT: u32 = 0x2000;
pub const VK_PIPELINE_STAGE_HOST_BIT: u32 = 0x4000;
pub const VK_PIPELINE_STAGE_ALL_GRAPHICS_BIT: u32 = 0x8000;
pub const VK_PIPELINE_STAGE_ALL_COMMANDS_BIT: u32 = 0x10000;
pub const VK_DEPENDENCY_BY_REGION_BIT: u32 = 0x1;
pub const VK_QUEUE_FAMILY_IGNORED: u32 = u32::MAX;
pub const VK_WHOLE_SIZE: u64 = u64::MAX;
pub const VK_IMAGE_ASPECT_COLOR_BIT: u32 = 0x1;
pub const VK_IMAGE_ASPECT_DEPTH_BIT: u32 = 0x2;
pub const VK_IMAGE_ASPECT_STENCIL_BIT: u32 = 0x4;
pub const VK_ATTACHMENT_LOAD_OP_LOAD: u32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VkImageLayout {
    Undefined = 0,
    General = 1,
    ColorAttachmentOptimal = 2,
    DepthStencilAttachmentOptimal = 3,
    DepthStencilReadOnlyOptimal = 4,
    ShaderReadOnlyOptimal = 5,
    TransferSrcOptimal = 6,
    TransferDstOptimal = 7,
    DepthAttachmentOptimal = 1_000_241_001,
    StencilAttachmentOptimal = 1_000_241_003,
    PresentSrcKhr = 1_000_001_002,
    RenderingLocalReadKhr = 1_000_232_000,
}
impl VkImageLayout {
    pub fn name(self) -> &'static str {
        match self {
            Self::Undefined => "VK_IMAGE_LAYOUT_UNDEFINED",
            Self::General => "VK_IMAGE_LAYOUT_GENERAL",
            Self::ColorAttachmentOptimal => "VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL",
            Self::DepthStencilAttachmentOptimal => "VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL",
            Self::DepthStencilReadOnlyOptimal => "VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL",
            Self::ShaderReadOnlyOptimal => "VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL",
            Self::TransferSrcOptimal => "VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL",
            Self::TransferDstOptimal => "VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL",
            Self::DepthAttachmentOptimal => "VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_OPTIMAL",
            Self::StencilAttachmentOptimal => "VK_IMAGE_LAYOUT_STENCIL_ATTACHMENT_OPTIMAL",
            Self::PresentSrcKhr => "VK_IMAGE_LAYOUT_PRESENT_SRC_KHR",
            Self::RenderingLocalReadKhr => "VK_IMAGE_LAYOUT_RENDERING_LOCAL_READ_KHR",
        }
    }
}

pub type NodeHandle = u64;
pub type ResourceHandle = u64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexRange { pub start: i64, pub size: i64 }
impl IndexRange {
    pub fn from_begin_size(start: i64, size: i64) -> Self { Self { start, size } }
    pub fn from_begin_end(start: i64, end: i64) -> Self { Self { start, size: end - start } }
    pub fn is_empty(&self) -> bool { self.size == 0 }
    pub fn first(&self) -> i64 { self.start }
    pub fn with_new_end(&self, end: i64) -> Self { Self::from_begin_end(self.start, end) }
    pub fn as_range(&self) -> std::ops::Range<usize> {
        self.start as usize..(self.start + self.size) as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VkSubImageRange {
    pub mipmap_level: u32,
    pub mipmap_count: u32,
    pub layer_base: u32,
    pub layer_count: u32,
}
impl Default for VkSubImageRange {
    fn default() -> Self {
        Self { mipmap_level: 0, mipmap_count: u32::MAX, layer_base: 0, layer_count: u32::MAX }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceWithStamp { pub handle: ResourceHandle, pub stamp: u64 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferLink {
    pub resource: ResourceWithStamp,
    pub vk_access_flags: u32,
}
impl BufferLink {
    pub fn has_write_access(&self) -> bool { self.vk_access_flags & VK_ACCESS_WRITE_MASK != 0 }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageLink {
    pub resource: ResourceWithStamp,
    pub vk_access_flags: u32,
    pub vk_image_layout: VkImageLayout,
    pub vk_image_aspect: u32,
    pub subimage: VkSubImageRange,
}
impl ImageLink {
    pub fn has_write_access(&self) -> bool { self.vk_access_flags & VK_ACCESS_WRITE_MASK != 0 }
}
impl Default for ImageLink {
    fn default() -> Self {
        Self {
            resource: ResourceWithStamp::default(),
            vk_access_flags: 0,
            vk_image_layout: VkImageLayout::Undefined,
            vk_image_aspect: 0,
            subimage: VkSubImageRange::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VkResourceBarrierState {
    pub vk_access: u32,
    pub vk_pipeline_stages: u32,
    pub image_layout: VkImageLayout,
}
impl Default for VkResourceBarrierState {
    fn default() -> Self {
        Self { vk_access: 0, vk_pipeline_stages: 0, image_layout: VkImageLayout::Undefined }
    }
}
impl VkResourceBarrierState {
    pub fn is_new_stamp(&self) -> bool {
        self.vk_access
            & (VK_ACCESS_SHADER_WRITE_BIT
                | VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT
                | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT
                | VK_ACCESS_TRANSFER_WRITE_BIT
                | VK_ACCESS_HOST_WRITE_BIT
                | VK_ACCESS_MEMORY_WRITE_BIT)
            != 0
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrackedResource {
    pub is_image: bool,
    pub vk_buffer: u64,
    pub vk_image: u64,
    pub use_subresource_tracking: bool,
    pub barrier_state: VkResourceBarrierState,
}

/// Begin-rendering attachment state the builder may fix up (depth/stencil
/// layout + load op) after group pre-barriers are known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttachmentState {
    pub image_layout: VkImageLayout,
    pub load_op: u32,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BeginRenderingState {
    pub depth_attachment: Option<AttachmentState>,
    pub stencil_attachment: Option<AttachmentState>,
    /// Set when a suspended scope is reconfigured for restart (load ops).
    pub reconfigured_for_restart: bool,
}

#[derive(Clone, Debug, Default)]
pub struct VkRenderGraphNode {
    pub node_type: VkNodeType,
    pub links_buffers: IndexRange,
    pub links_images: IndexRange,
    pub reset_layout_to_undefined: bool,
    pub begin_rendering: BeginRenderingState,
}
impl VkRenderGraphNode {
    pub fn pipeline_stage_get(&self) -> u32 { self.node_type.pipeline_stage() }
}

#[derive(Clone, Debug, Default)]
pub struct DebugGroupInfo {
    pub name: String,
    pub color: [f32; 4],
}

/// Graph view the builder mutates: nodes, links, tracked resources, debug
/// group assignment.
#[derive(Clone, Debug, Default)]
pub struct VkRenderGraph {
    pub nodes: Vec<VkRenderGraphNode>,
    pub buffer_links: Vec<BufferLink>,
    pub image_links: Vec<ImageLink>,
    pub resources: Vec<TrackedResource>,
    pub use_dynamic_rendering_local_read: bool,
    pub debug_gpu: bool,
    pub debug_groups: Vec<DebugGroupInfo>,
    pub debug_used_groups: Vec<Vec<i64>>,
    pub debug_node_group_map: Vec<i64>,
}
impl VkRenderGraph {
    pub fn linked_buffers(&self, node_handle: NodeHandle) -> Vec<BufferLink> {
        let node = &self.nodes[node_handle as usize];
        self.buffer_links[node.links_buffers.as_range()].to_vec()
    }
    pub fn linked_images(&self, node_handle: NodeHandle) -> Vec<ImageLink> {
        let node = &self.nodes[node_handle as usize];
        self.image_links[node.links_images.as_range()].to_vec()
    }
}

/// Image bound as one layer of a layered attachment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayeredImageBinding {
    pub vk_image: u64,
    pub vk_image_layout: VkImageLayout,
    pub layer: u32,
    pub layer_count: u32,
}

/// Which image links barrier extraction processes. With local read,
/// attachment synchronization must be recorded inside the scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageLinkFilter {
    All,
    OutsideRendering,
    WithinRendering,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkBufferMemoryBarrier {
    pub src_access_mask: u32,
    pub dst_access_mask: u32,
    pub src_queue_family_index: u32,
    pub dst_queue_family_index: u32,
    pub buffer: u64,
    pub offset: u64,
    pub size: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VkImageMemoryBarrier {
    pub src_access_mask: u32,
    pub dst_access_mask: u32,
    pub old_layout: VkImageLayout,
    pub new_layout: VkImageLayout,
    pub src_queue_family_index: u32,
    pub dst_queue_family_index: u32,
    pub image: u64,
    pub aspect_mask: u32,
    pub subimage: VkSubImageRange,
}

/// Command sink: barriers plus node commands plus debug labels.
pub trait CommandBuffer {
    fn pipeline_barrier(
        &mut self,
        src_stage_mask: u32,
        dst_stage_mask: u32,
        dependency_flags: u32,
        buffer_barriers: &[VkBufferMemoryBarrier],
        image_barriers: &[VkImageMemoryBarrier],
    );
    fn record_node(&mut self, render_graph: &VkRenderGraph, node_handle: NodeHandle);
    fn end_rendering(&mut self);
    fn begin_debug_utils_label(&mut self, name: &str, color: [f32; 4]);
    fn end_debug_utils_label(&mut self);
}

/// Stages allowed in a barrier recorded inside a rendering scope.
pub const FRAMEBUFFER_SPACE_STAGE_MASK: u32 = VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT
    | VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT
    | VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT
    | VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT;

/// Expand ALL_COMMANDS / ALL_GRAPHICS into the individual stages they
/// cover (they are single bits, so masking against them does not work).
pub fn expand_pipeline_stages(stages: u32) -> u32 {
    let mut result = stages;
    if stages & VK_PIPELINE_STAGE_ALL_COMMANDS_BIT != 0 {
        result |= VK_PIPELINE_STAGE_ALL_GRAPHICS_BIT
            | VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT
            | VK_PIPELINE_STAGE_TRANSFER_BIT;
    }
    if result & VK_PIPELINE_STAGE_ALL_GRAPHICS_BIT != 0 {
        result |= VK_PIPELINE_STAGE_VERTEX_INPUT_BIT
            | VK_PIPELINE_STAGE_VERTEX_SHADER_BIT
            | VK_PIPELINE_STAGE_TESSELLATION_CONTROL_SHADER_BIT
            | VK_PIPELINE_STAGE_TESSELLATION_EVALUATION_SHADER_BIT
            | VK_PIPELINE_STAGE_GEOMETRY_SHADER_BIT
            | VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT
            | VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT
            | VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT
            | VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT;
    }
    result
}

fn image_link_within_rendering(link: &ImageLink) -> bool {
    link.vk_image_layout == VkImageLayout::RenderingLocalReadKhr
}

fn image_link_filter_matches(link: &ImageLink, filter: ImageLinkFilter) -> bool {
    match filter {
        ImageLinkFilter::All => true,
        ImageLinkFilter::OutsideRendering => !image_link_within_rendering(link),
        ImageLinkFilter::WithinRendering => image_link_within_rendering(link),
    }
}

/// Layout an attachment returns to when it stops being an attachment.
pub fn to_default_image_layout(aspect: u32, use_local_read: bool) -> VkImageLayout {
    if aspect & VK_IMAGE_ASPECT_DEPTH_BIT != 0 {
        if aspect & VK_IMAGE_ASPECT_STENCIL_BIT != 0 {
            return VkImageLayout::DepthStencilAttachmentOptimal;
        }
        return VkImageLayout::DepthAttachmentOptimal;
    }
    if aspect & VK_IMAGE_ASPECT_STENCIL_BIT != 0 {
        return VkImageLayout::StencilAttachmentOptimal;
    }
    if use_local_read {
        VkImageLayout::RenderingLocalReadKhr
    } else {
        VkImageLayout::ColorAttachmentOptimal
    }
}

fn subimage_ranges_overlap(a: &VkSubImageRange, b: &VkSubImageRange) -> bool {
    // Remaining-counts are u32::MAX, so widened ends exceed any real range.
    let a_layer_end = a.layer_base as u64 + a.layer_count as u64;
    let b_layer_end = b.layer_base as u64 + b.layer_count as u64;
    let a_mip_end = a.mipmap_level as u64 + a.mipmap_count as u64;
    let b_mip_end = b.mipmap_level as u64 + b.mipmap_count as u64;
    (a.layer_base as u64) < b_layer_end
        && (b.layer_base as u64) < a_layer_end
        && (a.mipmap_level as u64) < b_mip_end
        && (b.mipmap_level as u64) < a_mip_end
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Barrier {
    pub buffer_memory_barriers: IndexRange,
    pub image_memory_barriers: IndexRange,
    pub src_stage_mask: u32,
    pub dst_stage_mask: u32,
}
impl Barrier {
    pub fn is_empty(&self) -> bool {
        self.buffer_memory_barriers.is_empty() && self.image_memory_barriers.is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrackedAttachment {
    pub vk_image: u64,
    pub vk_image_layout: VkImageLayout,
    pub vk_image_aspect: u32,
    pub subimage: VkSubImageRange,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubImageChange {
    pub vk_image: u64,
    pub vk_image_layout: VkImageLayout,
    pub vk_image_aspect: u32,
    pub subimage: VkSubImageRange,
}

/// Sub-resource layout tracking for one rendering scope: attachments may
/// have per-layer layouts that must revert when the scope suspends/ends.
#[derive(Clone, Debug, Default)]
pub struct ImageTracker {
    pub tracked_attachments: Vec<TrackedAttachment>,
    /// Layout of each tracked image after the begin node's barriers.
    pub base_layouts: std::collections::HashMap<u64, VkImageLayout>,
    pub changes: Vec<SubImageChange>,
}
impl ImageTracker {
    pub fn contains(&self, vk_image: u64) -> bool {
        self.tracked_attachments.iter().any(|a| a.vk_image == vk_image)
    }
    pub fn current_layout(&self, vk_image: u64, subimage: &VkSubImageRange) -> VkImageLayout {
        for attachment in &self.tracked_attachments {
            if attachment.vk_image == vk_image
                && subimage_ranges_overlap(&attachment.subimage, subimage)
            {
                return attachment.vk_image_layout;
            }
        }
        debug_assert!(self.base_layouts.contains_key(&vk_image));
        self.base_layouts[&vk_image]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DebugGroups {
    pub active_debug_group_id: i64,
    pub debug_level: i32,
}
impl Default for DebugGroups {
    fn default() -> Self { Self { active_debug_group_id: -1, debug_level: 0 } }
}

/// Builds execution groups + barriers, then records commands group by group.
#[derive(Clone, Debug, Default)]
pub struct VkCommandBuilder {
    vk_buffer_memory_barriers: Vec<VkBufferMemoryBarrier>,
    vk_image_memory_barriers: Vec<VkImageMemoryBarrier>,
    group_nodes: Vec<IndexRange>,
    group_pre_barriers: Vec<IndexRange>,
    group_post_barriers: Vec<IndexRange>,
    barrier_list: Vec<Barrier>,
    within_rendering_barrier_list: Vec<Barrier>,
    node_pre_barriers: Vec<IndexRange>,
    use_dynamic_rendering_local_read: bool,
}

impl VkCommandBuilder {
    /// Group + extract barriers. Call while resources are locked.
    pub fn build_nodes(&mut self, render_graph: &mut VkRenderGraph, node_handles: &[NodeHandle]) {
        self.groups_init(render_graph, node_handles);
        self.groups_extract_barriers(render_graph, node_handles);
    }

    /// Record commands; `build_nodes` must have run with the same handles.
    pub fn record_commands(
        &mut self,
        render_graph: &mut VkRenderGraph,
        command_buffer: &mut dyn CommandBuffer,
        node_handles: &[NodeHandle],
    ) {
        self.groups_build_commands(render_graph, command_buffer, node_handles);
    }

    /// Rendering nodes group together (a scope and its draws); every
    /// data/compute node is its own group.
    fn groups_init(&mut self, render_graph: &VkRenderGraph, node_handles: &[NodeHandle]) {
        self.group_nodes.clear();
        let mut offset = 0usize;
        while offset < node_handles.len() {
            let mut group_size = 1usize;
            let first = &render_graph.nodes[node_handles[offset] as usize];
            while first.node_type.is_rendering() && group_size < node_handles.len() - offset {
                let next = &render_graph.nodes[node_handles[offset + group_size] as usize];
                if !next.node_type.is_rendering()
                    || next.node_type == VkNodeType::BeginRendering
                {
                    break;
                }
                group_size += 1;
            }
            self.group_nodes
                .push(IndexRange::from_begin_size(offset as i64, group_size as i64));
            offset += group_size;
        }
    }

    fn sync_tracker_base_layouts(
        &self,
        render_graph: &mut VkRenderGraph,
        rendering_scope: NodeHandle,
        image_tracker: &ImageTracker,
    ) {
        for link in render_graph.linked_images(rendering_scope) {
            let resource = &mut render_graph.resources[link.resource.handle as usize];
            if resource.use_subresource_tracking {
                let base = image_tracker.base_layouts[&resource.vk_image];
                resource.barrier_state.image_layout = if base == VkImageLayout::Undefined {
                    to_default_image_layout(
                        link.vk_image_aspect,
                        self.use_dynamic_rendering_local_read,
                    )
                } else {
                    base
                };
            }
        }
    }

    fn groups_extract_barriers(
        &mut self,
        render_graph: &mut VkRenderGraph,
        node_handles: &[NodeHandle],
    ) {
        self.barrier_list.clear();
        self.within_rendering_barrier_list.clear();
        self.node_pre_barriers = vec![IndexRange::default(); node_handles.len()];
        self.vk_buffer_memory_barriers.clear();
        self.vk_image_memory_barriers.clear();
        self.use_dynamic_rendering_local_read = render_graph.use_dynamic_rendering_local_read;

        let mut image_tracker = ImageTracker::default();
        self.group_pre_barriers.clear();
        self.group_post_barriers.clear();
        let mut post_barriers: Vec<Barrier> = Vec::new();
        let mut rendering_scope: NodeHandle = 0;
        let mut rendering_active = false;

        for group_index in 0..self.group_nodes.len() {
            let group_pre_start = self.barrier_list.len() as i64;
            let node_group = self.group_nodes[group_index];
            for group_node_index in node_group.as_range() {
                let node_handle = node_handles[group_node_index];
                let node_type = render_graph.nodes[node_handle as usize].node_type;
                let pipeline_stage = node_type.pipeline_stage();
                let mut barrier = Barrier::default();
                let mut within_barrier = Barrier::default();
                self.build_pipeline_barriers(
                    render_graph,
                    node_handle,
                    pipeline_stage,
                    &mut image_tracker,
                    rendering_active,
                    &mut barrier,
                    &mut within_barrier,
                );
                if !barrier.is_empty() {
                    self.barrier_list.push(barrier);
                }
                if !within_barrier.is_empty() {
                    let index = self.within_rendering_barrier_list.len() as i64;
                    self.within_rendering_barrier_list.push(within_barrier);
                    self.node_pre_barriers[group_node_index] = IndexRange::from_begin_end(
                        index,
                        self.within_rendering_barrier_list.len() as i64,
                    );
                }

                if node_type == VkNodeType::Synchronization
                    && render_graph.nodes[node_handle as usize].reset_layout_to_undefined
                {
                    // Aliased image memory can be reused: forget its layout.
                    for link in render_graph.linked_images(node_handle) {
                        render_graph.resources[link.resource.handle as usize]
                            .barrier_state
                            .image_layout = VkImageLayout::Undefined;
                    }
                } else if node_type == VkNodeType::BeginRendering {
                    debug_assert!(!rendering_active);
                    rendering_scope = node_handle;
                    rendering_active = true;
                    self.image_tracker_prepare(render_graph, node_handle, &mut image_tracker);
                    self.image_tracker_begin(render_graph, node_handle, &mut image_tracker);
                } else if node_type == VkNodeType::EndRendering {
                    debug_assert!(rendering_active);
                    let end_scope = rendering_scope;
                    rendering_scope = 0;
                    rendering_active = false;
                    // The store op writes attachments implicitly; propagate
                    // that so the next scope synchronizes against it.
                    for link in render_graph.linked_images(end_scope) {
                        let state = &mut render_graph.resources[link.resource.handle as usize]
                            .barrier_state;
                        if link.vk_access_flags & VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT != 0 {
                            state.vk_access |= VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
                        }
                        if link.vk_access_flags
                            & VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT
                            != 0
                        {
                            state.vk_access |= VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;
                        }
                    }
                    let mut barrier = Barrier::default();
                    self.image_tracker_end(&mut image_tracker, &mut barrier);
                    if !barrier.is_empty() {
                        post_barriers.push(barrier);
                    }
                    self.sync_tracker_base_layouts(render_graph, end_scope, &image_tracker);
                } else if rendering_active && !node_type.is_within_rendering() {
                    // Suspend the scope for transfer/dispatch work.
                    rendering_active = false;
                    let mut barrier = Barrier::default();
                    self.image_tracker_suspend(&image_tracker, &mut barrier);
                    if !barrier.is_empty() {
                        post_barriers.push(barrier);
                    }
                    self.sync_tracker_base_layouts(render_graph, rendering_scope, &image_tracker);
                } else if !rendering_active && node_type.is_within_rendering() {
                    // Resume: re-barrier the begin node, then restore layers.
                    let stage = render_graph.nodes[rendering_scope as usize].pipeline_stage_get();
                    let mut barrier = Barrier::default();
                    let mut within_barrier = Barrier::default();
                    self.build_pipeline_barriers(
                        render_graph,
                        rendering_scope,
                        stage,
                        &mut image_tracker,
                        false,
                        &mut barrier,
                        &mut within_barrier,
                    );
                    if !barrier.is_empty() {
                        self.barrier_list.push(barrier);
                    }
                    let mut barrier = Barrier::default();
                    self.image_tracker_resume(&image_tracker, &mut barrier);
                    if !barrier.is_empty() {
                        self.barrier_list.push(barrier);
                    }
                    rendering_active = true;
                }
            }
            if rendering_active {
                // Next group is transfer/dispatch: suspend at group end.
                let mut barrier = Barrier::default();
                self.image_tracker_suspend(&image_tracker, &mut barrier);
                if !barrier.is_empty() {
                    post_barriers.push(barrier);
                }
                self.sync_tracker_base_layouts(render_graph, rendering_scope, &image_tracker);
                rendering_active = false;
            }

            self.fixup_depth_stencil_layout(render_graph, node_handles, node_group);

            let barrier_list_size = self.barrier_list.len() as i64;
            self.group_pre_barriers
                .push(IndexRange::from_begin_end(group_pre_start, barrier_list_size));
            self.barrier_list.extend(post_barriers.drain(..));
            self.group_post_barriers.push(IndexRange::from_begin_end(
                barrier_list_size,
                self.barrier_list.len() as i64,
            ));
        }
        debug_assert_eq!(self.group_pre_barriers.len(), self.group_nodes.len());
        debug_assert_eq!(self.group_post_barriers.len(), self.group_nodes.len());
    }

    /// If pre-barriers left a depth/stencil attachment in a non-optimal
    /// layout, point the rendering info at the real layout and, for
    /// LOAD_OP_LOAD, add an acquire barrier for visibility.
    fn fixup_depth_stencil_layout(
        &mut self,
        render_graph: &mut VkRenderGraph,
        node_handles: &[NodeHandle],
        node_group: IndexRange,
    ) {
        let first_handle = node_handles[node_group.first() as usize];
        if render_graph.nodes[first_handle as usize].node_type != VkNodeType::BeginRendering {
            return;
        }
        for link in render_graph.linked_images(first_handle) {
            if link.vk_image_aspect & (VK_IMAGE_ASPECT_DEPTH_BIT | VK_IMAGE_ASPECT_STENCIL_BIT)
                == 0
            {
                continue;
            }
            let resource = render_graph.resources[link.resource.handle as usize];
            let gpu_layout = resource.barrier_state.image_layout;
            let optimal = to_default_image_layout(
                link.vk_image_aspect,
                self.use_dynamic_rendering_local_read,
            );
            if gpu_layout == optimal {
                continue;
            }
            let begin = &mut render_graph.nodes[first_handle as usize].begin_rendering;
            if link.vk_image_aspect & VK_IMAGE_ASPECT_DEPTH_BIT != 0 {
                if let Some(depth) = &mut begin.depth_attachment {
                    depth.image_layout = gpu_layout;
                }
            }
            if link.vk_image_aspect & VK_IMAGE_ASPECT_STENCIL_BIT != 0 {
                if let Some(stencil) = &mut begin.stencil_attachment {
                    stencil.image_layout = gpu_layout;
                }
            }
            let begin = &render_graph.nodes[first_handle as usize].begin_rendering;
            let depth_load = link.vk_image_aspect & VK_IMAGE_ASPECT_DEPTH_BIT != 0
                && begin
                    .depth_attachment
                    .map(|a| a.load_op == VK_ATTACHMENT_LOAD_OP_LOAD)
                    .unwrap_or(false);
            let stencil_load = link.vk_image_aspect & VK_IMAGE_ASPECT_STENCIL_BIT != 0
                && begin
                    .stencil_attachment
                    .map(|a| a.load_op == VK_ATTACHMENT_LOAD_OP_LOAD)
                    .unwrap_or(false);
            if !depth_load && !stencil_load {
                continue;
            }
            let mut barrier = Barrier::default();
            self.reset_barriers(&mut barrier);
            barrier.src_stage_mask = VK_PIPELINE_STAGE_ALL_COMMANDS_BIT;
            barrier.dst_stage_mask = VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT;
            barrier.image_memory_barriers =
                IndexRange::from_begin_size(self.vk_image_memory_barriers.len() as i64, 0);
            self.add_image_barrier(
                resource.vk_image,
                &mut barrier,
                VK_ACCESS_MEMORY_WRITE_BIT,
                VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT,
                gpu_layout,
                gpu_layout,
                link.vk_image_aspect,
                &link.subimage,
            );
            barrier.image_memory_barriers = barrier
                .image_memory_barriers
                .with_new_end(self.vk_image_memory_barriers.len() as i64);
            self.barrier_list.push(barrier);
        }
    }

    fn groups_build_commands(
        &mut self,
        render_graph: &mut VkRenderGraph,
        command_buffer: &mut dyn CommandBuffer,
        node_handles: &[NodeHandle],
    ) {
        let mut debug_groups = DebugGroups::default();
        let mut rendering_scope: NodeHandle = 0;
        let mut rendering_active = false;

        for group_index in 0..self.group_nodes.len() {
            for barrier_index in self.group_pre_barriers[group_index].as_range() {
                debug_assert!(!rendering_active, "pre barriers run outside a scope");
                let barrier = self.barrier_list[barrier_index];
                self.send_pipeline_barriers(command_buffer, &barrier);
            }
            for group_node_index in self.group_nodes[group_index].as_range() {
                let node_handle = node_handles[group_node_index];
                let node_type = render_graph.nodes[node_handle as usize].node_type;
                if render_graph.debug_gpu {
                    self.activate_debug_group(
                        render_graph,
                        command_buffer,
                        &mut debug_groups,
                        node_handle,
                    );
                }
                if node_type == VkNodeType::BeginRendering {
                    rendering_scope = node_handle;
                    rendering_active = true;
                } else if node_type == VkNodeType::EndRendering {
                    rendering_active = false;
                } else if node_type.is_within_rendering() && !rendering_active {
                    // Restart the suspended scope (load ops reconfigured).
                    render_graph.nodes[rendering_scope as usize]
                        .begin_rendering
                        .reconfigured_for_restart = true;
                    command_buffer.record_node(render_graph, rendering_scope);
                    rendering_active = true;
                }
                for barrier_index in self.node_pre_barriers[group_node_index].as_range() {
                    let barrier = self.within_rendering_barrier_list[barrier_index];
                    self.send_pipeline_barriers(command_buffer, &barrier);
                }
                command_buffer.record_node(render_graph, node_handle);
            }
            if rendering_active {
                rendering_active = false;
                command_buffer.end_rendering();
            }
            for barrier_index in self.group_post_barriers[group_index].as_range() {
                debug_assert!(!rendering_active, "post barriers run outside a scope");
                let barrier = self.barrier_list[barrier_index];
                self.send_pipeline_barriers(command_buffer, &barrier);
            }
        }
        self.finish_debug_groups(command_buffer, &mut debug_groups);
    }

    /// Walk the debug-label stack from the active group to the node's
    /// group (common prefix stays open), so reordered nodes still nest
    /// under the right labels.
    fn activate_debug_group(
        &self,
        render_graph: &VkRenderGraph,
        command_buffer: &mut dyn CommandBuffer,
        debug_groups: &mut DebugGroups,
        node_handle: NodeHandle,
    ) {
        let debug_group = render_graph.debug_node_group_map[node_handle as usize];
        if debug_group == debug_groups.active_debug_group_id {
            return;
        }
        let mut num_ends = 0i32;
        let mut num_begins = 0i32;
        if debug_group == -1 {
            num_ends = debug_groups.debug_level;
        } else {
            let to_group = &render_graph.debug_used_groups[debug_group as usize];
            if debug_groups.active_debug_group_id != -1 {
                let from_group =
                    &render_graph.debug_used_groups[debug_groups.active_debug_group_id as usize];
                num_ends = (from_group.len() as i32 - to_group.len() as i32).max(0);
                let num_checks = from_group.len().min(to_group.len());
                for index in 0..num_checks {
                    if from_group[index] != to_group[index] {
                        num_ends += (num_checks - index) as i32;
                        break;
                    }
                }
            }
            num_begins = to_group.len() as i32 - (debug_groups.debug_level - num_ends);
        }
        for _ in 0..num_ends {
            command_buffer.end_debug_utils_label();
        }
        debug_groups.debug_level -= num_ends;
        if num_begins > 0 {
            let to_group = render_graph.debug_used_groups[debug_group as usize].clone();
            for index in debug_groups.debug_level..debug_groups.debug_level + num_begins {
                let group = &render_graph.debug_groups[to_group[index as usize] as usize];
                command_buffer.begin_debug_utils_label(&group.name, group.color);
            }
        }
        debug_groups.debug_level += num_begins;
        debug_groups.active_debug_group_id = debug_group;
    }

    fn finish_debug_groups(
        &self,
        command_buffer: &mut dyn CommandBuffer,
        debug_groups: &mut DebugGroups,
    ) {
        for _ in 0..debug_groups.debug_level {
            command_buffer.end_debug_utils_label();
        }
        debug_groups.debug_level = 0;
    }

    fn build_pipeline_barriers(
        &mut self,
        render_graph: &mut VkRenderGraph,
        node_handle: NodeHandle,
        pipeline_stage: u32,
        image_tracker: &mut ImageTracker,
        rendering_active: bool,
        barrier: &mut Barrier,
        within_rendering_barrier: &mut Barrier,
    ) {
        self.reset_barriers(barrier);
        self.reset_barriers(within_rendering_barrier);
        self.add_image_barriers(
            render_graph,
            node_handle,
            pipeline_stage,
            image_tracker,
            rendering_active,
            barrier,
            within_rendering_barrier,
        );
        self.add_buffer_barriers(render_graph, node_handle, pipeline_stage, barrier);
    }

    fn reset_barriers(&self, barrier: &mut Barrier) {
        barrier.dst_stage_mask = VK_PIPELINE_STAGE_NONE;
        barrier.src_stage_mask = VK_PIPELINE_STAGE_NONE;
    }

    fn send_pipeline_barriers(&self, command_buffer: &mut dyn CommandBuffer, barrier: &Barrier) {
        if barrier.is_empty() {
            return;
        }
        // NONE is not a legal src stage without synchronization2.
        let src_stage_mask = if barrier.src_stage_mask == VK_PIPELINE_STAGE_NONE {
            VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT
        } else {
            barrier.src_stage_mask
        };
        command_buffer.pipeline_barrier(
            src_stage_mask,
            barrier.dst_stage_mask,
            VK_DEPENDENCY_BY_REGION_BIT,
            &self.vk_buffer_memory_barriers[barrier.buffer_memory_barriers.as_range()],
            &self.vk_image_memory_barriers[barrier.image_memory_barriers.as_range()],
        );
    }

    fn add_buffer_barriers(
        &mut self,
        render_graph: &mut VkRenderGraph,
        node_handle: NodeHandle,
        node_stages: u32,
        barrier: &mut Barrier,
    ) {
        barrier.buffer_memory_barriers =
            IndexRange::from_begin_size(self.vk_buffer_memory_barriers.len() as i64, 0);
        self.add_buffer_read_barriers(render_graph, node_handle, node_stages, barrier);
        self.add_buffer_write_barriers(render_graph, node_handle, node_stages, barrier);
        barrier.buffer_memory_barriers = barrier
            .buffer_memory_barriers
            .with_new_end(self.vk_buffer_memory_barriers.len() as i64);
    }

    fn add_buffer_read_barriers(
        &mut self,
        render_graph: &mut VkRenderGraph,
        node_handle: NodeHandle,
        node_stages: u32,
        barrier: &mut Barrier,
    ) {
        for link in render_graph.linked_buffers(node_handle) {
            if link.has_write_access() {
                continue;
            }
            let resource = &mut render_graph.resources[link.resource.handle as usize];
            let state = &mut resource.barrier_state;
            let is_first_read = state.is_new_stamp();
            if !is_first_read
                && state.vk_access & link.vk_access_flags == link.vk_access_flags
                && state.vk_pipeline_stages & node_stages == node_stages
            {
                continue; // already covered by an earlier barrier
            }
            let wait_access = state.vk_access;
            barrier.src_stage_mask |= state.vk_pipeline_stages;
            barrier.dst_stage_mask |= node_stages;
            if is_first_read {
                state.vk_access = link.vk_access_flags;
                state.vk_pipeline_stages = node_stages;
            } else {
                state.vk_access |= link.vk_access_flags;
                state.vk_pipeline_stages |= node_stages;
            }
            let vk_buffer = resource.vk_buffer;
            if wait_access != VK_ACCESS_NONE {
                self.add_buffer_barrier(vk_buffer, barrier, wait_access, link.vk_access_flags);
            }
        }
    }

    fn add_buffer_write_barriers(
        &mut self,
        render_graph: &mut VkRenderGraph,
        node_handle: NodeHandle,
        node_stages: u32,
        barrier: &mut Barrier,
    ) {
        // First write link per resource replaces prior state; further write
        // links of this node on it accumulate.
        let mut node_write_resources: Vec<ResourceHandle> = Vec::new();
        for link in render_graph.linked_buffers(node_handle) {
            if !link.has_write_access() {
                continue;
            }
            let resource = &mut render_graph.resources[link.resource.handle as usize];
            let state = &mut resource.barrier_state;
            let wait_access = state.vk_access;
            let wait_stages = state.vk_pipeline_stages;
            if !node_write_resources.contains(&link.resource.handle) {
                node_write_resources.push(link.resource.handle);
                state.vk_access = link.vk_access_flags;
                state.vk_pipeline_stages = node_stages;
            } else {
                state.vk_access |= link.vk_access_flags;
                state.vk_pipeline_stages |= node_stages;
            }
            barrier.src_stage_mask |= wait_stages;
            barrier.dst_stage_mask |= node_stages;
            let vk_buffer = resource.vk_buffer;
            if wait_access != VK_ACCESS_NONE {
                self.add_buffer_barrier(vk_buffer, barrier, wait_access, link.vk_access_flags);
            }
        }
    }

    fn add_buffer_barrier(
        &mut self,
        vk_buffer: u64,
        barrier: &mut Barrier,
        src_access_mask: u32,
        dst_access_mask: u32,
    ) {
        for existing in self
            .vk_buffer_memory_barriers
            .iter_mut()
            .skip(barrier.buffer_memory_barriers.start as usize)
        {
            if existing.buffer == vk_buffer {
                // Node reads and writes internally: widen the dst mask.
                if existing.dst_access_mask & src_access_mask == src_access_mask {
                    existing.dst_access_mask |= dst_access_mask;
                    return;
                }
                if existing.dst_access_mask & dst_access_mask == dst_access_mask
                    && existing.src_access_mask & src_access_mask == src_access_mask
                {
                    return;
                }
            }
        }
        self.vk_buffer_memory_barriers.push(VkBufferMemoryBarrier {
            src_access_mask,
            dst_access_mask,
            src_queue_family_index: VK_QUEUE_FAMILY_IGNORED,
            dst_queue_family_index: VK_QUEUE_FAMILY_IGNORED,
            buffer: vk_buffer,
            offset: 0,
            size: VK_WHOLE_SIZE,
        });
    }

    fn add_image_barriers(
        &mut self,
        render_graph: &mut VkRenderGraph,
        node_handle: NodeHandle,
        node_stages: u32,
        image_tracker: &mut ImageTracker,
        rendering_active: bool,
        barrier: &mut Barrier,
        within_rendering_barrier: &mut Barrier,
    ) {
        let outside_filter = if rendering_active {
            ImageLinkFilter::OutsideRendering
        } else {
            ImageLinkFilter::All
        };
        barrier.image_memory_barriers =
            IndexRange::from_begin_size(self.vk_image_memory_barriers.len() as i64, 0);
        self.add_image_read_barriers(
            render_graph, node_handle, node_stages, image_tracker, outside_filter, barrier,
        );
        self.add_image_write_barriers(
            render_graph, node_handle, node_stages, image_tracker, outside_filter, barrier,
        );
        barrier.image_memory_barriers = barrier
            .image_memory_barriers
            .with_new_end(self.vk_image_memory_barriers.len() as i64);
        if !rendering_active {
            return;
        }
        within_rendering_barrier.image_memory_barriers =
            IndexRange::from_begin_size(self.vk_image_memory_barriers.len() as i64, 0);
        self.add_image_read_barriers(
            render_graph,
            node_handle,
            node_stages,
            image_tracker,
            ImageLinkFilter::WithinRendering,
            within_rendering_barrier,
        );
        self.add_image_write_barriers(
            render_graph,
            node_handle,
            node_stages,
            image_tracker,
            ImageLinkFilter::WithinRendering,
            within_rendering_barrier,
        );
        within_rendering_barrier.image_memory_barriers = within_rendering_barrier
            .image_memory_barriers
            .with_new_end(self.vk_image_memory_barriers.len() as i64);
        // In-scope barriers may only use framebuffer-space stages.
        within_rendering_barrier.src_stage_mask =
            expand_pipeline_stages(within_rendering_barrier.src_stage_mask)
                & FRAMEBUFFER_SPACE_STAGE_MASK;
        within_rendering_barrier.dst_stage_mask =
            expand_pipeline_stages(within_rendering_barrier.dst_stage_mask)
                & FRAMEBUFFER_SPACE_STAGE_MASK;
        debug_assert!(
            within_rendering_barrier.image_memory_barriers.is_empty()
                || (within_rendering_barrier.src_stage_mask != VK_PIPELINE_STAGE_NONE
                    && within_rendering_barrier.dst_stage_mask != VK_PIPELINE_STAGE_NONE),
            "attachments are accessed by framebuffer-space stages"
        );
    }

    fn add_image_read_barriers(
        &mut self,
        render_graph: &mut VkRenderGraph,
        node_handle: NodeHandle,
        node_stages: u32,
        image_tracker: &mut ImageTracker,
        link_filter: ImageLinkFilter,
        barrier: &mut Barrier,
    ) {
        for link in render_graph.linked_images(node_handle) {
            if link.has_write_access() || !image_link_filter_matches(&link, link_filter) {
                continue;
            }
            let resource = &mut render_graph.resources[link.resource.handle as usize];
            let vk_image = resource.vk_image;
            let state = &mut resource.barrier_state;
            let is_first_read = state.is_new_stamp();
            if !is_first_read
                && state.vk_access & link.vk_access_flags == link.vk_access_flags
                && state.vk_pipeline_stages & node_stages == node_stages
                && state.image_layout == link.vk_image_layout
            {
                continue;
            }
            if image_tracker.contains(vk_image) {
                // Layered attachment: tracker owns layout, but access sync
                // against the attachment write is still required.
                if state.image_layout != link.vk_image_layout {
                    self.image_tracker_update(
                        image_tracker,
                        vk_image,
                        &link.subimage,
                        link.vk_image_layout,
                        link.vk_image_aspect,
                        barrier,
                    );
                }
                let state = &mut render_graph.resources[link.resource.handle as usize]
                    .barrier_state;
                let mut wait_access = state.vk_access;
                let mut wait_stages = state.vk_pipeline_stages;
                if link.vk_image_aspect & VK_IMAGE_ASPECT_COLOR_BIT != 0 {
                    wait_access |= VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
                    wait_stages |= VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT;
                } else {
                    wait_access |= VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;
                    wait_stages |= VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT
                        | VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT;
                }
                barrier.src_stage_mask |= wait_stages;
                barrier.dst_stage_mask |= node_stages;
                if is_first_read {
                    state.vk_access = link.vk_access_flags;
                    state.vk_pipeline_stages = node_stages;
                } else {
                    state.vk_access |= link.vk_access_flags;
                    state.vk_pipeline_stages |= node_stages;
                }
                if wait_access != VK_ACCESS_NONE && wait_access & !link.vk_access_flags != 0 {
                    self.add_image_barrier(
                        vk_image,
                        barrier,
                        wait_access,
                        link.vk_access_flags,
                        link.vk_image_layout,
                        link.vk_image_layout,
                        link.vk_image_aspect,
                        &link.subimage,
                    );
                }
                continue;
            }
            let wait_access = state.vk_access;
            barrier.src_stage_mask |= state.vk_pipeline_stages;
            barrier.dst_stage_mask |= node_stages;
            if is_first_read {
                state.vk_access = link.vk_access_flags;
                state.vk_pipeline_stages = node_stages;
            } else {
                state.vk_access |= link.vk_access_flags;
                state.vk_pipeline_stages |= node_stages;
            }
            if wait_access != VK_ACCESS_NONE || link.vk_image_layout != state.image_layout {
                let old_layout = state.image_layout;
                self.add_image_barrier(
                    vk_image,
                    barrier,
                    wait_access,
                    link.vk_access_flags,
                    old_layout,
                    link.vk_image_layout,
                    link.vk_image_aspect,
                    &VkSubImageRange::default(),
                );
                render_graph.resources[link.resource.handle as usize]
                    .barrier_state
                    .image_layout = link.vk_image_layout;
            }
        }
    }

    fn add_image_write_barriers(
        &mut self,
        render_graph: &mut VkRenderGraph,
        node_handle: NodeHandle,
        node_stages: u32,
        image_tracker: &mut ImageTracker,
        link_filter: ImageLinkFilter,
        barrier: &mut Barrier,
    ) {
        let mut node_write_resources: Vec<ResourceHandle> = Vec::new();
        for link in render_graph.linked_images(node_handle) {
            if !link.has_write_access() || !image_link_filter_matches(&link, link_filter) {
                continue;
            }
            let resource = &mut render_graph.resources[link.resource.handle as usize];
            let vk_image = resource.vk_image;
            let state = &mut resource.barrier_state;
            let wait_access = state.vk_access;
            let wait_stages = state.vk_pipeline_stages;
            if !node_write_resources.contains(&link.resource.handle) {
                node_write_resources.push(link.resource.handle);
                state.vk_access = link.vk_access_flags;
                state.vk_pipeline_stages = node_stages;
            } else {
                state.vk_access |= link.vk_access_flags;
                state.vk_pipeline_stages |= node_stages;
            }
            if image_tracker.contains(vk_image) {
                if state.image_layout != link.vk_image_layout {
                    self.image_tracker_update(
                        image_tracker,
                        vk_image,
                        &link.subimage,
                        link.vk_image_layout,
                        link.vk_image_aspect,
                        barrier,
                    );
                }
                let state = &mut render_graph.resources[link.resource.handle as usize]
                    .barrier_state;
                if link.vk_image_aspect & VK_IMAGE_ASPECT_COLOR_BIT != 0 {
                    state.vk_access |= VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
                } else {
                    state.vk_access |= VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;
                }
                barrier.src_stage_mask |= wait_stages;
                barrier.dst_stage_mask |= node_stages;
                if wait_access != VK_ACCESS_NONE && wait_access & !link.vk_access_flags != 0 {
                    self.add_image_barrier(
                        vk_image,
                        barrier,
                        wait_access,
                        link.vk_access_flags,
                        link.vk_image_layout,
                        link.vk_image_layout,
                        link.vk_image_aspect,
                        &link.subimage,
                    );
                }
                continue;
            }
            barrier.src_stage_mask |= wait_stages;
            barrier.dst_stage_mask |= node_stages;
            let state = &render_graph.resources[link.resource.handle as usize].barrier_state;
            if wait_access != VK_ACCESS_NONE || link.vk_image_layout != state.image_layout {
                let old_layout = state.image_layout;
                self.add_image_barrier(
                    vk_image,
                    barrier,
                    wait_access,
                    link.vk_access_flags,
                    old_layout,
                    link.vk_image_layout,
                    link.vk_image_aspect,
                    &VkSubImageRange::default(),
                );
                render_graph.resources[link.resource.handle as usize]
                    .barrier_state
                    .image_layout = link.vk_image_layout;
            }
        }
    }

    fn add_image_barrier(
        &mut self,
        vk_image: u64,
        barrier: &mut Barrier,
        src_access_mask: u32,
        dst_access_mask: u32,
        old_layout: VkImageLayout,
        new_layout: VkImageLayout,
        aspect_mask: u32,
        subimage: &VkSubImageRange,
    ) {
        debug_assert_ne!(aspect_mask, 0);
        for existing in self
            .vk_image_memory_barriers
            .iter_mut()
            .skip(barrier.image_memory_barriers.start as usize)
        {
            // Merge only identical subresources, else a layer/mip
            // transition would be lost.
            if existing.image == vk_image
                && existing.aspect_mask == aspect_mask
                && existing.subimage == *subimage
            {
                if existing.dst_access_mask & src_access_mask == src_access_mask {
                    existing.dst_access_mask |= dst_access_mask;
                    existing.src_access_mask |= src_access_mask;
                    if old_layout == existing.new_layout {
                        existing.new_layout = new_layout;
                    }
                    return;
                }
                if existing.dst_access_mask & dst_access_mask == dst_access_mask
                    && existing.src_access_mask & src_access_mask == src_access_mask
                    && old_layout == new_layout
                {
                    return;
                }
            }
        }
        self.vk_image_memory_barriers.push(VkImageMemoryBarrier {
            src_access_mask,
            dst_access_mask,
            old_layout,
            new_layout,
            src_queue_family_index: VK_QUEUE_FAMILY_IGNORED,
            dst_queue_family_index: VK_QUEUE_FAMILY_IGNORED,
            image: vk_image,
            aspect_mask,
            subimage: *subimage,
        });
    }

    // --- Image tracker (sub-resource layouts within a scope) ---

    fn image_tracker_prepare(
        &self,
        render_graph: &VkRenderGraph,
        node_handle: NodeHandle,
        tracker: &mut ImageTracker,
    ) {
        debug_assert_eq!(
            render_graph.nodes[node_handle as usize].node_type,
            VkNodeType::BeginRendering
        );
        tracker.base_layouts.clear();
        for link in render_graph.linked_images(node_handle) {
            let resource = &render_graph.resources[link.resource.handle as usize];
            if resource.use_subresource_tracking
                && !tracker.base_layouts.contains_key(&resource.vk_image)
            {
                tracker
                    .base_layouts
                    .insert(resource.vk_image, resource.barrier_state.image_layout);
            }
        }
    }

    fn image_tracker_begin(
        &self,
        render_graph: &VkRenderGraph,
        node_handle: NodeHandle,
        tracker: &mut ImageTracker,
    ) {
        debug_assert_eq!(
            render_graph.nodes[node_handle as usize].node_type,
            VkNodeType::BeginRendering
        );
        tracker.tracked_attachments.clear();
        tracker.changes.clear();
        for link in render_graph.linked_images(node_handle) {
            let resource = &render_graph.resources[link.resource.handle as usize];
            if resource.use_subresource_tracking {
                tracker.tracked_attachments.push(TrackedAttachment {
                    vk_image: resource.vk_image,
                    vk_image_layout: link.vk_image_layout,
                    vk_image_aspect: link.vk_image_aspect,
                    subimage: link.subimage,
                });
            }
        }
    }

    fn image_tracker_update(
        &mut self,
        tracker: &mut ImageTracker,
        vk_image: u64,
        subimage: &VkSubImageRange,
        new_layout: VkImageLayout,
        aspect: u32,
        barrier: &mut Barrier,
    ) {
        for change in &tracker.changes {
            if change.vk_image == vk_image
                && subimage_ranges_overlap(&change.subimage, subimage)
            {
                debug_assert_eq!(
                    change.vk_image_layout, new_layout,
                    "one layout change per sub-resource per scope"
                );
                return; // already in the right layout (common for draws)
            }
        }
        let old_layout = tracker.current_layout(vk_image, subimage);
        tracker.changes.push(SubImageChange {
            vk_image,
            vk_image_layout: new_layout,
            vk_image_aspect: aspect,
            subimage: *subimage,
        });
        // Conservative worst-case stages.
        barrier.src_stage_mask = VK_PIPELINE_STAGE_ALL_COMMANDS_BIT;
        barrier.dst_stage_mask = VK_PIPELINE_STAGE_ALL_COMMANDS_BIT;
        let mut dst_access_mask = VK_ACCESS_SHADER_READ_BIT
            | VK_ACCESS_SHADER_WRITE_BIT
            | VK_ACCESS_TRANSFER_READ_BIT
            | VK_ACCESS_TRANSFER_WRITE_BIT;
        if aspect & VK_IMAGE_ASPECT_COLOR_BIT != 0 {
            dst_access_mask |=
                VK_ACCESS_COLOR_ATTACHMENT_READ_BIT | VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
        }
        if aspect & (VK_IMAGE_ASPECT_DEPTH_BIT | VK_IMAGE_ASPECT_STENCIL_BIT) != 0 {
            dst_access_mask |= VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT
                | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;
        }
        // Src mask is a placeholder; the real prior access merges in from
        // the read/write barrier logic.
        self.add_image_barrier(
            vk_image,
            barrier,
            VK_ACCESS_TRANSFER_WRITE_BIT,
            dst_access_mask,
            old_layout,
            new_layout,
            aspect,
            subimage,
        );
    }

    fn image_tracker_end(&mut self, tracker: &mut ImageTracker, barrier: &mut Barrier) {
        self.image_tracker_suspend(tracker, barrier);
        tracker.tracked_attachments.clear();
        tracker.changes.clear();
    }

    fn tracker_transition_barrier(
        &mut self,
        tracker: &ImageTracker,
        barrier: &mut Barrier,
        resume: bool,
    ) {
        if tracker.changes.is_empty() {
            return;
        }
        self.reset_barriers(barrier);
        barrier.src_stage_mask = VK_PIPELINE_STAGE_ALL_COMMANDS_BIT;
        barrier.dst_stage_mask = VK_PIPELINE_STAGE_ALL_COMMANDS_BIT;
        barrier.image_memory_barriers =
            IndexRange::from_begin_size(self.vk_image_memory_barriers.len() as i64, 0);
        let access = VK_ACCESS_SHADER_READ_BIT
            | VK_ACCESS_SHADER_WRITE_BIT
            | VK_ACCESS_COLOR_ATTACHMENT_READ_BIT
            | VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT
            | VK_ACCESS_TRANSFER_READ_BIT
            | VK_ACCESS_TRANSFER_WRITE_BIT;
        for change in &tracker.changes {
            let mut base = tracker.base_layouts[&change.vk_image];
            if base == VkImageLayout::Undefined {
                base = to_default_image_layout(
                    change.vk_image_aspect,
                    self.use_dynamic_rendering_local_read,
                );
            }
            let (old_layout, new_layout) = if resume {
                (base, change.vk_image_layout)
            } else {
                (change.vk_image_layout, base)
            };
            self.add_image_barrier(
                change.vk_image,
                barrier,
                access,
                access,
                old_layout,
                new_layout,
                change.vk_image_aspect,
                &change.subimage,
            );
            if !resume {
                barrier.image_memory_barriers = barrier
                    .image_memory_barriers
                    .with_new_end(self.vk_image_memory_barriers.len() as i64);
            }
        }
    }

    fn image_tracker_suspend(&mut self, tracker: &ImageTracker, barrier: &mut Barrier) {
        self.tracker_transition_barrier(tracker, barrier, false);
    }
    fn image_tracker_resume(&mut self, tracker: &ImageTracker, barrier: &mut Barrier) {
        self.tracker_transition_barrier(tracker, barrier, true);
    }

    pub fn to_string_barrier(&self, barrier: &Barrier) -> String {
        let mut out = format!(
            "src_stage_mask={}, dst_stage_mask={}\n",
            stage_flags_to_string(barrier.src_stage_mask),
            stage_flags_to_string(barrier.dst_stage_mask)
        );
        for b in &self.vk_buffer_memory_barriers[barrier.buffer_memory_barriers.as_range()] {
            out.push_str(&format!(
                "  - src_access_mask={}, dst_access_mask={}, vk_buffer={:#x}\n",
                access_flags_to_string(b.src_access_mask),
                access_flags_to_string(b.dst_access_mask),
                b.buffer
            ));
        }
        for b in &self.vk_image_memory_barriers[barrier.image_memory_barriers.as_range()] {
            out.push_str(&format!(
                "  - src_access_mask={}, dst_access_mask={}, vk_image={:#x}, old_layout={}, new_layout={}, subresource_range=aspect_mask={:#x}, base_mip_level={}, level_count={}, base_array_layer={}, layer_count={}\n",
                access_flags_to_string(b.src_access_mask),
                access_flags_to_string(b.dst_access_mask),
                b.image,
                b.old_layout.name(),
                b.new_layout.name(),
                b.aspect_mask,
                b.subimage.mipmap_level,
                b.subimage.mipmap_count,
                b.subimage.layer_base,
                b.subimage.layer_count
            ));
        }
        out
    }
}

pub fn access_flags_to_string(flags: u32) -> String {
    const NAMES: &[(u32, &str)] = &[
        (0x1, "VK_ACCESS_INDIRECT_COMMAND_READ_BIT"),
        (0x2, "VK_ACCESS_INDEX_READ_BIT"),
        (0x4, "VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT"),
        (0x8, "VK_ACCESS_UNIFORM_READ_BIT"),
        (0x10, "VK_ACCESS_INPUT_ATTACHMENT_READ_BIT"),
        (0x20, "VK_ACCESS_SHADER_READ_BIT"),
        (0x40, "VK_ACCESS_SHADER_WRITE_BIT"),
        (0x80, "VK_ACCESS_COLOR_ATTACHMENT_READ_BIT"),
        (0x100, "VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT"),
        (0x200, "VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT"),
        (0x400, "VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT"),
        (0x800, "VK_ACCESS_TRANSFER_READ_BIT"),
        (0x1000, "VK_ACCESS_TRANSFER_WRITE_BIT"),
        (0x2000, "VK_ACCESS_HOST_READ_BIT"),
        (0x4000, "VK_ACCESS_HOST_WRITE_BIT"),
        (0x8000, "VK_ACCESS_MEMORY_READ_BIT"),
        (0x10000, "VK_ACCESS_MEMORY_WRITE_BIT"),
    ];
    NAMES.iter().filter(|(bit, _)| flags & bit != 0).map(|(_, n)| *n).collect::<Vec<_>>().join(", ")
}

pub fn stage_flags_to_string(flags: u32) -> String {
    const NAMES: &[(u32, &str)] = &[
        (0x1, "VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT"),
        (0x2, "VK_PIPELINE_STAGE_DRAW_INDIRECT_BIT"),
        (0x4, "VK_PIPELINE_STAGE_VERTEX_INPUT_BIT"),
        (0x8, "VK_PIPELINE_STAGE_VERTEX_SHADER_BIT"),
        (0x10, "VK_PIPELINE_STAGE_TESSELLATION_CONTROL_SHADER_BIT"),
        (0x20, "VK_PIPELINE_STAGE_TESSELLATION_EVALUATION_SHADER_BIT"),
        (0x40, "VK_PIPELINE_STAGE_GEOMETRY_SHADER_BIT"),
        (0x80, "VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT"),
        (0x100, "VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT"),
        (0x200, "VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT"),
        (0x400, "VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT"),
        (0x800, "VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT"),
        (0x1000, "VK_PIPELINE_STAGE_TRANSFER_BIT"),
        (0x2000, "VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT"),
        (0x4000, "VK_PIPELINE_STAGE_HOST_BIT"),
        (0x8000, "VK_PIPELINE_STAGE_ALL_GRAPHICS_BIT"),
        (0x10000, "VK_PIPELINE_STAGE_ALL_COMMANDS_BIT"),
    ];
    NAMES.iter().filter(|(bit, _)| flags & bit != 0).map(|(_, n)| *n).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Log {
        entries: Vec<String>,
    }
    impl CommandBuffer for Log {
        fn pipeline_barrier(&mut self, src: u32, dst: u32, _dep: u32, buffers: &[VkBufferMemoryBarrier], images: &[VkImageMemoryBarrier]) {
            self.entries.push(format!(
                "pipeline_barrier(src={}, dst={}, buffers={}, images={})",
                stage_flags_to_string(src),
                stage_flags_to_string(dst),
                buffers.len(),
                images.len()
            ));
        }
        fn record_node(&mut self, graph: &VkRenderGraph, node_handle: NodeHandle) {
            self.entries.push(graph.nodes[node_handle as usize].node_type.name().to_string());
        }
        fn end_rendering(&mut self) {
            self.entries.push("END_RENDERING(suspend)".to_string());
        }
        fn begin_debug_utils_label(&mut self, name: &str, _color: [f32; 4]) {
            self.entries.push(format!("begin_label({name})"));
        }
        fn end_debug_utils_label(&mut self) {
            self.entries.push("end_label".to_string());
        }
    }

    fn node(node_type: VkNodeType) -> VkRenderGraphNode {
        VkRenderGraphNode { node_type, ..VkRenderGraphNode::default() }
    }

    #[test]
    fn expand_stages_and_default_layouts() {
        let expanded = expand_pipeline_stages(VK_PIPELINE_STAGE_ALL_COMMANDS_BIT);
        assert!(expanded & VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT != 0);
        assert!(expanded & VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT != 0);
        assert_eq!(to_default_image_layout(1, true), VkImageLayout::RenderingLocalReadKhr);
        assert_eq!(to_default_image_layout(1, false), VkImageLayout::ColorAttachmentOptimal);
        assert_eq!(to_default_image_layout(6, false), VkImageLayout::DepthStencilAttachmentOptimal);
        assert_eq!(to_default_image_layout(4, false), VkImageLayout::StencilAttachmentOptimal);
    }

    #[test]
    fn fill_then_readback_barrier() {
        let mut graph = VkRenderGraph::default();
        graph.resources.push(TrackedResource { is_image: false, vk_buffer: 1, ..TrackedResource::default() });
        let mut fill = node(VkNodeType::FillBuffer);
        fill.links_buffers = IndexRange::from_begin_size(0, 1);
        graph.buffer_links.push(BufferLink {
            resource: ResourceWithStamp { handle: 0, stamp: 0 },
            vk_access_flags: VK_ACCESS_TRANSFER_WRITE_BIT,
        });
        let mut readback = node(VkNodeType::SynchronizeReadback);
        readback.links_buffers = IndexRange::from_begin_size(1, 1);
        graph.buffer_links.push(BufferLink {
            resource: ResourceWithStamp { handle: 0, stamp: 1 },
            vk_access_flags: VK_ACCESS_HOST_READ_BIT,
        });
        graph.nodes = vec![fill, readback];
        let mut builder = VkCommandBuilder::default();
        builder.build_nodes(&mut graph, &[0, 1]);
        let mut log = Log::default();
        builder.record_commands(&mut graph, &mut log, &[0, 1]);
        assert_eq!(log.entries.len(), 3);
        assert_eq!(log.entries[0], "FILL_BUFFER");
        assert!(log.entries[1].contains("VK_PIPELINE_STAGE_TRANSFER_BIT"));
        assert!(log.entries[1].contains("VK_PIPELINE_STAGE_HOST_BIT"));
        assert_eq!(log.entries[2], "SYNCHRONIZE_READBACK");
    }

    #[test]
    fn begin_rendering_layout_barrier() {
        let mut graph = VkRenderGraph::default();
        graph.resources.push(TrackedResource { is_image: true, vk_image: 1, ..TrackedResource::default() });
        let mut begin = node(VkNodeType::BeginRendering);
        begin.links_images = IndexRange::from_begin_size(0, 1);
        graph.image_links.push(ImageLink {
            resource: ResourceWithStamp { handle: 0, stamp: 0 },
            vk_access_flags: VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT,
            vk_image_layout: VkImageLayout::ColorAttachmentOptimal,
            vk_image_aspect: VK_IMAGE_ASPECT_COLOR_BIT,
            subimage: VkSubImageRange::default(),
        });
        graph.nodes = vec![begin, node(VkNodeType::EndRendering)];
        let mut builder = VkCommandBuilder::default();
        builder.build_nodes(&mut graph, &[0, 1]);
        let mut log = Log::default();
        builder.record_commands(&mut graph, &mut log, &[0, 1]);
        assert!(log.entries[0].contains("TOP_OF_PIPE"));
        assert_eq!(log.entries[1], "BEGIN_RENDERING");
        assert_eq!(log.entries[2], "END_RENDERING");
    }
}
