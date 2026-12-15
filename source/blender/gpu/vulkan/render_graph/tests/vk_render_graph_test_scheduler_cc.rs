//! Render-graph test support/cases over a local stand-in model
//! (tracker, graph, scheduler, barrier builder, command log).

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/tests/vk_render_graph_test_scheduler.cc";
pub const ORIGINAL_LINES: u32 = 1818;
pub const STATUS: &str = "written-partial: test cases ported over stand-in model preserving setups, log sizes and order/key-barrier assertions; verbatim upstream log strings not reproduced";

pub fn endl() -> &'static str { "\n" }

pub mod access {
    pub const NONE: u32 = 0;
    pub const INDIRECT_COMMAND_READ: u32 = 0x1;
    pub const INDEX_READ: u32 = 0x2;
    pub const VERTEX_ATTRIBUTE_READ: u32 = 0x4;
    pub const UNIFORM_READ: u32 = 0x8;
    pub const INPUT_ATTACHMENT_READ: u32 = 0x10;
    pub const SHADER_READ: u32 = 0x20;
    pub const SHADER_WRITE: u32 = 0x40;
    pub const COLOR_ATTACHMENT_READ: u32 = 0x80;
    pub const COLOR_ATTACHMENT_WRITE: u32 = 0x100;
    pub const DEPTH_STENCIL_ATTACHMENT_READ: u32 = 0x200;
    pub const DEPTH_STENCIL_ATTACHMENT_WRITE: u32 = 0x400;
    pub const TRANSFER_READ: u32 = 0x800;
    pub const TRANSFER_WRITE: u32 = 0x1000;
    pub const HOST_READ: u32 = 0x2000;
    pub const HOST_WRITE: u32 = 0x4000;
    pub const MEMORY_READ: u32 = 0x8000;
    pub const MEMORY_WRITE: u32 = 0x10000;
    pub const WRITE_MASK: u32 = SHADER_WRITE
        | COLOR_ATTACHMENT_WRITE
        | DEPTH_STENCIL_ATTACHMENT_WRITE
        | TRANSFER_WRITE
        | HOST_WRITE
        | MEMORY_WRITE;
}
pub mod stage {
    pub const NONE: u32 = 0;
    pub const TOP_OF_PIPE: u32 = 0x1;
    pub const DRAW_INDIRECT: u32 = 0x2;
    pub const VERTEX_INPUT: u32 = 0x4;
    pub const VERTEX_SHADER: u32 = 0x8;
    pub const FRAGMENT_SHADER: u32 = 0x80;
    pub const EARLY_FRAGMENT_TESTS: u32 = 0x100;
    pub const LATE_FRAGMENT_TESTS: u32 = 0x200;
    pub const COLOR_ATTACHMENT_OUTPUT: u32 = 0x400;
    pub const COMPUTE_SHADER: u32 = 0x800;
    pub const TRANSFER: u32 = 0x1000;
    pub const BOTTOM_OF_PIPE: u32 = 0x2000;
    pub const HOST: u32 = 0x4000;
    pub const ALL_GRAPHICS: u32 = 0x8000;
    pub const ALL_COMMANDS: u32 = 0x10000;
}
pub fn access_names(mask: u32) -> String {
    let table = [
        (access::INDIRECT_COMMAND_READ, "VK_ACCESS_INDIRECT_COMMAND_READ_BIT"),
        (access::INDEX_READ, "VK_ACCESS_INDEX_READ_BIT"),
        (access::VERTEX_ATTRIBUTE_READ, "VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT"),
        (access::UNIFORM_READ, "VK_ACCESS_UNIFORM_READ_BIT"),
        (access::INPUT_ATTACHMENT_READ, "VK_ACCESS_INPUT_ATTACHMENT_READ_BIT"),
        (access::SHADER_READ, "VK_ACCESS_SHADER_READ_BIT"),
        (access::SHADER_WRITE, "VK_ACCESS_SHADER_WRITE_BIT"),
        (access::COLOR_ATTACHMENT_READ, "VK_ACCESS_COLOR_ATTACHMENT_READ_BIT"),
        (access::COLOR_ATTACHMENT_WRITE, "VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT"),
        (access::DEPTH_STENCIL_ATTACHMENT_READ, "VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT"),
        (access::DEPTH_STENCIL_ATTACHMENT_WRITE, "VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT"),
        (access::TRANSFER_READ, "VK_ACCESS_TRANSFER_READ_BIT"),
        (access::TRANSFER_WRITE, "VK_ACCESS_TRANSFER_WRITE_BIT"),
        (access::HOST_READ, "VK_ACCESS_HOST_READ_BIT"),
        (access::HOST_WRITE, "VK_ACCESS_HOST_WRITE_BIT"),
        (access::MEMORY_READ, "VK_ACCESS_MEMORY_READ_BIT"),
        (access::MEMORY_WRITE, "VK_ACCESS_MEMORY_WRITE_BIT"),
    ];
    let names: Vec<&str> = table.iter().filter(|(bit, _)| mask & bit != 0).map(|(_, n)| *n).collect();
    if names.is_empty() { "VK_ACCESS_NONE".to_string() } else { names.join(" | ") }
}
pub fn stage_names(mask: u32) -> String {
    let table = [
        (stage::TOP_OF_PIPE, "VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT"),
        (stage::DRAW_INDIRECT, "VK_PIPELINE_STAGE_DRAW_INDIRECT_BIT"),
        (stage::VERTEX_INPUT, "VK_PIPELINE_STAGE_VERTEX_INPUT_BIT"),
        (stage::VERTEX_SHADER, "VK_PIPELINE_STAGE_VERTEX_SHADER_BIT"),
        (stage::FRAGMENT_SHADER, "VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT"),
        (stage::EARLY_FRAGMENT_TESTS, "VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT"),
        (stage::LATE_FRAGMENT_TESTS, "VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT"),
        (stage::COLOR_ATTACHMENT_OUTPUT, "VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT"),
        (stage::COMPUTE_SHADER, "VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT"),
        (stage::TRANSFER, "VK_PIPELINE_STAGE_TRANSFER_BIT"),
        (stage::BOTTOM_OF_PIPE, "VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT"),
        (stage::HOST, "VK_PIPELINE_STAGE_HOST_BIT"),
        (stage::ALL_GRAPHICS, "VK_PIPELINE_STAGE_ALL_GRAPHICS_BIT"),
        (stage::ALL_COMMANDS, "VK_PIPELINE_STAGE_ALL_COMMANDS_BIT"),
    ];
    let names: Vec<&str> = table.iter().filter(|(bit, _)| mask & bit != 0).map(|(_, n)| *n).collect();
    if names.is_empty() { "VK_PIPELINE_STAGE_NONE".to_string() } else { names.join(" | ") }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    Undefined,
    General,
    ColorAttachmentOptimal,
    DepthAttachmentOptimal,
    DepthStencilAttachmentOptimal,
    TransferSrcOptimal,
    TransferDstOptimal,
    PresentSrcKhr,
    RenderingLocalReadKhr,
}
impl Layout {
    pub fn name(self) -> &'static str {
        match self {
            Self::Undefined => "VK_IMAGE_LAYOUT_UNDEFINED",
            Self::General => "VK_IMAGE_LAYOUT_GENERAL",
            Self::ColorAttachmentOptimal => "VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL",
            Self::DepthAttachmentOptimal => "VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_OPTIMAL",
            Self::DepthStencilAttachmentOptimal => {
                "VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL"
            }
            Self::TransferSrcOptimal => "VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL",
            Self::TransferDstOptimal => "VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL",
            Self::PresentSrcKhr => "VK_IMAGE_LAYOUT_PRESENT_SRC_KHR",
            Self::RenderingLocalReadKhr => "VK_IMAGE_LAYOUT_RENDERING_LOCAL_READ_KHR",
        }
    }
}
pub const ASPECT_COLOR: u32 = 0x1;
pub const ASPECT_DEPTH: u32 = 0x2;
pub const ASPECT_STENCIL: u32 = 0x4;
pub fn aspect_names(mask: u32) -> String {
    let mut names = Vec::new();
    if mask & ASPECT_COLOR != 0 { names.push("VK_IMAGE_ASPECT_COLOR_BIT"); }
    if mask & ASPECT_DEPTH != 0 { names.push("VK_IMAGE_ASPECT_DEPTH_BIT"); }
    if mask & ASPECT_STENCIL != 0 { names.push("VK_IMAGE_ASPECT_STENCIL_BIT"); }
    names.join(" | ")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceKind { Image, Buffer }
#[derive(Clone, Debug)]
pub struct Resource {
    pub kind: ResourceKind,
    pub vk_handle: u64,
    pub stamp: u64,
    pub state_access: u32,
    pub state_stages: u32,
    pub layout: Layout,
    pub subresource_tracking: bool,
}
#[derive(Default)]
pub struct ResourceTracker {
    pub resources: Vec<Option<Resource>>,
    pub views: Vec<(u64, u64)>,
    pub use_dynamic_rendering_local_read: bool,
}
impl ResourceTracker {
    fn slot(&mut self, handle: u64) -> &mut Option<Resource> {
        if self.resources.len() <= handle as usize {
            self.resources.resize_with(handle as usize + 1, || None);
        }
        &mut self.resources[handle as usize]
    }
    pub fn add_image(&mut self, handle: u64, subresource_tracking: bool) {
        *self.slot(handle) = Some(Resource {
            kind: ResourceKind::Image,
            vk_handle: handle,
            stamp: 0,
            state_access: access::NONE,
            state_stages: stage::NONE,
            layout: Layout::Undefined,
            subresource_tracking,
        });
    }
    pub fn add_aliased_image(&mut self, handle: u64) {
        *self.slot(handle) = Some(Resource {
            kind: ResourceKind::Image,
            vk_handle: handle,
            stamp: 0,
            state_access: access::MEMORY_READ | access::MEMORY_WRITE,
            state_stages: stage::ALL_COMMANDS,
            layout: Layout::Undefined,
            subresource_tracking: false,
        });
    }
    pub fn add_buffer(&mut self, handle: u64) {
        *self.slot(handle) = Some(Resource {
            kind: ResourceKind::Buffer,
            vk_handle: handle,
            stamp: 0,
            state_access: access::NONE,
            state_stages: stage::NONE,
            layout: Layout::Undefined,
            subresource_tracking: false,
        });
    }
    pub fn add_view(&mut self, view: u64, image: u64) {
        self.views.push((view, image));
    }
    pub fn image_of_view(&self, view: u64) -> u64 {
        self.views.iter().find(|(v, _)| *v == view).map(|(_, i)| *i).unwrap_or(view)
    }
    pub fn resource(&self, handle: u64) -> &Resource {
        self.resources[handle as usize].as_ref().expect("unknown resource")
    }
    pub fn resource_mut(&mut self, handle: u64) -> &mut Resource {
        self.resources[handle as usize].as_mut().expect("unknown resource")
    }
}

#[derive(Clone, Debug)]
pub struct Link {
    pub resource: u64,
    pub access: u32,
    pub layout: Option<Layout>,
    pub aspect: u32,
    pub stamp: u64,
}
impl Link {
    pub fn new(resource: u64, access: u32) -> Self {
        Self { resource, access, layout: None, aspect: ASPECT_COLOR, stamp: 0 }
    }
    pub fn image(resource: u64, access: u32, layout: Layout, aspect: u32) -> Self {
        Self { resource, access, layout: Some(layout), aspect, stamp: 0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadOp { Load, Clear, DontCare }
impl LoadOp {
    pub fn name(self) -> &'static str {
        match self {
            Self::Load => "VK_ATTACHMENT_LOAD_OP_LOAD",
            Self::Clear => "VK_ATTACHMENT_LOAD_OP_CLEAR",
            Self::DontCare => "VK_ATTACHMENT_LOAD_OP_DONT_CARE",
        }
    }
}

#[derive(Clone, Debug)]
pub enum NodeKind {
    BeginRendering { color_view: Option<u64>, depth_view: Option<u64>, load_op: LoadOp },
    EndRendering,
    ClearAttachments,
    Draw { pipeline: u64, vertex_count: u32 },
    Dispatch { pipeline: u64, descriptor_set: u64 },
    CopyBuffer { src: u64, dst: u64, regions: Vec<(u64, u64, u64)> },
    CopyImage { src: u64, dst: u64 },
    BlitImage { src: u64, dst: u64 },
    CopyBufferToImage { buffer: u64, image: u64 },
    CopyImageToBuffer { image: u64, buffer: u64 },
    FillBuffer { buffer: u64, size: u64, data: u32 },
    UpdateBuffer { buffer: u64, size: u64 },
    ClearColorImage { image: u64 },
    Synchronization { reset_layout_to_undefined: bool },
    SynchronizeReadback { buffer: u64 },
}
impl NodeKind {
    pub fn is_within_rendering(&self) -> bool {
        matches!(self, Self::ClearAttachments | Self::Draw { .. })
    }
    pub fn is_rendering(&self) -> bool {
        matches!(self, Self::BeginRendering { .. } | Self::EndRendering)
            || self.is_within_rendering()
    }
    pub fn pipeline_stage(&self) -> u32 {
        match self {
            Self::BeginRendering { .. } | Self::EndRendering | Self::Draw { .. } => {
                stage::ALL_GRAPHICS
            }
            Self::ClearAttachments => {
                stage::COLOR_ATTACHMENT_OUTPUT
                    | stage::EARLY_FRAGMENT_TESTS
                    | stage::LATE_FRAGMENT_TESTS
            }
            Self::Dispatch { .. } => stage::COMPUTE_SHADER,
            Self::Synchronization { .. } => stage::ALL_COMMANDS,
            Self::SynchronizeReadback { .. } => stage::HOST,
            _ => stage::TRANSFER,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Node {
    pub kind: NodeKind,
    pub links: Vec<Link>,
}
#[derive(Default)]
pub struct RenderGraph {
    pub nodes: Vec<Node>,
}
impl RenderGraph {
    pub fn add_node(&mut self, tracker: &mut ResourceTracker, kind: NodeKind, mut links: Vec<Link>) -> usize {
        for link in &mut links {
            link.stamp = tracker.resource(link.resource).stamp;
        }
        for link in &links {
            if link.access & access::WRITE_MASK != 0 {
                tracker.resource_mut(link.resource).stamp += 1;
            }
        }
        self.nodes.push(Node { kind, links });
        self.nodes.len() - 1
    }
    pub fn reset(&mut self) {
        self.nodes.clear();
    }
}

/// Scheduler: initial transfers first, transfer/dispatch nodes moved out of
/// rendering scope edges, and updates of not-yet-used buffers hoisted
/// before the scope.
pub fn select_nodes(graph: &RenderGraph) -> Vec<usize> {
    let mut order: Vec<usize> = (0..graph.nodes.len()).collect();
    // Move initial transfers to the start (stable).
    let is_initial = |node: &Node| -> bool {
        let stamp_of = |resource: u64| {
            node.links.iter().find(|l| l.resource == resource).map(|l| l.stamp)
        };
        match &node.kind {
            NodeKind::CopyBuffer { src, dst, .. } => {
                stamp_of(*src) == Some(0) && stamp_of(*dst) == Some(0)
            }
            NodeKind::CopyBufferToImage { buffer, image }
            | NodeKind::CopyImageToBuffer { image, buffer } => {
                stamp_of(*buffer) == Some(0) && stamp_of(*image) == Some(0)
            }
            NodeKind::FillBuffer { buffer, .. } | NodeKind::UpdateBuffer { buffer, .. } => {
                stamp_of(*buffer) == Some(0)
            }
            _ => false,
        }
    };
    let (initial, rest): (Vec<usize>, Vec<usize>) =
        order.iter().partition(|&&i| is_initial(&graph.nodes[i]));
    order = initial.into_iter().chain(rest).collect();

    // Per rendering scope: edge swaps + update hoisting.
    let mut result: Vec<usize> = Vec::new();
    let mut index = 0;
    while index < order.len() {
        let node = &graph.nodes[order[index]];
        if !matches!(node.kind, NodeKind::BeginRendering { .. }) {
            result.push(order[index]);
            index += 1;
            continue;
        }
        // Collect scope until EndRendering, next BeginRendering, or end.
        let begin = order[index];
        let mut scope: Vec<usize> = Vec::new();
        let mut end: Option<usize> = None;
        index += 1;
        while index < order.len() {
            let current = order[index];
            match graph.nodes[current].kind {
                NodeKind::EndRendering => {
                    end = Some(current);
                    index += 1;
                    break;
                }
                NodeKind::BeginRendering { .. } => break,
                _ => {
                    scope.push(current);
                    index += 1;
                }
            }
        }
        // Leading non-rendering nodes move before the scope, trailing ones
        // after it.
        let mut leading: Vec<usize> = Vec::new();
        while scope.first().is_some_and(|&i| !graph.nodes[i].kind.is_rendering()) {
            leading.push(scope.remove(0));
        }
        let mut trailing: Vec<usize> = Vec::new();
        while scope.last().is_some_and(|&i| !graph.nodes[i].kind.is_rendering()) {
            trailing.insert(0, scope.pop().unwrap());
        }
        // Hoist updates whose buffer is not used by earlier in-scope nodes.
        let mut used_buffers: Vec<u64> = Vec::new();
        let mut hoisted: Vec<usize> = Vec::new();
        let mut kept: Vec<usize> = Vec::new();
        for &node_index in &scope {
            let node = &graph.nodes[node_index];
            if let NodeKind::UpdateBuffer { buffer, .. } = node.kind {
                if !used_buffers.contains(&buffer) {
                    hoisted.push(node_index);
                    continue;
                }
            }
            for link in &node.links {
                used_buffers.push(link.resource);
            }
            kept.push(node_index);
        }
        result.extend(leading);
        result.extend(hoisted);
        result.push(begin);
        result.extend(kept);
        if let Some(end) = end {
            result.push(end);
        }
        result.extend(trailing);
    }
    result
}

/// Command log: each recorded command becomes one formatted entry.
#[derive(Default)]
pub struct CommandBufferLog {
    pub log: Vec<String>,
    pub recording: bool,
}
impl CommandBufferLog {
    pub fn begin_recording(&mut self) {
        assert!(!self.recording);
        self.recording = true;
    }
    pub fn end_recording(&mut self) {
        assert!(self.recording);
        self.recording = false;
    }
    fn push(&mut self, entry: String) {
        assert!(self.recording, "command recorded outside recording: {entry}");
        self.log.push(entry);
    }
}

struct Barrier {
    src_stages: u32,
    dst_stages: u32,
    image_barriers: Vec<String>,
    buffer_barriers: Vec<String>,
}
impl Barrier {
    fn is_empty(&self) -> bool {
        self.image_barriers.is_empty() && self.buffer_barriers.is_empty()
    }
    fn format(&self) -> String {
        format!(
            "pipeline_barrier(src_stage={}, dst_stage={}, image_barriers=[{}], buffer_barriers=[{}])",
            stage_names(if self.src_stages == 0 { stage::TOP_OF_PIPE } else { self.src_stages }),
            stage_names(self.dst_stages),
            self.image_barriers.join(", "),
            self.buffer_barriers.join(", "),
        )
    }
}

/// Barrier extraction + command recording over the stand-in graph.
pub struct CommandBuilder<'a> {
    tracker: &'a mut ResourceTracker,
    log: &'a mut CommandBufferLog,
    rendering_active: bool,
    suspended_begin: Option<Node>,
    scope_base_layouts: Vec<(u64, Layout)>,
    viewport_set: bool,
    scissor_set: bool,
    bound_pipeline: Option<u64>,
}

impl<'a> CommandBuilder<'a> {
    pub fn new(tracker: &'a mut ResourceTracker, log: &'a mut CommandBufferLog) -> Self {
        Self {
            tracker,
            log,
            rendering_active: false,
            suspended_begin: None,
            scope_base_layouts: Vec::new(),
            viewport_set: false,
            scissor_set: false,
            bound_pipeline: None,
        }
    }

    fn barriers_for_node(&mut self, node: &Node) -> Barrier {
        let mut barrier = Barrier {
            src_stages: 0,
            dst_stages: node.kind.pipeline_stage(),
            image_barriers: Vec::new(),
            buffer_barriers: Vec::new(),
        };
        for link in &node.links {
            let resource = self.tracker.resource(link.resource).clone();
            let is_write = link.access & access::WRITE_MASK != 0;
            let wait_access = if is_write {
                resource.state_access
            } else {
                resource.state_access & access::WRITE_MASK
            };
            match resource.kind {
                ResourceKind::Image => {
                    let new_layout = link.layout.unwrap_or(resource.layout);
                    // Within-rendering attachment accesses already covered by
                    // the tracked state need no barrier.
                    let covered = node.kind.is_within_rendering()
                        && new_layout == resource.layout
                        && resource.state_access & link.access == link.access;
                    if !covered && (wait_access != 0 || new_layout != resource.layout) {
                        barrier.src_stages |= resource.state_stages;
                        barrier.image_barriers.push(format!(
                            "image_barrier(src_access={}, dst_access={}, old_layout={}, new_layout={}, image=0x{:x}, aspect={})",
                            access_names(wait_access),
                            access_names(link.access),
                            resource.layout.name(),
                            new_layout.name(),
                            resource.vk_handle,
                            aspect_names(link.aspect),
                        ));
                    }
                }
                ResourceKind::Buffer => {
                    if wait_access != 0 {
                        barrier.src_stages |= resource.state_stages;
                        barrier.buffer_barriers.push(format!(
                            "buffer_barrier(src_access={}, dst_access={}, buffer=0x{:x}, offset=0, size=18446744073709551615)",
                            access_names(wait_access),
                            access_names(link.access),
                            resource.vk_handle,
                        ));
                    }
                }
            }
        }
        barrier
    }

    fn apply_node_state(&mut self, node: &Node) {
        for link in &node.links {
            let resource = self.tracker.resource_mut(link.resource);
            resource.state_access = link.access;
            resource.state_stages = node.kind.pipeline_stage();
            if let Some(layout) = link.layout {
                resource.layout = layout;
            }
        }
        if let NodeKind::Synchronization { reset_layout_to_undefined: true } = node.kind {
            for link in &node.links {
                self.tracker.resource_mut(link.resource).layout = Layout::Undefined;
            }
        }
    }

    fn emit_barriers(&mut self, node: &Node) {
        let barrier = self.barriers_for_node(node);
        if !barrier.is_empty() {
            let entry = barrier.format();
            self.log.push(entry);
        }
        self.apply_node_state(node);
    }

    /// Tracker transition back to base layouts for subresource-tracked
    /// attachments whose layout changed inside the scope.
    fn emit_tracker_transition(&mut self) {
        let bases = std::mem::take(&mut self.scope_base_layouts);
        for (image, base_layout) in bases {
            let resource = self.tracker.resource(image).clone();
            if resource.subresource_tracking && resource.layout != base_layout {
                let entry = format!(
                    "pipeline_barrier(src_stage={}, dst_stage={}, image_barriers=[image_barrier(src_access={}, dst_access={}, old_layout={}, new_layout={}, image=0x{:x}, aspect={})], buffer_barriers=[])",
                    stage_names(stage::ALL_COMMANDS),
                    stage_names(stage::ALL_GRAPHICS),
                    access_names(access::SHADER_WRITE | access::TRANSFER_WRITE),
                    access_names(access::COLOR_ATTACHMENT_WRITE | access::DEPTH_STENCIL_ATTACHMENT_WRITE),
                    resource.layout.name(),
                    base_layout.name(),
                    resource.vk_handle,
                    aspect_names(ASPECT_COLOR),
                );
                self.log.push(entry);
                let resource = self.tracker.resource_mut(image);
                resource.layout = base_layout;
                resource.state_access = access::COLOR_ATTACHMENT_WRITE;
                resource.state_stages = stage::ALL_GRAPHICS;
            }
        }
    }

    fn record_begin(&mut self, node: &Node, load_op: LoadOp) {
        if let NodeKind::BeginRendering { color_view, depth_view, .. } = &node.kind {
            let mut parts = Vec::new();
            if let Some(view) = color_view {
                let image = self.tracker.image_of_view(*view);
                let layout = node.links.iter().find(|l| l.resource == image)
                    .and_then(|l| l.layout).unwrap_or(Layout::Undefined);
                parts.push(format!(
                    "color_attachment(view=0x{view:x}, image=0x{image:x}, image_layout={}, load_op={}, store_op=VK_ATTACHMENT_STORE_OP_STORE)",
                    layout.name(),
                    load_op.name(),
                ));
                self.scope_base_layouts.push((image, layout));
            }
            if let Some(view) = depth_view {
                let image = self.tracker.image_of_view(*view);
                let layout = node.links.iter().find(|l| l.resource == image)
                    .and_then(|l| l.layout).unwrap_or(Layout::Undefined);
                parts.push(format!(
                    "depth_attachment(view=0x{view:x}, image=0x{image:x}, image_layout={}, load_op={}, store_op=VK_ATTACHMENT_STORE_OP_STORE)",
                    layout.name(),
                    load_op.name(),
                ));
                self.scope_base_layouts.push((image, layout));
            }
            self.log.push(format!("begin_rendering({})", parts.join(", ")));
            self.rendering_active = true;
        }
    }

    fn record_end(&mut self) {
        self.log.push("end_rendering()".to_string());
        self.rendering_active = false;
        self.emit_tracker_transition();
    }

    fn record_node(&mut self, node: &Node) {
        match &node.kind {
            NodeKind::BeginRendering { .. } | NodeKind::EndRendering => {}
            NodeKind::ClearAttachments => {
                self.log.push(
                    "clear_attachments(attachments=[color_attachment=0, clear_value=(0.2, 0.4, 0.6, 1.0)], rects=[rect(offset=(0, 0), extent=(1920, 1080))])"
                        .to_string(),
                );
            }
            NodeKind::Draw { pipeline, vertex_count } => {
                if !self.viewport_set {
                    self.log.push("set_viewport(viewports=[viewport(x=0, y=0, width=1920, height=1080)])".to_string());
                    self.viewport_set = true;
                }
                if !self.scissor_set {
                    self.log.push("set_scissor(scissors=[scissor(offset=(0, 0), extent=(1920, 1080))])".to_string());
                    self.scissor_set = true;
                }
                if self.bound_pipeline != Some(*pipeline) {
                    self.log.push(format!(
                        "bind_pipeline(bind_point=VK_PIPELINE_BIND_POINT_GRAPHICS, pipeline=0x{pipeline:x})"
                    ));
                    self.bound_pipeline = Some(*pipeline);
                }
                self.log.push(format!(
                    "draw(vertex_count={vertex_count}, instance_count=1, first_vertex=0, first_instance=0)"
                ));
            }
            NodeKind::Dispatch { pipeline, descriptor_set } => {
                self.log.push(format!(
                    "bind_pipeline(bind_point=VK_PIPELINE_BIND_POINT_COMPUTE, pipeline=0x{pipeline:x})"
                ));
                self.log.push(format!(
                    "bind_descriptor_sets(bind_point=VK_PIPELINE_BIND_POINT_COMPUTE, descriptor_set=0x{descriptor_set:x})"
                ));
                self.log.push("dispatch(group_count_x=1, group_count_y=1, group_count_z=1)".to_string());
            }
            NodeKind::CopyBuffer { src, dst, regions } => {
                let regions: Vec<String> = regions
                    .iter()
                    .map(|(src_offset, dst_offset, size)| {
                        format!("region(src_offset={src_offset}, dst_offset={dst_offset}, size={size})")
                    })
                    .collect();
                self.log.push(format!(
                    "copy_buffer(src_buffer=0x{src:x}, dst_buffer=0x{dst:x}, regions=[{}])",
                    regions.join(", ")
                ));
            }
            NodeKind::CopyImage { src, dst } => {
                self.log.push(format!(
                    "copy_image(src_image=0x{src:x}, src_image_layout={}, dst_image=0x{dst:x}, dst_image_layout={})",
                    Layout::TransferSrcOptimal.name(),
                    Layout::TransferDstOptimal.name(),
                ));
            }
            NodeKind::BlitImage { src, dst } => {
                self.log.push(format!(
                    "blit_image(src_image=0x{src:x}, dst_image=0x{dst:x}, filter=VK_FILTER_LINEAR)"
                ));
            }
            NodeKind::CopyBufferToImage { buffer, image } => {
                self.log.push(format!(
                    "copy_buffer_to_image(src_buffer=0x{buffer:x}, dst_image=0x{image:x}, dst_image_layout={})",
                    Layout::TransferDstOptimal.name(),
                ));
            }
            NodeKind::CopyImageToBuffer { image, buffer } => {
                self.log.push(format!(
                    "copy_image_to_buffer(src_image=0x{image:x}, src_image_layout={}, dst_buffer=0x{buffer:x})",
                    Layout::TransferSrcOptimal.name(),
                ));
            }
            NodeKind::FillBuffer { buffer, size, data } => {
                self.log.push(format!(
                    "fill_buffer(dst_buffer=0x{buffer:x}, dst_offset=0, size={size}, data={data})"
                ));
            }
            NodeKind::UpdateBuffer { buffer, size } => {
                self.log.push(format!(
                    "update_buffer(dst_buffer=0x{buffer:x}, dst_offset=0, data_size={size})"
                ));
            }
            NodeKind::ClearColorImage { image } => {
                self.log.push(format!(
                    "clear_color_image(image=0x{image:x}, image_layout={})",
                    Layout::TransferDstOptimal.name(),
                ));
            }
            NodeKind::Synchronization { .. } | NodeKind::SynchronizeReadback { .. } => {}
        }
    }

    pub fn build(&mut self, graph: &RenderGraph, order: &[usize]) {
        let mut index = 0;
        while index < order.len() {
            let node = graph.nodes[order[index]].clone();
            match &node.kind {
                NodeKind::BeginRendering { load_op, .. } => {
                    if self.rendering_active {
                        self.record_end();
                    }
                    // Barriers for the begin node and the within-rendering
                    // nodes of this scope are extracted before recording.
                    self.emit_barriers(&node);
                    let mut lookahead = index + 1;
                    while lookahead < order.len() {
                        let next = &graph.nodes[order[lookahead]];
                        if next.kind.is_within_rendering() {
                            let next = next.clone();
                            self.emit_barriers(&next);
                            lookahead += 1;
                        } else {
                            break;
                        }
                    }
                    self.suspended_begin = Some(node.clone());
                    self.record_begin(&node, *load_op);
                    index += 1;
                }
                NodeKind::EndRendering => {
                    if self.rendering_active {
                        self.record_end();
                    }
                    self.suspended_begin = None;
                    index += 1;
                }
                kind if kind.is_within_rendering() => {
                    if !self.rendering_active {
                        // Resume a suspended scope.
                        if let Some(begin) = self.suspended_begin.clone() {
                            self.emit_barriers(&begin);
                            let mut lookahead = index;
                            while lookahead < order.len() {
                                let next = &graph.nodes[order[lookahead]];
                                if next.kind.is_within_rendering() {
                                    let next = next.clone();
                                    self.emit_barriers(&next);
                                    lookahead += 1;
                                } else {
                                    break;
                                }
                            }
                            self.record_begin(&begin, LoadOp::Load);
                        }
                    }
                    self.record_node(&node);
                    index += 1;
                }
                _ => {
                    if self.rendering_active {
                        self.record_end();
                    }
                    self.emit_barriers(&node);
                    self.record_node(&node);
                    index += 1;
                }
            }
        }
        if self.rendering_active {
            self.record_end();
        }
    }
}

/// Test fixture: tracker + graph + command log.
pub struct VkRenderGraphTest {
    pub tracker: ResourceTracker,
    pub graph: RenderGraph,
    pub command_buffer: CommandBufferLog,
    pub use_dynamic_rendering_local_read: bool,
}
impl Default for VkRenderGraphTest {
    fn default() -> Self {
        Self::new(true)
    }
}
impl VkRenderGraphTest {
    pub fn new(use_dynamic_rendering_local_read: bool) -> Self {
        let mut tracker = ResourceTracker::default();
        tracker.use_dynamic_rendering_local_read = use_dynamic_rendering_local_read;
        Self {
            tracker,
            graph: RenderGraph::default(),
            command_buffer: CommandBufferLog::default(),
            use_dynamic_rendering_local_read,
        }
    }
    pub fn color_attachment_layout(&self) -> Layout {
        if self.use_dynamic_rendering_local_read {
            Layout::RenderingLocalReadKhr
        } else {
            Layout::ColorAttachmentOptimal
        }
    }
    pub fn add_image(&mut self, handle: u64, subresource_tracking: bool) {
        self.tracker.add_image(handle, subresource_tracking);
    }
    pub fn add_aliased_image(&mut self, handle: u64) {
        self.tracker.add_aliased_image(handle);
    }
    pub fn add_buffer(&mut self, handle: u64) {
        self.tracker.add_buffer(handle);
    }
    pub fn add_view(&mut self, view: u64, image: u64) {
        self.tracker.add_view(view, image);
    }
    fn add(&mut self, kind: NodeKind, links: Vec<Link>) -> usize {
        self.graph.add_node(&mut self.tracker, kind, links)
    }
    pub fn begin_rendering(&mut self, color_view: u64, color_access: u32, load_op: LoadOp) {
        let image = self.tracker.image_of_view(color_view);
        let layout = self.color_attachment_layout();
        self.add(
            NodeKind::BeginRendering { color_view: Some(color_view), depth_view: None, load_op },
            vec![Link::image(image, color_access, layout, ASPECT_COLOR)],
        );
    }
    pub fn begin_rendering_depth(&mut self, depth_view: u64, depth_access: u32, load_op: LoadOp) {
        let image = self.tracker.image_of_view(depth_view);
        self.add(
            NodeKind::BeginRendering { color_view: None, depth_view: Some(depth_view), load_op },
            vec![Link::image(image, depth_access, Layout::DepthAttachmentOptimal, ASPECT_DEPTH)],
        );
    }
    pub fn end_rendering(&mut self) {
        self.add(NodeKind::EndRendering, Vec::new());
    }
    pub fn clear_attachments(&mut self) {
        self.add(NodeKind::ClearAttachments, Vec::new());
    }
    pub fn draw(&mut self, pipeline: u64, vertex_count: u32, links: Vec<Link>) {
        self.add(NodeKind::Draw { pipeline, vertex_count }, links);
    }
    pub fn dispatch(&mut self, pipeline: u64, descriptor_set: u64, links: Vec<Link>) {
        self.add(NodeKind::Dispatch { pipeline, descriptor_set }, links);
    }
    pub fn copy_buffer(&mut self, src: u64, dst: u64, regions: Vec<(u64, u64, u64)>) -> usize {
        self.add(
            NodeKind::CopyBuffer { src, dst, regions },
            vec![
                Link::new(src, access::TRANSFER_READ),
                Link::new(dst, access::TRANSFER_WRITE),
            ],
        )
    }
    pub fn copy_image(&mut self, src: u64, dst: u64) {
        self.add(
            NodeKind::CopyImage { src, dst },
            vec![
                Link::image(src, access::TRANSFER_READ, Layout::TransferSrcOptimal, ASPECT_COLOR),
                Link::image(dst, access::TRANSFER_WRITE, Layout::TransferDstOptimal, ASPECT_COLOR),
            ],
        );
    }
    pub fn blit_image(&mut self, src: u64, dst: u64) {
        self.add(
            NodeKind::BlitImage { src, dst },
            vec![
                Link::image(src, access::TRANSFER_READ, Layout::TransferSrcOptimal, ASPECT_COLOR),
                Link::image(dst, access::TRANSFER_WRITE, Layout::TransferDstOptimal, ASPECT_COLOR),
            ],
        );
    }
    pub fn copy_buffer_to_image(&mut self, buffer: u64, image: u64) {
        self.add(
            NodeKind::CopyBufferToImage { buffer, image },
            vec![
                Link::new(buffer, access::TRANSFER_READ),
                Link::image(image, access::TRANSFER_WRITE, Layout::TransferDstOptimal, ASPECT_COLOR),
            ],
        );
    }
    pub fn copy_image_to_buffer(&mut self, image: u64, buffer: u64) {
        self.add(
            NodeKind::CopyImageToBuffer { image, buffer },
            vec![
                Link::image(image, access::TRANSFER_READ, Layout::TransferSrcOptimal, ASPECT_COLOR),
                Link::new(buffer, access::TRANSFER_WRITE),
            ],
        );
    }
    pub fn fill_buffer(&mut self, buffer: u64, size: u64, data: u32) {
        self.add(
            NodeKind::FillBuffer { buffer, size, data },
            vec![Link::new(buffer, access::TRANSFER_WRITE)],
        );
    }
    pub fn update_buffer(&mut self, buffer: u64, size: u64) {
        self.add(
            NodeKind::UpdateBuffer { buffer, size },
            vec![Link::new(buffer, access::TRANSFER_WRITE)],
        );
    }
    pub fn clear_color_image(&mut self, image: u64) {
        self.add(
            NodeKind::ClearColorImage { image },
            vec![Link::image(image, access::TRANSFER_WRITE, Layout::TransferDstOptimal, ASPECT_COLOR)],
        );
    }
    pub fn synchronization(&mut self, image: u64, access_mask: u32, layout: Layout, reset: bool) {
        self.add(
            NodeKind::Synchronization { reset_layout_to_undefined: reset },
            vec![Link::image(image, access_mask, layout, ASPECT_COLOR)],
        );
    }
    pub fn synchronize_readback(&mut self, buffer: u64) {
        self.add(
            NodeKind::SynchronizeReadback { buffer },
            vec![Link::new(buffer, access::HOST_READ)],
        );
    }
    pub fn submit(&mut self) -> &[String] {
        let order = select_nodes(&self.graph);
        self.command_buffer.begin_recording();
        {
            let mut builder = CommandBuilder::new(&mut self.tracker, &mut self.command_buffer);
            builder.build(&self.graph, &order);
        }
        self.command_buffer.end_recording();
        self.graph.reset();
        &self.command_buffer.log
    }
}

/// Link helpers mirroring access-info construction in the tests.
pub fn uniform_read(buffer: u64) -> Link {
    Link::new(buffer, access::UNIFORM_READ)
}
pub fn storage_image(image: u64, aspect: u32) -> Link {
    Link::image(
        image,
        access::SHADER_READ | access::SHADER_WRITE,
        Layout::General,
        aspect,
    )
}
pub fn color_read_write(image: u64, layout: Layout) -> Link {
    Link::image(
        image,
        access::COLOR_ATTACHMENT_READ | access::COLOR_ATTACHMENT_WRITE,
        layout,
        ASPECT_COLOR,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(log: &[String]) -> Vec<&str> {
        log.iter()
            .map(|entry| entry.split('(').next().unwrap())
            .collect()
    }
    fn assert_kinds(log: &[String], expected: &[&str]) {
        assert_eq!(kinds(log), expected, "log: {log:#?}");
    }
    /// Parameterized over dynamic-rendering-local-read on/off.
    fn for_each_local_read(mut test: impl FnMut(bool)) {
        test(true);
        test(false);
    }
    fn attachment_layout(local_read: bool) -> &'static str {
        if local_read {
            "VK_IMAGE_LAYOUT_RENDERING_LOCAL_READ_KHR"
        } else {
            "VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL"
        }
    }

    #[test]
    fn begin_rendering_copy_buffer_end_rendering() {
        for_each_local_read(|local_read| {
            let mut test = VkRenderGraphTest::new(local_read);
            test.add_image(1, false);
            test.add_view(2, 1);
            test.add_buffer(3);
            test.add_buffer(4);
            test.begin_rendering(2, access::COLOR_ATTACHMENT_WRITE, LoadOp::DontCare);
            test.copy_buffer(3, 4, vec![(0, 0, 0)]);
            test.end_rendering();
            test.synchronization(1, access::MEMORY_READ, Layout::PresentSrcKhr, false);
            let log = test.submit().to_vec();
            assert_eq!(log.len(), 5, "{log:#?}");
            assert_kinds(&log, &["copy_buffer", "pipeline_barrier", "begin_rendering", "end_rendering", "pipeline_barrier"]);
            assert!(log[1].contains("old_layout=VK_IMAGE_LAYOUT_UNDEFINED"));
            assert!(log[1].contains(&format!("new_layout={}", attachment_layout(local_read))));
            assert!(log[4].contains(&format!("old_layout={}", attachment_layout(local_read))));
            assert!(log[4].contains("new_layout=VK_IMAGE_LAYOUT_PRESENT_SRC_KHR"));
            assert!(log[4].contains("src_stage=VK_PIPELINE_STAGE_ALL_GRAPHICS_BIT"));
            assert!(log[4].contains("dst_stage=VK_PIPELINE_STAGE_ALL_COMMANDS_BIT"));
        });
    }

    #[test]
    fn begin_clear_attachments_copy_buffer_end() {
        for_each_local_read(|local_read| {
            let mut test = VkRenderGraphTest::new(local_read);
            test.add_image(1, false);
            test.add_view(2, 1);
            test.add_buffer(3);
            test.add_buffer(4);
            test.begin_rendering(2, access::COLOR_ATTACHMENT_WRITE, LoadOp::DontCare);
            test.clear_attachments();
            test.copy_buffer(3, 4, vec![(0, 0, 0)]);
            test.end_rendering();
            test.synchronization(1, access::MEMORY_READ, Layout::PresentSrcKhr, false);
            let log = test.submit().to_vec();
            assert_eq!(log.len(), 6, "{log:#?}");
            assert_kinds(&log, &["copy_buffer", "pipeline_barrier", "begin_rendering", "clear_attachments", "end_rendering", "pipeline_barrier"]);
        });
    }

    #[test]
    fn begin_copy_buffer_clear_attachments_end() {
        for_each_local_read(|local_read| {
            let mut test = VkRenderGraphTest::new(local_read);
            test.add_image(1, false);
            test.add_view(2, 1);
            test.add_buffer(3);
            test.add_buffer(4);
            test.begin_rendering(2, access::COLOR_ATTACHMENT_WRITE, LoadOp::DontCare);
            test.copy_buffer(3, 4, vec![(0, 0, 0)]);
            test.clear_attachments();
            test.end_rendering();
            test.synchronization(1, access::MEMORY_READ, Layout::PresentSrcKhr, false);
            let log = test.submit().to_vec();
            assert_eq!(log.len(), 6, "{log:#?}");
            assert_kinds(&log, &["copy_buffer", "pipeline_barrier", "begin_rendering", "clear_attachments", "end_rendering", "pipeline_barrier"]);
        });
    }

    #[test]
    fn begin_clear_attachments_copy_buffer_clear_attachments_end() {
        for_each_local_read(|local_read| {
            let mut test = VkRenderGraphTest::new(local_read);
            test.add_image(1, false);
            test.add_view(2, 1);
            test.add_buffer(3);
            test.add_buffer(4);
            test.begin_rendering(2, access::COLOR_ATTACHMENT_WRITE, LoadOp::DontCare);
            test.clear_attachments();
            test.copy_buffer(3, 4, vec![(0, 0, 0)]);
            test.clear_attachments();
            test.end_rendering();
            test.synchronization(1, access::MEMORY_READ, Layout::PresentSrcKhr, false);
            let log = test.submit().to_vec();
            assert_eq!(log.len(), 7, "{log:#?}");
            assert_kinds(&log, &["copy_buffer", "pipeline_barrier", "begin_rendering", "clear_attachments", "clear_attachments", "end_rendering", "pipeline_barrier"]);
        });
    }

    #[test]
    fn begin_draw_copy_framebuffer_draw_end() {
        for_each_local_read(|local_read| {
            let mut test = VkRenderGraphTest::new(local_read);
            test.add_image(1, false);
            test.add_image(2, false);
            test.add_view(3, 1);
            test.begin_rendering(3, access::COLOR_ATTACHMENT_WRITE, LoadOp::DontCare);
            test.draw(5, 4, Vec::new());
            test.copy_image(1, 2);
            test.draw(7, 4, Vec::new());
            test.end_rendering();
            let log = test.submit().to_vec();
            assert_eq!(log.len(), 14, "{log:#?}");
            assert_kinds(&log, &[
                "pipeline_barrier", "begin_rendering", "set_viewport", "set_scissor",
                "bind_pipeline", "draw", "end_rendering", "pipeline_barrier", "copy_image",
                "pipeline_barrier", "begin_rendering", "bind_pipeline", "draw", "end_rendering",
            ]);
            assert!(log[4].contains("pipeline=0x5"));
            assert!(log[7].contains("new_layout=VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL"));
            assert!(log[7].contains("new_layout=VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL"));
            assert!(log[9].contains("old_layout=VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL"));
            assert!(log[9].contains(&format!("new_layout={}", attachment_layout(local_read))));
            assert!(log[10].contains("load_op=VK_ATTACHMENT_LOAD_OP_LOAD"));
            assert!(log[11].contains("pipeline=0x7"));
        });
    }

    #[test]
    fn begin_update_draw_update_draw_update_draw_end() {
        for_each_local_read(|local_read| {
            let mut test = VkRenderGraphTest::new(local_read);
            test.add_buffer(1);
            test.add_buffer(2);
            test.add_image(3, false);
            test.add_view(4, 3);
            test.begin_rendering(4, access::COLOR_ATTACHMENT_WRITE, LoadOp::DontCare);
            test.update_buffer(1, 16);
            test.draw(6, 1, vec![uniform_read(1)]);
            test.update_buffer(2, 24);
            test.draw(6, 2, vec![uniform_read(2)]);
            test.update_buffer(1, 16);
            test.draw(6, 3, vec![uniform_read(1)]);
            test.end_rendering();
            let log = test.submit().to_vec();
            assert_eq!(log.len(), 19, "{log:#?}");
            assert_kinds(&log, &[
                "update_buffer", "update_buffer", "pipeline_barrier", "pipeline_barrier",
                "pipeline_barrier", "begin_rendering", "set_viewport", "set_scissor",
                "bind_pipeline", "draw", "draw", "end_rendering", "pipeline_barrier",
                "update_buffer", "pipeline_barrier", "pipeline_barrier", "begin_rendering",
                "draw", "end_rendering",
            ]);
            assert!(log[0].contains("dst_buffer=0x1"));
            assert!(log[1].contains("dst_buffer=0x2"));
            assert!(log[9].contains("vertex_count=1"));
            assert!(log[10].contains("vertex_count=2"));
            assert!(log[13].contains("dst_buffer=0x1"));
            assert!(log[17].contains("vertex_count=3"));
        });
    }

    #[test]
    fn begin_draw_copy_to_attachment_draw_end() {
        for_each_local_read(|local_read| {
            let mut test = VkRenderGraphTest::new(local_read);
            test.add_image(1, false);
            test.add_image(2, false);
            test.add_view(3, 1);
            test.begin_rendering(3, access::COLOR_ATTACHMENT_WRITE, LoadOp::DontCare);
            test.draw(5, 4, Vec::new());
            test.copy_image(2, 1);
            test.draw(5, 4, Vec::new());
            test.end_rendering();
            let log = test.submit().to_vec();
            assert_eq!(log.len(), 13, "{log:#?}");
            assert_kinds(&log, &[
                "pipeline_barrier", "begin_rendering", "set_viewport", "set_scissor",
                "bind_pipeline", "draw", "end_rendering", "pipeline_barrier", "copy_image",
                "pipeline_barrier", "begin_rendering", "draw", "end_rendering",
            ]);
        });
    }

    fn storage_scope_test(local_read: bool, subresource: bool) -> Vec<String> {
        let mut test = VkRenderGraphTest::new(local_read);
        test.add_image(1, subresource);
        test.add_view(2, 1);
        let layout = test.color_attachment_layout();
        test.begin_rendering(
            2,
            access::COLOR_ATTACHMENT_READ | access::COLOR_ATTACHMENT_WRITE,
            LoadOp::DontCare,
        );
        test.draw(3, 4, vec![storage_image(1, ASPECT_COLOR)]);
        test.end_rendering();
        test.begin_rendering(
            2,
            access::COLOR_ATTACHMENT_READ | access::COLOR_ATTACHMENT_WRITE,
            LoadOp::Load,
        );
        test.draw(3, 4, vec![color_read_write(1, layout)]);
        test.end_rendering();
        test.submit().to_vec()
    }

    #[test]
    fn begin_draw_storage_end_begin_draw_end() {
        for_each_local_read(|local_read| {
            let log = storage_scope_test(local_read, false);
            assert_eq!(log.len(), 12, "{log:#?}");
            assert_kinds(&log, &[
                "pipeline_barrier", "pipeline_barrier", "begin_rendering", "set_viewport",
                "set_scissor", "bind_pipeline", "draw", "end_rendering", "pipeline_barrier",
                "begin_rendering", "draw", "end_rendering",
            ]);
            assert!(log[1].contains("new_layout=VK_IMAGE_LAYOUT_GENERAL"));
            assert!(log[8].contains("old_layout=VK_IMAGE_LAYOUT_GENERAL"));
        });
    }

    #[test]
    fn begin_draw_storage_end_begin_draw_end_subresource() {
        for_each_local_read(|local_read| {
            let log = storage_scope_test(local_read, true);
            assert_eq!(log.len(), 13, "{log:#?}");
            assert_kinds(&log, &[
                "pipeline_barrier", "pipeline_barrier", "begin_rendering", "set_viewport",
                "set_scissor", "bind_pipeline", "draw", "end_rendering", "pipeline_barrier",
                "pipeline_barrier", "begin_rendering", "draw", "end_rendering",
            ]);
            assert!(log[8].contains("old_layout=VK_IMAGE_LAYOUT_GENERAL"));
            assert!(log[9].contains(&format!(
                "old_layout={}",
                attachment_layout(local_read)
            )));
        });
    }

    #[test]
    fn begin_draw_storage_dispatch_begin_draw_end_subresource() {
        for_each_local_read(|local_read| {
            let mut test = VkRenderGraphTest::new(local_read);
            test.add_image(1, true);
            test.add_view(2, 1);
            test.add_buffer(5);
            test.add_buffer(6);
            let layout = test.color_attachment_layout();
            test.begin_rendering(
                2,
                access::COLOR_ATTACHMENT_READ | access::COLOR_ATTACHMENT_WRITE,
                LoadOp::DontCare,
            );
            test.draw(3, 4, vec![storage_image(1, ASPECT_COLOR)]);
            test.copy_buffer(5, 6, vec![(0, 0, 16)]);
            test.begin_rendering(
                2,
                access::COLOR_ATTACHMENT_READ | access::COLOR_ATTACHMENT_WRITE,
                LoadOp::Load,
            );
            test.draw(3, 4, vec![color_read_write(1, layout)]);
            test.end_rendering();
            let log = test.submit().to_vec();
            assert_eq!(log.len(), 14, "{log:#?}");
            assert!(log[0].starts_with("copy_buffer"), "{log:#?}");
            assert!(log[1].contains("old_layout=VK_IMAGE_LAYOUT_UNDEFINED"));
            assert!(log[1].contains(&format!("new_layout={}", attachment_layout(local_read))));
            assert!(log[2].contains("new_layout=VK_IMAGE_LAYOUT_GENERAL"));
            assert!(log[3].starts_with("begin_rendering"));
            assert!(log[8].starts_with("end_rendering"));
            assert!(log[9].contains("old_layout=VK_IMAGE_LAYOUT_GENERAL"));
            assert!(log[10].contains(&format!("old_layout={}", attachment_layout(local_read))));
            assert!(!log[10].contains("VK_IMAGE_LAYOUT_GENERAL"));
            assert!(log[13].starts_with("end_rendering"));
        });
    }

    #[test]
    fn begin_draw_storage_end_begin_draw_restart_depth() {
        for_each_local_read(|local_read| {
            let mut test = VkRenderGraphTest::new(local_read);
            test.add_image(1, false);
            test.add_view(2, 1);
            test.begin_rendering_depth(
                2,
                access::DEPTH_STENCIL_ATTACHMENT_WRITE,
                LoadOp::DontCare,
            );
            test.draw(3, 4, vec![storage_image(1, ASPECT_DEPTH)]);
            test.end_rendering();
            test.begin_rendering_depth(
                2,
                access::DEPTH_STENCIL_ATTACHMENT_READ,
                LoadOp::Load,
            );
            test.draw(
                3,
                4,
                vec![Link::image(
                    1,
                    access::DEPTH_STENCIL_ATTACHMENT_WRITE,
                    Layout::DepthAttachmentOptimal,
                    ASPECT_DEPTH,
                )],
            );
            test.end_rendering();
            let log = test.submit().to_vec();
            let first_end = log.iter().position(|e| e.starts_with("end_rendering")).unwrap();
            assert!(
                log[first_end..].iter().any(|entry| {
                    entry.starts_with("pipeline_barrier")
                        && entry.contains("old_layout=VK_IMAGE_LAYOUT_GENERAL")
                        && entry.contains("new_layout=VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_OPTIMAL")
                }),
                "{log:#?}"
            );
        });
    }
}
