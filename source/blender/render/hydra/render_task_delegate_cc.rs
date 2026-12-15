//! Conversion of `source/blender/render/hydra/render_task_delegate.cc`:
//! publishing the HdxRenderTask prim and its AOV render buffers, camera/
//! viewport sync, AOV add/read (float32 copy, float16 widening), and the
//! GPU variant backed by framebuffer color/depth textures. pxr/GPU
//! objects are stand-ins holding real pixel data; logic follows upstream.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/render/hydra/render_task_delegate.cc";
pub const ORIGINAL_LINES: u32 = 356;
pub const STATUS: &str =
    "written-partial: pxr scene index/render buffers and GPU framebuffer are stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HdFormat {
    Invalid, Float32, Float32Vec2, Float32Vec3, Float32Vec4,
    Float16, Float16Vec2, Float16Vec3, Float16Vec4, UNorm8Vec4,
}
impl HdFormat {
    pub fn components(self) -> usize {
        use HdFormat::*;
        match self {
            Invalid => 0,
            Float32 | Float16 => 1,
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
}

/// IEEE half -> float widening (Eigen::half conversion upstream).
pub fn half_to_float(h: u16) -> f32 {
    let sign = ((h >> 15) & 1) as u32;
    let exp = ((h >> 10) & 0x1f) as i32;
    let frac = (h & 0x3ff) as u32;
    let bits = if exp == 0 {
        if frac == 0 {
            sign << 31
        } else {
            // Subnormal: normalise.
            let mut e = -14i32;
            let mut f = frac;
            while f & 0x400 == 0 { f <<= 1; e -= 1; }
            f &= 0x3ff;
            (sign << 31) | (((e + 127) as u32) << 23) | (f << 13)
        }
    } else if exp == 31 {
        (sign << 31) | (0xff << 23) | (frac << 13)
    } else {
        (sign << 31) | (((exp - 15 + 127) as u32) << 23) | (frac << 13)
    };
    f32::from_bits(bits)
}

#[derive(Clone, Debug, Default)]
pub struct RenderBuffer {
    pub width: i32,
    pub height: i32,
    pub format: HdFormat,
    pub multi_sampled: bool,
    pub float_data: Vec<f32>,
    pub half_data: Vec<u16>,
    pub converged: bool,
}
impl Default for HdFormat {
    fn default() -> Self { HdFormat::Invalid }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AovDescriptor {
    pub format: HdFormat,
    pub multi_sampled: bool,
    pub clear_value: [f32; 4],
}
impl AovDescriptor {
    pub fn default_for(aov_key: &str) -> AovDescriptor {
        match aov_key {
            "color" => AovDescriptor { format: HdFormat::Float32Vec4,
                                       multi_sampled: false,
                                       clear_value: [0.0, 0.0, 0.0, 0.0] },
            "depth" => AovDescriptor { format: HdFormat::Float32,
                                       multi_sampled: false,
                                       clear_value: [1.0, 0.0, 0.0, 0.0] },
            _ => AovDescriptor { format: HdFormat::Invalid,
                                 multi_sampled: false,
                                 clear_value: [0.0; 4] },
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AovBinding {
    pub aov_name: String,
    pub render_buffer_id: String,
    pub clear_value: [f32; 4],
}

#[derive(Clone, Debug)]
pub struct RenderTaskDelegate {
    pub base_id: String,
    pub task_id: String,
    pub camera: String,
    pub viewport: [f64; 4],
    pub enable_lighting: bool,
    pub alpha_threshold: f32,
    pub use_aov_multi_sample: bool,
    pub aov_bindings: Vec<AovBinding>,
    pub buffers: HashMap<String, RenderBuffer>,
    /// Default AOV descriptors by token, as the delegate would report.
    pub aov_defaults: HashMap<String, AovDescriptor>,
    pub published_prims: Vec<String>,
    pub dirty_log: Vec<(String, &'static str)>,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub converged: bool,
}
impl RenderTaskDelegate {
    pub fn new(base_id: &str) -> Self {
        let mut d = RenderTaskDelegate {
            base_id: base_id.into(),
            task_id: format!("{base_id}/task"),
            camera: String::new(), viewport: [0.0; 4],
            enable_lighting: true, alpha_threshold: 0.1,
            // Disabled so Metal and OpenGL match in Storm tests.
            use_aov_multi_sample: false,
            aov_bindings: Vec::new(), buffers: HashMap::new(),
            aov_defaults: HashMap::new(), published_prims: Vec::new(),
            dirty_log: Vec::new(), errors: Vec::new(),
            warnings: Vec::new(), converged: false,
        };
        d.publish_task();
        d
    }
    fn publish_task(&mut self) {
        self.published_prims.push(self.task_id.clone());
    }
    fn dirty_task_params(&mut self) {
        self.dirty_log.push((self.task_id.clone(), "parameters"));
    }
    fn publish_buffer(&mut self, buf_id: &str) {
        if !self.published_prims.iter().any(|p| p == buf_id) {
            self.published_prims.push(buf_id.into());
        }
    }
    pub fn buffer_id(&self, aov_key: &str) -> String {
        format!("{}/aov_{aov_key}", self.base_id)
    }
    pub fn task(&self) -> &str { &self.task_id }
    pub fn set_camera(&mut self, camera_id: &str) {
        if self.camera == camera_id { return; }
        self.camera = camera_id.into();
        self.dirty_task_params();
    }
    pub fn is_converged(&self) -> bool { self.converged }
    pub fn viewport_size(&self) -> [i32; 2] {
        [(self.viewport[2] - self.viewport[0]) as i32,
         (self.viewport[3] - self.viewport[1]) as i32]
    }
    pub fn set_viewport(&mut self, viewport: [f64; 4]) {
        if self.viewport == viewport { return; }
        self.viewport = viewport;
        self.dirty_task_params();
        let [w, h] = self.viewport_size();
        let ids: Vec<String> = self.buffers.keys().cloned().collect();
        for id in ids {
            if let Some(buf) = self.buffers.get_mut(&id) {
                buf.width = w;
                buf.height = h;
                resize_buffer_data(buf);
            }
            self.publish_buffer(&id);
            self.dirty_log.push((id, "dimensions"));
        }
    }
    pub fn add_aov(&mut self, aov_key: &str) {
        let buf_id = self.buffer_id(aov_key);
        if self.buffers.contains_key(&buf_id) { return; }
        let desc = self.aov_defaults.get(aov_key).cloned()
            .unwrap_or_else(|| AovDescriptor::default_for(aov_key));
        if desc.format == HdFormat::Invalid {
            self.errors.push(format!("Invalid AOV: {aov_key}"));
            return;
        }
        if !desc.format.is_float32() && !desc.format.is_float16() {
            self.warnings.push(format!(
                "Unsupported data format for AOV {aov_key}"));
            return;
        }
        let [w, h] = self.viewport_size();
        let mut buf = RenderBuffer { width: w, height: h,
            format: desc.format, multi_sampled: desc.multi_sampled,
            ..Default::default() };
        resize_buffer_data(&mut buf);
        self.buffers.insert(buf_id.clone(), buf);
        self.publish_buffer(&buf_id);
        self.aov_bindings.push(AovBinding { aov_name: aov_key.into(),
            render_buffer_id: buf_id, clear_value: desc.clear_value });
        self.dirty_task_params();
    }
    /// Copy an AOV into `data`, widening half floats.
    pub fn read_aov(&self, aov_key: &str, data: &mut [f32]) {
        let Some(buf) = self.get_aov_buffer(aov_key) else { return };
        if buf.format.is_float32() {
            let n = data.len().min(buf.float_data.len());
            data[..n].copy_from_slice(&buf.float_data[..n]);
        } else if buf.format.is_float16() {
            for (dst, src) in data.iter_mut().zip(buf.half_data.iter()) {
                *dst = half_to_float(*src);
            }
        }
    }
    pub fn get_aov_buffer(&self, aov_key: &str) -> Option<&RenderBuffer> {
        self.buffers.get(&self.buffer_id(aov_key))
    }
    pub fn get_aov_buffer_mut(&mut self, aov_key: &str)
                              -> Option<&mut RenderBuffer> {
        let id = self.buffer_id(aov_key);
        self.buffers.get_mut(&id)
    }
    pub fn bind(&mut self) {}
    pub fn unbind(&mut self) {}
}

fn resize_buffer_data(buf: &mut RenderBuffer) {
    let n = (buf.width.max(0) * buf.height.max(0)) as usize
        * buf.format.components();
    if buf.format.is_float16() {
        buf.half_data.resize(n, 0);
    } else {
        buf.float_data.resize(n, 0.0);
    }
}

/// GPU variant: color/depth live in framebuffer textures instead of
/// render buffers; other AOVs are rejected.
#[derive(Clone, Debug, Default)]
pub struct GpuTexture {
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub channels: usize,
    pub data: Vec<f32>,
}
#[derive(Clone, Debug)]
pub struct GpuRenderTaskDelegate {
    pub viewport: [f64; 4],
    pub camera: String,
    pub tex_color: Option<GpuTexture>,
    pub tex_depth: Option<GpuTexture>,
    pub has_framebuffer: bool,
    pub framebuffer_bound: bool,
    pub clear_color: [f32; 4],
    pub clear_depth: f32,
    pub vao: u32,
    pub opengl_backend: bool,
    pub errors: Vec<String>,
    pub dirty_count: u64,
}
impl GpuRenderTaskDelegate {
    pub fn new(opengl_backend: bool) -> Self {
        GpuRenderTaskDelegate { viewport: [0.0; 4], camera: String::new(),
            tex_color: None, tex_depth: None, has_framebuffer: false,
            framebuffer_bound: false, clear_color: [0.0; 4],
            clear_depth: 1.0, vao: 0, opengl_backend,
            errors: Vec::new(), dirty_count: 0 }
    }
    fn viewport_size(&self) -> [i32; 2] {
        [(self.viewport[2] - self.viewport[0]) as i32,
         (self.viewport[3] - self.viewport[1]) as i32]
    }
    /// Resizing frees and recreates existing AOV textures.
    pub fn set_viewport(&mut self, viewport: [f64; 4]) {
        if self.viewport == viewport { return; }
        self.viewport = viewport;
        self.dirty_count += 1;
        if self.tex_color.take().is_some() { self.add_aov("color"); }
        if self.tex_depth.take().is_some() { self.add_aov("depth"); }
    }
    pub fn add_aov(&mut self, aov_key: &str) {
        let [w, h] = self.viewport_size();
        let make = |channels: usize| GpuTexture {
            name: format!("tex_render_hydra_{aov_key}"),
            width: w, height: h, channels,
            data: vec![0.0; (w.max(0) * h.max(0)) as usize * channels],
        };
        match aov_key {
            "color" => if self.tex_color.is_none() { self.tex_color = Some(make(4)); },
            "depth" => if self.tex_depth.is_none() { self.tex_depth = Some(make(1)); },
            _ => self.errors.push(format!("Invalid AOV: {aov_key}")),
        }
    }
    pub fn read_aov(&self, aov_key: &str, data: &mut [f32]) {
        let tex = match aov_key {
            "color" => &self.tex_color,
            "depth" => &self.tex_depth,
            _ => return,
        };
        if let Some(tex) = tex {
            let n = data.len().min(tex.data.len());
            data[..n].copy_from_slice(&tex.data[..n]);
        }
    }
    pub fn get_aov_texture(&self, aov_key: &str) -> Option<&GpuTexture> {
        match aov_key {
            "color" => self.tex_color.as_ref(),
            "depth" => self.tex_depth.as_ref(),
            _ => None,
        }
    }
    pub fn bind(&mut self) {
        if !self.has_framebuffer { self.has_framebuffer = true; }
        self.framebuffer_bound = true;
        self.clear_color = [0.0, 0.0, 0.0, 0.0];
        self.clear_depth = 1.0;
        // Workaround for missing/buggy VAOs in hgiGL/hdSt (OpenGL only).
        if self.vao == 0 && self.opengl_backend {
            self.vao = 1;
        }
    }
    pub fn unbind(&mut self) {
        if self.opengl_backend {
            self.vao = 0;
        }
        if self.has_framebuffer {
            self.has_framebuffer = false;
            self.framebuffer_bound = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn half_widening() {
        assert_eq!(half_to_float(0x3c00), 1.0);
        assert_eq!(half_to_float(0x4000), 2.0);
        assert_eq!(half_to_float(0x0000), 0.0);
        assert_eq!(half_to_float(0xbc00), -1.0);
        assert!(half_to_float(0x7e00).is_nan());
    }
    #[test]
    fn add_read_and_resize_aov() {
        let mut d = RenderTaskDelegate::new("/renderTask");
        d.set_viewport([0.0, 0.0, 4.0, 2.0]);
        d.add_aov("color");
        d.add_aov("color"); // duplicate is a no-op
        d.add_aov("bogus");
        assert_eq!(d.aov_bindings.len(), 1);
        assert_eq!(d.errors.len(), 1);
        d.get_aov_buffer_mut("color").unwrap().float_data[0] = 0.5;
        let mut out = vec![0.0; 4];
        d.read_aov("color", &mut out);
        assert_eq!(out[0], 0.5);
        d.set_viewport([0.0, 0.0, 8.0, 2.0]);
        assert_eq!(d.get_aov_buffer("color").unwrap().width, 8);
        d.set_camera("/freeCamera");
        let dirty = d.dirty_log.len();
        d.set_camera("/freeCamera");
        assert_eq!(d.dirty_log.len(), dirty);
    }
    #[test]
    fn half_aov_and_unsupported_format() {
        let mut d = RenderTaskDelegate::new("/renderTask");
        d.set_viewport([0.0, 0.0, 2.0, 1.0]);
        d.aov_defaults.insert("half".into(), AovDescriptor {
            format: HdFormat::Float16Vec4, multi_sampled: false,
            clear_value: [0.0; 4] });
        d.aov_defaults.insert("byte".into(), AovDescriptor {
            format: HdFormat::UNorm8Vec4, multi_sampled: false,
            clear_value: [0.0; 4] });
        d.add_aov("half");
        d.add_aov("byte");
        assert_eq!(d.warnings.len(), 1);
        d.get_aov_buffer_mut("half").unwrap().half_data[0] = 0x3c00;
        let mut out = vec![0.0; 4];
        d.read_aov("half", &mut out);
        assert_eq!(out[0], 1.0);
    }
    #[test]
    fn gpu_delegate_textures_and_bind() {
        let mut g = GpuRenderTaskDelegate::new(true);
        g.set_viewport([0.0, 0.0, 4.0, 4.0]);
        g.add_aov("color");
        g.add_aov("depth");
        g.add_aov("normal");
        assert_eq!(g.errors.len(), 1);
        assert_eq!(g.get_aov_texture("color").unwrap().channels, 4);
        assert_eq!(g.get_aov_texture("depth").unwrap().channels, 1);
        g.bind();
        assert!(g.framebuffer_bound && g.vao != 0);
        g.unbind();
        assert!(!g.has_framebuffer && g.vao == 0);
        g.set_viewport([0.0, 0.0, 2.0, 2.0]);
        assert_eq!(g.get_aov_texture("color").unwrap().width, 2);
    }
}
