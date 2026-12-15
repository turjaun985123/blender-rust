//! Conversion of `source/blender/render/hydra/render_task_delegate.hh`:
//! RenderTaskParams data source, RenderTaskDelegate (HdxRenderTask prim
//! + AOV render buffers) and GPURenderTaskDelegate (framebuffer-backed
//! color/depth textures) class layouts.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/render/hydra/render_task_delegate.hh";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str =
    "written-partial: pxr Hd data sources/buffers and GPU textures are stand-ins";

#[derive(Clone, Debug, PartialEq)]
pub struct AovBinding {
    pub aov_name: String,
    pub render_buffer_id: String,
    pub clear_value: [f32; 4],
}

#[derive(Clone, Debug, PartialEq)]
pub struct RenderTaskParams {
    pub camera: String,
    pub viewport: [f64; 4],
    pub aov_bindings: Vec<AovBinding>,
    pub enable_lighting: bool,
    pub alpha_threshold: f32,
    pub use_aov_multi_sample: bool,
}
impl Default for RenderTaskParams {
    fn default() -> Self {
        RenderTaskParams { camera: String::new(), viewport: [0.0; 4],
            aov_bindings: Vec::new(), enable_lighting: true,
            alpha_threshold: 0.1, use_aov_multi_sample: false }
    }
}

/// Constant typed data source: no contributing sample times.
#[derive(Clone, Debug, Default)]
pub struct RenderTaskParamsDataSource {
    pub params: RenderTaskParams,
}
impl RenderTaskParamsDataSource {
    pub fn get_typed_value(&self) -> RenderTaskParams { self.params.clone() }
    pub fn contributing_sample_times(&self) -> Option<Vec<f64>> { None }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HdFormat {
    Invalid, Float32, Float32Vec2, Float32Vec3, Float32Vec4,
    Float16, Float16Vec2, Float16Vec3, Float16Vec4,
    Int32, UNorm8Vec4,
}
impl HdFormat {
    pub fn component_count(self) -> usize {
        use HdFormat::*;
        match self {
            Invalid => 0,
            Float32 | Float16 | Int32 => 1,
            Float32Vec2 | Float16Vec2 => 2,
            Float32Vec3 | Float16Vec3 => 3,
            Float32Vec4 | Float16Vec4 | UNorm8Vec4 => 4,
        }
    }
    pub fn is_float32(self) -> bool {
        matches!(self, HdFormat::Float32 | HdFormat::Float32Vec2
                 | HdFormat::Float32Vec3 | HdFormat::Float32Vec4)
    }
    pub fn is_float16(self) -> bool {
        matches!(self, HdFormat::Float16 | HdFormat::Float16Vec2
                 | HdFormat::Float16Vec3 | HdFormat::Float16Vec4)
    }
    /// Only float AOVs are supported by the delegate.
    pub fn is_supported_aov(self) -> bool { self.is_float32() || self.is_float16() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderBufferDescriptor {
    pub dimensions: [i32; 3],
    pub format: HdFormat,
    pub multi_sampled: bool,
}

#[derive(Clone, Debug)]
pub struct RenderTaskDelegateState {
    pub base_id: String,
    pub task_id: String,
    pub params: RenderTaskParams,
    pub buffer_descriptors: HashMap<String, RenderBufferDescriptor>,
}
impl RenderTaskDelegateState {
    pub fn new(base_id: &str) -> Self {
        RenderTaskDelegateState { base_id: base_id.into(),
            task_id: format!("{base_id}/task"),
            params: RenderTaskParams::default(),
            buffer_descriptors: HashMap::new() }
    }
    pub fn buffer_id(&self, aov_key: &str) -> String {
        format!("{}/aov_{aov_key}", self.base_id)
    }
    pub fn viewport_size(&self) -> [i32; 2] {
        [(self.params.viewport[2] - self.params.viewport[0]) as i32,
         (self.params.viewport[3] - self.params.viewport[1]) as i32]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuTextureFormat { SFloat32x4, SFloat32Depth }

#[derive(Clone, Debug, Default)]
pub struct GpuRenderTaskDelegateState {
    pub has_framebuffer: bool,
    pub tex_color: Option<(i32, i32, GpuTextureFormat)>,
    pub tex_depth: Option<(i32, i32, GpuTextureFormat)>,
    pub vao: u32,
    pub bound: bool,
}
impl GpuRenderTaskDelegateState {
    pub fn texture_for_aov(&self, aov_key: &str)
                           -> Option<(i32, i32, GpuTextureFormat)> {
        match aov_key {
            "color" => self.tex_color,
            "depth" => self.tex_depth,
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formats_and_ids() {
        assert_eq!(HdFormat::Float32Vec4.component_count(), 4);
        assert!(HdFormat::Float16Vec4.is_supported_aov());
        assert!(!HdFormat::UNorm8Vec4.is_supported_aov());
        let s = RenderTaskDelegateState::new("/renderTask");
        assert_eq!(s.task_id, "/renderTask/task");
        assert_eq!(s.buffer_id("color"), "/renderTask/aov_color");
        assert_eq!(s.params.alpha_threshold, 0.1);
        assert!(!s.params.use_aov_multi_sample);
    }
}
