//! Graphical pipeline description used to pre-compile pipeline variants during shader creation.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_shader_create_info_pipeline.hh";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written";


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimitiveType { Points, Lines, LineStrip, Tris, TriStrip, TriFan, LinesAdjacency, TrisAdjacency }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureFormat { None, Rgba8, Rgba16Float, Rgba32Float, Depth16, Depth24, Depth32Float, Stencil8, Depth24Stencil8 }
impl TextureFormat {
    pub fn is_depth(&self) -> bool {
        matches!(self, Self::Depth16 | Self::Depth24 | Self::Depth32Float | Self::Depth24Stencil8)
    }
    pub fn is_stencil(&self) -> bool {
        matches!(self, Self::Stencil8 | Self::Depth24Stencil8)
    }
    pub fn is_color(&self) -> bool { !self.is_depth() && !self.is_stencil() && *self != Self::None }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuState {
    pub write_mask: u32, pub blend: u32, pub culling_test: u32,
    pub depth_test: u32, pub stencil_test: u32, pub stencil_op: u32,
    pub provoking_vert: u32,
}
pub const WRITE_COLOR: u32 = 0b1111;
#[derive(Clone, Debug, PartialEq)]
pub enum SpecializationValue { Bool(bool), Int(i32), Uint(u32), Float(f32) }

#[derive(Clone, Debug, PartialEq)]
pub struct PipelineState {
    pub specialization_constants: Vec<SpecializationValue>,
    pub primitive: PrimitiveType,
    pub state: GpuState,
    pub viewport_count: u32,
    pub depth_format: TextureFormat,
    pub stencil_format: TextureFormat,
    pub color_formats: Vec<TextureFormat>,
}
impl Default for PipelineState {
    fn default() -> Self {
        Self { specialization_constants: Vec::new(), primitive: PrimitiveType::Tris,
            state: GpuState { write_mask: WRITE_COLOR, ..GpuState::default() },
            viewport_count: 1, depth_format: TextureFormat::None,
            stencil_format: TextureFormat::None, color_formats: Vec::new() }
    }
}
impl PipelineState {
    pub fn new() -> Self { Self::default() }
    pub fn state(mut self, write_mask: u32, blend: u32, culling_test: u32,
                 depth_test: u32, stencil_test: u32, stencil_op: u32,
                 provoking_vert: u32) -> Self {
        self.state = GpuState { write_mask, blend, culling_test, depth_test,
            stencil_test, stencil_op, provoking_vert };
        self
    }
    pub fn primitive(mut self, primitive: PrimitiveType) -> Self {
        self.primitive = primitive; self
    }
    pub fn viewports(mut self, count: u32) -> Self { self.viewport_count = count.max(1); self }
    pub fn add_specialization_constant(mut self, value: SpecializationValue) -> Self {
        self.specialization_constants.push(value); self
    }
    pub fn depth_format(mut self, format: TextureFormat) -> Result<Self, String> {
        if !format.is_depth() { return Err("depth format has no depth component".into()); }
        self.depth_format = format; Ok(self)
    }
    pub fn stencil_format(mut self, format: TextureFormat) -> Result<Self, String> {
        if !format.is_stencil() { return Err("stencil format has no stencil component".into()); }
        self.stencil_format = format; Ok(self)
    }
    pub fn color_format(mut self, format: TextureFormat) -> Result<Self, String> {
        if !format.is_color() { return Err("color format must not be depth/stencil".into()); }
        self.color_formats.push(format); Ok(self)
    }
    pub fn attachment_count(&self) -> usize {
        self.color_formats.len()
            + usize::from(self.depth_format != TextureFormat::None)
            + usize::from(self.stencil_format != TextureFormat::None)
    }
    /// Stable key for pipeline-cache lookups.
    pub fn cache_key(&self) -> String {
        format!("{:?}|{:?}|{}|{:?}|{:?}|{:?}|{}",
            self.primitive, self.state, self.viewport_count,
            self.depth_format, self.stencil_format, self.color_formats,
            self.specialization_constants.len())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn format_validation() {
        assert!(PipelineState::new().depth_format(TextureFormat::Rgba8).is_err());
        assert!(PipelineState::new().color_format(TextureFormat::Depth24).is_err());
        let p = PipelineState::new().depth_format(TextureFormat::Depth24Stencil8).unwrap()
            .color_format(TextureFormat::Rgba8).unwrap();
        assert_eq!(p.attachment_count(), 2);
    }
    #[test] fn defaults() {
        let p = PipelineState::new();
        assert_eq!(p.state.write_mask, WRITE_COLOR);
        assert_eq!(p.viewport_count, 1);
    }
}

