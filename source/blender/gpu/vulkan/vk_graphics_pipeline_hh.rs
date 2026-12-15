//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_graphics_pipeline.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_graphics_pipeline.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 750;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: create-info structs modelled as plain data; no VkGraphicsPipelineCreateInfo assembly for FFI";

/// Which pipeline-library parts a build covers
/// (VkGraphicsPipelineLibraryFlagBitsEXT values).
pub mod library_flags {
    pub const VERTEX_INPUT: u32 = 0x1;
    pub const PRE_RASTERIZATION_SHADERS: u32 = 0x2;
    pub const FRAGMENT_SHADER: u32 = 0x4;
    pub const FRAGMENT_OUTPUT: u32 = 0x8;
}
/// Dynamic states (VkDynamicState values).
pub mod dynamic_state {
    pub const VIEWPORT: u32 = 0;
    pub const SCISSOR: u32 = 1;
    pub const LINE_WIDTH: u32 = 2;
    pub const DEPTH_BIAS: u32 = 3;
    pub const BLEND_CONSTANTS: u32 = 4;
    pub const DEPTH_BOUNDS: u32 = 5;
    pub const STENCIL_COMPARE_MASK: u32 = 6;
    pub const STENCIL_WRITE_MASK: u32 = 7;
    pub const STENCIL_REFERENCE: u32 = 8;
    pub const VERTEX_INPUT: u32 = 1_000_352_000;
}
/// Primitive topologies (VkPrimitiveTopology values).
pub mod topology {
    pub const POINT_LIST: u32 = 0;
    pub const LINE_LIST: u32 = 1;
    pub const LINE_STRIP: u32 = 2;
    pub const TRIANGLE_LIST: u32 = 3;
    pub const TRIANGLE_STRIP: u32 = 4;
    pub const TRIANGLE_FAN: u32 = 5;
    pub const LINE_LIST_WITH_ADJACENCY: u32 = 6;
    pub const TRIANGLE_LIST_WITH_ADJACENCY: u32 = 8;
    pub const PATCH_LIST: u32 = 10;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VertexBinding { pub binding: u32, pub stride: u32, pub input_rate: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VertexAttribute { pub location: u32, pub binding: u32, pub format: u32, pub offset: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShaderStageInfo { pub stage_flags: u32, pub module: u64, pub specialization_count: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpecializationMapEntry { pub constant_id: u32, pub offset: u32, pub size: usize }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RasterizationState {
    pub depth_clamp: bool, pub discard: bool, pub polygon_mode: u32,
    pub cull_mode: u32, pub front_face: u32, pub depth_bias: bool,
    pub line_width: f32,
}
impl Default for RasterizationState {
    fn default() -> Self {
        Self { depth_clamp: false, discard: false, polygon_mode: 0, cull_mode: 0,
               front_face: 0, depth_bias: false, line_width: 1.0 }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DepthStencilState {
    pub depth_test: bool, pub depth_write: bool, pub depth_compare_op: u32,
    pub stencil_test: bool, pub depth_bounds_test: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ColorBlendAttachment {
    pub blend_enable: bool, pub src_color: u32, pub dst_color: u32, pub color_op: u32,
    pub src_alpha: u32, pub dst_alpha: u32, pub alpha_op: u32, pub write_mask: u32,
}

/// Builder grouping every sub-struct of a graphics pipeline creation.
#[derive(Clone, Debug, Default)]
pub struct VkGraphicsPipelineCreateInfoBuilder {
    pub library_flags: u32,
    pub stages: Vec<ShaderStageInfo>,
    pub specialization_entries: Vec<SpecializationMapEntry>,
    pub specialization_data: Vec<u8>,
    pub topology: u32,
    pub primitive_restart: bool,
    pub vertex_bindings: Vec<VertexBinding>,
    pub vertex_attributes: Vec<VertexAttribute>,
    pub rasterization: RasterizationState,
    pub dynamic_states: Vec<u32>,
    pub viewport_count: u32,
    pub scissor_count: u32,
    pub depth_stencil: DepthStencilState,
    pub sample_count: u32,
    pub alpha_to_coverage: bool,
    pub blend_attachments: Vec<ColorBlendAttachment>,
    pub color_attachment_formats: Vec<u32>,
    pub depth_attachment_format: u32,
    pub stencil_attachment_format: u32,
    pub layout: u64,
    pub libraries: Vec<u64>,
}
impl VkGraphicsPipelineCreateInfoBuilder {
    pub fn build_full(&mut self) {
        self.library_flags = 0;
        self.build_dynamic_state();
    }
    pub fn build_vertex_input_lib(&mut self) {
        self.library_flags = library_flags::VERTEX_INPUT;
        self.build_dynamic_state_for_vertex_input();
    }
    pub fn build_shaders_lib(&mut self) {
        self.library_flags = library_flags::PRE_RASTERIZATION_SHADERS
            | library_flags::FRAGMENT_SHADER;
    }
    pub fn build_fragment_output_lib(&mut self) {
        self.library_flags = library_flags::FRAGMENT_OUTPUT;
    }
    pub fn build_shader_stages(&mut self, stages: Vec<ShaderStageInfo>) { self.stages = stages; }
    pub fn build_specialization_constants(&mut self, entries: Vec<SpecializationMapEntry>, data: Vec<u8>) {
        self.specialization_entries = entries;
        self.specialization_data = data;
    }
    pub fn build_multisample_state(&mut self, samples: u32, alpha_to_coverage: bool) {
        self.sample_count = samples.max(1);
        self.alpha_to_coverage = alpha_to_coverage;
    }
    pub fn build_viewport_state(&mut self, viewports: u32, scissors: u32) {
        self.viewport_count = viewports;
        self.scissor_count = scissors;
    }
    pub fn build_input_assembly_state(&mut self, topology: u32, restart: bool) {
        self.topology = topology;
        self.primitive_restart = restart;
    }
    pub fn build_vertex_input_state(&mut self, b: Vec<VertexBinding>, a: Vec<VertexAttribute>) {
        self.vertex_bindings = b;
        self.vertex_attributes = a;
    }
    pub fn build_rasterization_state(&mut self, state: RasterizationState) {
        self.rasterization = state;
    }
    pub fn build_dynamic_state(&mut self) {
        self.dynamic_states = vec![
            dynamic_state::VIEWPORT, dynamic_state::SCISSOR,
            dynamic_state::LINE_WIDTH, dynamic_state::DEPTH_BIAS,
            dynamic_state::BLEND_CONSTANTS, dynamic_state::STENCIL_COMPARE_MASK,
            dynamic_state::STENCIL_WRITE_MASK, dynamic_state::STENCIL_REFERENCE,
        ];
    }
    pub fn build_dynamic_state_for_vertex_input(&mut self) {
        self.dynamic_states = vec![dynamic_state::VERTEX_INPUT];
    }
    pub fn build_depth_stencil_state(&mut self, state: DepthStencilState) {
        self.depth_stencil = state;
    }
    pub fn build_dynamic_rendering(&mut self, color: Vec<u32>, depth: u32, stencil: u32) {
        self.color_attachment_formats = color;
        self.depth_attachment_format = depth;
        self.stencil_attachment_format = stencil;
    }
    pub fn build_color_blend_attachment_states(&mut self, count: usize, template: ColorBlendAttachment) {
        self.blend_attachments = vec![template; count];
    }
    /// Consistency checks a creation call would rely on.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.library_flags == 0 && self.stages.is_empty() && self.libraries.is_empty() {
            return Err("full pipeline needs shader stages");
        }
        if self.blend_attachments.len() > self.color_attachment_formats.len()
            && !self.color_attachment_formats.is_empty() {
            return Err("more blend attachments than color formats");
        }
        if self.sample_count != 0 && !self.sample_count.is_power_of_two() {
            return Err("sample count must be a power of two");
        }
        Ok(())
    }
    pub fn is_library(&self) -> bool { self.library_flags != 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builder_modes() {
        let mut b = VkGraphicsPipelineCreateInfoBuilder::default();
        b.build_vertex_input_lib();
        assert!(b.is_library());
        assert_eq!(b.dynamic_states, vec![dynamic_state::VERTEX_INPUT]);
        b.build_full();
        assert!(!b.is_library());
        assert!(b.validate().is_err());
        b.build_shader_stages(vec![ShaderStageInfo { stage_flags: 1, module: 9, specialization_count: 0 }]);
        assert!(b.validate().is_ok());
    }
}
