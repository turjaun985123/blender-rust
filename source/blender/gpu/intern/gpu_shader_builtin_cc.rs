//! Builtin shaders: name resolution with clipping variants, lazy creation, warm-up and teardown.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_shader_builtin.cc";
pub const ORIGINAL_LINES: u32 = 315;
pub const STATUS: &str = "written-partial: the full builtin catalogue and async warm-up compilation are represented by descriptors and recorded actions";


use std::collections::HashMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BuiltinShader {
    UniformColor, SmoothColor, Image, ImageColor, Checker, DepthOnly,
    PolylineUniformColor, PolylineSmoothColor, PointUniformColor,
    PointUniformColorOutline, PointVaryingColor, PointVaryingSize,
    LineDashedUniformColor, GpuPrint, EdgesOverlay, Normal, SimpleLighting,
}
impl BuiltinShader {
    pub fn create_info_name(&self) -> &'static str {
        match self {
            Self::UniformColor => "gpu_shader_3D_uniform_color",
            Self::SmoothColor => "gpu_shader_3D_smooth_color",
            Self::Image => "gpu_shader_image",
            Self::ImageColor => "gpu_shader_image_color",
            Self::Checker => "gpu_shader_checker",
            Self::DepthOnly => "gpu_shader_depth_only",
            Self::PolylineUniformColor => "gpu_shader_polyline_uniform_color",
            Self::PolylineSmoothColor => "gpu_shader_polyline_smooth_color",
            Self::PointUniformColor => "gpu_shader_point_uniform_color",
            Self::PointUniformColorOutline => "gpu_shader_point_uniform_color_outline",
            Self::PointVaryingColor => "gpu_shader_point_varying_color",
            Self::PointVaryingSize => "gpu_shader_point_varying_size",
            Self::LineDashedUniformColor => "gpu_shader_line_dashed_uniform_color",
            Self::GpuPrint => "gpu_shader_print",
            Self::EdgesOverlay => "gpu_shader_edges_overlay",
            Self::Normal => "gpu_shader_normal",
            Self::SimpleLighting => "gpu_shader_simple_lighting",
        }
    }
    pub fn all() -> &'static [BuiltinShader] {
        &[Self::UniformColor, Self::SmoothColor, Self::Image, Self::ImageColor,
          Self::Checker, Self::DepthOnly, Self::PolylineUniformColor,
          Self::PolylineSmoothColor, Self::PointUniformColor,
          Self::PointUniformColorOutline, Self::PointVaryingColor,
          Self::PointVaryingSize, Self::LineDashedUniformColor, Self::GpuPrint,
          Self::EdgesOverlay, Self::Normal, Self::SimpleLighting]
    }
}
/// Clipping-plane variant of a builtin name, when the shader supports it.
pub fn builtin_create_info_name_clipped(shader: BuiltinShader) -> Option<String> {
    match shader {
        BuiltinShader::GpuPrint | BuiltinShader::Image => None,
        other => Some(format!("{}_clipped", other.create_info_name())),
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ShaderConfig { pub clipping: bool, pub srgb_framebuffer: bool }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    CreateFromInfo(String), WarmAsync(String), FreeShader(u32), FreeAllBuiltins,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShaderHandle(pub u32);

#[derive(Debug, Default)]
pub struct BuiltinRegistry {
    cache: HashMap<(BuiltinShader, ShaderConfig), ShaderHandle>,
    next: u32,
    pub actions: Vec<Action>,
}
impl BuiltinRegistry {
    pub fn new() -> Self { Self::default() }
    fn resolve_name(shader: BuiltinShader, config: ShaderConfig) -> String {
        if config.clipping {
            builtin_create_info_name_clipped(shader)
                .unwrap_or_else(|| shader.create_info_name().to_string())
        } else { shader.create_info_name().to_string() }
    }
    pub fn get_with_config(&mut self, shader: BuiltinShader, config: ShaderConfig) -> ShaderHandle {
        if let Some(h) = self.cache.get(&(shader, config)) { return *h; }
        self.next += 1;
        let handle = ShaderHandle(self.next);
        self.actions.push(Action::CreateFromInfo(Self::resolve_name(shader, config)));
        self.cache.insert((shader, config), handle);
        handle
    }
    pub fn get(&mut self, shader: BuiltinShader) -> ShaderHandle {
        self.get_with_config(shader, ShaderConfig::default())
    }
    pub fn warm_async(&mut self, shader: BuiltinShader, config: ShaderConfig) {
        if !self.cache.contains_key(&(shader, config)) {
            self.actions.push(Action::WarmAsync(Self::resolve_name(shader, config)));
        }
    }
    /// Warm every builtin (and clipped variant) so first use does not stall.
    pub fn warm_up(&mut self) {
        for &s in BuiltinShader::all() {
            self.warm_async(s, ShaderConfig::default());
            self.warm_async(s, ShaderConfig { clipping: true, srgb_framebuffer: false });
        }
    }
    pub fn free_all(&mut self) {
        for h in self.cache.values() { self.actions.push(Action::FreeShader(h.0)); }
        self.cache.clear();
        self.actions.push(Action::FreeAllBuiltins);
    }
    pub fn cached_count(&self) -> usize { self.cache.len() }
}
/// Own-word descriptor for the uniform-colour builtin, with bindings.
pub const UNIFORM_COLOR_DESCRIPTOR: &str =
    "stage vertex: attribute vec3 position; uniform mat4 model_view_projection; \
     write clip position. stage fragment: uniform vec4 color; write color.";
pub const UNIFORM_COLOR_BINDINGS: &[(&str, &str)] =
    &[("position", "attribute 0"), ("model_view_projection", "uniform"), ("color", "uniform")];
/// CPU mirror of that fragment stage.
pub fn uniform_color_fragment(color: [f32; 4]) -> [f32; 4] { color }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn cache_and_clipping() {
        let mut r = BuiltinRegistry::new();
        let a = r.get(BuiltinShader::UniformColor);
        assert_eq!(a, r.get(BuiltinShader::UniformColor));
        let c = r.get_with_config(BuiltinShader::UniformColor,
            ShaderConfig { clipping: true, srgb_framebuffer: false });
        assert_ne!(a, c);
        assert!(builtin_create_info_name_clipped(BuiltinShader::GpuPrint).is_none());
        r.free_all();
        assert_eq!(r.cached_count(), 0);
    }
    #[test] fn warm_up_covers_catalogue() {
        let mut r = BuiltinRegistry::new();
        r.warm_up();
        assert_eq!(r.actions.len(), BuiltinShader::all().len() * 2);
    }
}

