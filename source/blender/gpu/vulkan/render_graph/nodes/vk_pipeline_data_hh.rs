//! Pipeline binding data structures.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/nodes/vk_pipeline_data.hh";
pub const ORIGINAL_LINES: u32 = 243;
pub const STATUS: &str = "written-partial: Vulkan handle types are stand-in u64s; layouts and equality/reset semantics preserved";

pub const GPU_MAX_VIEWPORTS: usize = 16;
pub const MAX_VERTEX_BUFFERS: usize = 16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StencilState { pub compare_mask: u8, pub reference: u8, pub write_mask: u8 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexRange { pub start: i64, pub size: i64 }
impl IndexRange { pub fn is_empty(&self) -> bool { self.size <= 0 } }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkPipelineData {
    pub vk_pipeline: u64,
    pub vk_pipeline_layout: u64,
    pub vk_descriptor_set: u64,
    pub push_constants_range: IndexRange,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VkViewportData {
    pub viewports: Vec<[f32; 6]>,
    pub scissors: Vec<[i32; 4]>,
}
impl VkViewportData {
    pub fn reset(&mut self) { self.viewports.clear(); self.scissors.clear(); }
    pub fn assign_from(&mut self, other: &Self) {
        self.viewports.clone_from(&other.viewports);
        self.scissors.clone_from(&other.scissors);
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VkPipelineDataGraphics {
    pub pipeline_data: VkPipelineData,
    pub viewport: VkViewportData,
    pub vertex_input_description: Option<u64>,
    pub line_width: Option<f32>,
    pub stencil_state: Option<StencilState>,
    pub front_face: Option<u32>,
}
impl VkPipelineDataGraphics {
    pub fn reset(&mut self) { *self = Self::default(); }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkBoundPipeline {
    pub vk_pipeline: u64,
    pub vk_descriptor_set: u64,
    pub vk_pipeline_layout: u64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceWithHandle { pub resource_handle: u64, pub vk_handle: u64 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkIndexBufferBinding {
    pub buffer: ResourceWithHandle,
    pub index_type: u32,
}
#[derive(Clone, Debug)]
pub struct VkVertexBufferBindings {
    pub buffer_count: u32,
    pub resource_handles: [u64; MAX_VERTEX_BUFFERS],
    pub buffer: [u64; MAX_VERTEX_BUFFERS],
    pub offset: [u64; MAX_VERTEX_BUFFERS],
}
impl Default for VkVertexBufferBindings {
    fn default() -> Self {
        Self { buffer_count: 0, resource_handles: [0; MAX_VERTEX_BUFFERS],
               buffer: [0; MAX_VERTEX_BUFFERS], offset: [0; MAX_VERTEX_BUFFERS] }
    }
}
impl PartialEq for VkVertexBufferBindings {
    fn eq(&self, other: &Self) -> bool {
        let n = self.buffer_count as usize;
        self.buffer_count == other.buffer_count
            && self.buffer[..n] == other.buffer[..n]
            && self.offset[..n] == other.offset[..n]
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VkBoundGraphics {
    pub pipeline: VkBoundPipeline,
    pub index_buffer: VkIndexBufferBinding,
    pub vertex_buffers: VkVertexBufferBindings,
    pub viewport_state: VkViewportData,
    pub line_width: Option<f32>,
    pub stencil_state: Option<StencilState>,
    pub front_face: Option<u32>,
    pub vertex_input_description: Option<u64>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VkBoundPipelines {
    pub compute: VkBoundPipeline,
    pub graphics: VkBoundGraphics,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandBuffer { pub commands: Vec<&'static str> }
impl CommandBuffer { pub fn record(&mut self, name: &'static str) { self.commands.push(name); } }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Links { pub buffers: Vec<(u64, &'static str)> }

fn assign_if_different<T: PartialEq + Clone>(dst: &mut T, src: &T) -> bool {
    if dst == src { false } else { *dst = src.clone(); true }
}

pub const BUILD_COMMAND_FUNCTIONS: &[&str] = &[
    "vk_pipeline_dynamic_graphics_build_commands",
    "vk_pipeline_data_build_commands",
    "vk_index_buffer_binding_build_links",
    "vk_index_buffer_binding_build_commands",
    "vk_vertex_buffer_bindings_build_links",
    "vk_vertex_buffer_bindings_build_commands",
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reset_and_equality() {
        let mut graphics = VkPipelineDataGraphics::default();
        graphics.line_width = Some(2.0);
        graphics.reset();
        assert_eq!(graphics.line_width, None);
        let mut a = VkVertexBufferBindings::default();
        a.buffer_count = 1; a.buffer[0] = 5;
        let mut b = a.clone(); b.buffer[3] = 99;
        assert_eq!(a, b); // entries past buffer_count are ignored
    }
}
