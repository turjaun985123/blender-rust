//! Pipeline binding data and command recording.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/render_graph/nodes/vk_pipeline_data.cc";
pub const ORIGINAL_LINES: u32 = 136;
pub const STATUS: &str = "written-partial: Vulkan handles and vertex-input pool are stand-ins; bind-on-change logic is preserved";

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

pub fn vk_pipeline_dynamic_graphics_build_commands(
    command_buffer: &mut CommandBuffer, graphics: &VkPipelineDataGraphics,
    r_bound_pipelines: &mut VkBoundPipelines) {
    if assign_if_different(&mut r_bound_pipelines.graphics.viewport_state, &graphics.viewport) {
        command_buffer.record("set_viewport");
        command_buffer.record("set_scissor");
    }
    if assign_if_different(&mut r_bound_pipelines.graphics.line_width, &graphics.line_width)
        && graphics.line_width.is_some() {
        command_buffer.record("set_line_width");
    }
    if assign_if_different(&mut r_bound_pipelines.graphics.stencil_state, &graphics.stencil_state)
        && graphics.stencil_state.is_some() {
        command_buffer.record("set_stencil_compare_mask");
        command_buffer.record("set_stencil_write_mask");
        command_buffer.record("set_stencil_reference");
    }
    if assign_if_different(&mut r_bound_pipelines.graphics.front_face, &graphics.front_face)
        && graphics.front_face.is_some() {
        command_buffer.record("set_front_face");
    }
    if assign_if_different(&mut r_bound_pipelines.graphics.vertex_input_description,
                           &graphics.vertex_input_description)
        && graphics.vertex_input_description.is_some() {
        command_buffer.record("set_vertex_input");
    }
}
pub fn vk_pipeline_data_build_commands(
    command_buffer: &mut CommandBuffer, pipeline_data: &VkPipelineData,
    storage_push_constants: &[u8], r_bound_pipeline: &mut VkBoundPipeline,
    _bind_point: u32, _stage_flags: u32) {
    if assign_if_different(&mut r_bound_pipeline.vk_pipeline, &pipeline_data.vk_pipeline) {
        command_buffer.record("bind_pipeline");
    }
    let descriptor_changed = assign_if_different(
        &mut r_bound_pipeline.vk_descriptor_set, &pipeline_data.vk_descriptor_set);
    let layout_changed = assign_if_different(
        &mut r_bound_pipeline.vk_pipeline_layout, &pipeline_data.vk_pipeline_layout);
    if (descriptor_changed || layout_changed) && r_bound_pipeline.vk_descriptor_set != 0 {
        command_buffer.record("bind_descriptor_sets");
    }
    if !pipeline_data.push_constants_range.is_empty() {
        let start = pipeline_data.push_constants_range.start as usize;
        let size = pipeline_data.push_constants_range.size as usize;
        let _slice = &storage_push_constants[start..start + size];
        command_buffer.record("push_constants");
    }
}
pub fn vk_index_buffer_binding_build_links(links: &mut Links, binding: &VkIndexBufferBinding) {
    links.buffers.push((binding.buffer.resource_handle, "VK_ACCESS_INDEX_READ_BIT"));
}
pub fn vk_index_buffer_binding_build_commands(
    command_buffer: &mut CommandBuffer, binding: &VkIndexBufferBinding,
    r_bound: &mut VkIndexBufferBinding) {
    if assign_if_different(r_bound, binding) {
        command_buffer.record("bind_index_buffer");
    }
}
pub fn vk_vertex_buffer_bindings_build_links(links: &mut Links, bindings: &VkVertexBufferBindings) {
    for handle in &bindings.resource_handles[..bindings.buffer_count as usize] {
        links.buffers.push((*handle, "VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT"));
    }
}
pub fn vk_vertex_buffer_bindings_build_commands(
    command_buffer: &mut CommandBuffer, bindings: &VkVertexBufferBindings,
    r_bound: &mut VkVertexBufferBindings) {
    if assign_if_different(r_bound, bindings) && r_bound.buffer_count != 0 {
        command_buffer.record("bind_vertex_buffers");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn binds_only_on_change() {
        let mut cb = CommandBuffer::default();
        let mut bound = VkBoundPipeline::default();
        let data = VkPipelineData { vk_pipeline: 7, vk_pipeline_layout: 8,
            vk_descriptor_set: 9, push_constants_range: IndexRange { start: 0, size: 4 } };
        vk_pipeline_data_build_commands(&mut cb, &data, &[0; 16], &mut bound, 0, 0);
        assert_eq!(cb.commands, ["bind_pipeline", "bind_descriptor_sets", "push_constants"]);
        cb.commands.clear();
        vk_pipeline_data_build_commands(&mut cb, &data, &[0; 16], &mut bound, 0, 0);
        assert_eq!(cb.commands, ["push_constants"]);
    }
}
