//! Compositor context base implementation.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/intern/context.cc";
pub const ORIGINAL_LINES: u32 = 137;
pub const STATUS: &str = "written-partial: Blender node-tree/RNA/GPU types via stand-ins; CPU logic ported";

#[derive(Clone, Debug, PartialEq)]
pub struct Image { pub width: i32, pub height: i32, pub pixels: Vec<[f32; 4]> }
impl Image {
    pub fn new(width: i32, height: i32) -> Self {
        let n = (width.max(0) * height.max(0)) as usize;
        Self { width: width.max(0), height: height.max(0), pixels: vec![[0.0; 4]; n] }
    }
    pub fn from_pixels(width: i32, height: i32, pixels: Vec<[f32; 4]>) -> Self {
        let mut img = Self::new(width, height);
        for (dst, src) in img.pixels.iter_mut().zip(pixels) { *dst = src; }
        img
    }
    pub fn size(&self) -> [i32; 2] { [self.width, self.height] }
    fn index(&self, x: i32, y: i32) -> usize { (y * self.width + x) as usize }
    pub fn load(&self, x: i32, y: i32) -> [f32; 4] {
        if x < 0 || y < 0 || x >= self.width || y >= self.height { [0.0; 4] }
        else { self.pixels[self.index(x, y)] }
    }
    pub fn load_extended(&self, x: i32, y: i32) -> [f32; 4] {
        if self.width == 0 || self.height == 0 { return [0.0; 4]; }
        self.load(x.clamp(0, self.width - 1), y.clamp(0, self.height - 1))
    }
    pub fn store(&mut self, x: i32, y: i32, value: [f32; 4]) {
        if x >= 0 && y >= 0 && x < self.width && y < self.height {
            let i = self.index(x, y); self.pixels[i] = value;
        }
    }
    pub fn transposed(&self) -> Image {
        let mut out = Image::new(self.height, self.width);
        for y in 0..self.height { for x in 0..self.width { out.store(y, x, self.load(x, y)); } }
        out
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuDispatch { pub shader: &'static str, pub groups: [u32; 3] }
pub fn dispatch_for(shader: &'static str, size: [i32; 2], group: i32) -> GpuDispatch {
    let g = group.max(1);
    GpuDispatch { shader, groups: [((size[0].max(0) + g - 1) / g) as u32,
        ((size[1].max(0) + g - 1) / g) as u32, 1] }
}

pub fn hash_combine(seed: u64, value: u64) -> u64 {
    let mut h = seed ^ value.wrapping_add(0x9e37_79b9_7f4a_7c15);
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^ (h >> 31)
}
pub fn hash_f32(v: f32) -> u64 { hash_combine(0, v.to_bits() as u64) }
pub fn hash_str(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Context { pub use_gpu: bool, pub frame_number: i32, pub render_percentage: f32 }
impl Default for Context {
    fn default() -> Self { Self { use_gpu: false, frame_number: 1, render_percentage: 100.0 } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResultPrecision { Half, Full }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Domain { pub data_size: [i32; 2], pub display_size: [i32; 2], pub data_offset: [i32; 2] }
impl Domain {
    pub fn new(size: [i32; 2]) -> Self { Self { data_size: size, display_size: size, data_offset: [0, 0] } }
    pub fn transposed(self) -> Self {
        Self { data_size: [self.data_size[1], self.data_size[0]],
               display_size: [self.display_size[1], self.display_size[0]],
               data_offset: [self.data_offset[1], self.data_offset[0]] }
    }
}
pub trait CachedResourceContainer { fn reset(&mut self); }

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Float(f32), Int(i32), Bool(bool), Float2([f32; 2]), Float3([f32; 3]),
    Float4([f32; 4]), Color([f32; 4]), String(String), Menu(i32),
    Matrix([[f32; 4]; 4]), Rotation([f32; 4]), Bundle(u64), Closure(u64),
    Image(Option<u64>), Object(Option<u64>), Scene(Option<u64>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResultType { Float, Int, Bool, Float2, Float3, Float4, Color, String,
    Menu, Matrix, Rotation, Bundle, Closure, Image, Object, Scene }
impl Value {
    pub fn result_type(&self) -> ResultType {
        match self { Value::Float(_) => ResultType::Float, Value::Int(_) => ResultType::Int,
            Value::Bool(_) => ResultType::Bool, Value::Float2(_) => ResultType::Float2,
            Value::Float3(_) => ResultType::Float3, Value::Float4(_) => ResultType::Float4,
            Value::Color(_) => ResultType::Color, Value::String(_) => ResultType::String,
            Value::Menu(_) => ResultType::Menu, Value::Matrix(_) => ResultType::Matrix,
            Value::Rotation(_) => ResultType::Rotation, Value::Bundle(_) => ResultType::Bundle,
            Value::Closure(_) => ResultType::Closure, Value::Image(_) => ResultType::Image,
            Value::Object(_) => ResultType::Object, Value::Scene(_) => ResultType::Scene }
    }
    pub fn default_for(kind: ResultType) -> Value {
        match kind { ResultType::Float => Value::Float(0.0), ResultType::Int => Value::Int(0),
            ResultType::Bool => Value::Bool(false), ResultType::Float2 => Value::Float2([0.0; 2]),
            ResultType::Float3 => Value::Float3([0.0; 3]),
            ResultType::Float4 => Value::Float4([0.0; 4]),
            ResultType::Color => Value::Color([0.0, 0.0, 0.0, 1.0]),
            ResultType::String => Value::String(String::new()),
            ResultType::Menu => Value::Menu(0),
            ResultType::Matrix => Value::Matrix([[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
                                                 [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]),
            ResultType::Rotation => Value::Rotation([1.0, 0.0, 0.0, 0.0]),
            ResultType::Bundle => Value::Bundle(0), ResultType::Closure => Value::Closure(0),
            ResultType::Image => Value::Image(None), ResultType::Object => Value::Object(None),
            ResultType::Scene => Value::Scene(None) }
    }
    pub fn as_float(&self) -> f32 {
        match self { Value::Float(v) => *v, Value::Int(v) => *v as f32,
            Value::Bool(v) => *v as u8 as f32, Value::Menu(v) => *v as f32,
            Value::Float2(v) => v[0], Value::Float3(v) => v[0],
            Value::Float4(v) | Value::Color(v) =>
                v[0] * 0.2126 + v[1] * 0.7152 + v[2] * 0.0722,
            _ => 0.0 }
    }
    pub fn convert(&self, target: ResultType) -> Option<Value> {
        if self.result_type() == target { return Some(self.clone()); }
        let f = self.as_float();
        Some(match target {
            ResultType::Float => Value::Float(f),
            ResultType::Int => Value::Int(f as i32),
            ResultType::Bool => Value::Bool(f != 0.0),
            ResultType::Float2 => Value::Float2(match self {
                Value::Float3(v) => [v[0], v[1]], Value::Float4(v) | Value::Color(v) => [v[0], v[1]],
                _ => [f, f] }),
            ResultType::Float3 => Value::Float3(match self {
                Value::Float2(v) => [v[0], v[1], 0.0],
                Value::Float4(v) | Value::Color(v) => [v[0], v[1], v[2]], _ => [f, f, f] }),
            ResultType::Float4 => Value::Float4(match self {
                Value::Float2(v) => [v[0], v[1], 0.0, 1.0],
                Value::Float3(v) => [v[0], v[1], v[2], 1.0],
                Value::Color(v) => *v, _ => [f, f, f, 1.0] }),
            ResultType::Color => Value::Color(match self {
                Value::Float3(v) => [v[0], v[1], v[2], 1.0],
                Value::Float4(v) => *v, _ => [f, f, f, 1.0] }),
            ResultType::Menu => Value::Menu(f as i32),
            _ => return None,
        })
    }
}
pub fn is_convertible(from: ResultType, to: ResultType) -> bool {
    Value::default_for(from).convert(to).is_some()
}
#[derive(Clone, Debug, PartialEq)]
pub struct Result {
    pub kind: ResultType, pub precision: ResultPrecision,
    pub single: Option<Value>, pub image: Option<Image>,
    pub domain: Domain, pub reference_count: i32, pub invalid: bool,
}
impl Result {
    pub fn new(kind: ResultType, precision: ResultPrecision) -> Self {
        Self { kind, precision, single: None, image: None, domain: Domain::new([1, 1]),
               reference_count: 1, invalid: false }
    }
    pub fn allocate_single_value(&mut self) {
        self.single = Some(Value::default_for(self.kind));
    }
    pub fn set_single_value(&mut self, value: Value) { self.single = Some(value); }
    pub fn is_single_value(&self) -> bool { self.single.is_some() }
    pub fn allocate_texture(&mut self, domain: Domain) {
        self.domain = domain;
        self.image = Some(Image::new(domain.data_size[0], domain.data_size[1]));
    }
    pub fn allocate_invalid(&mut self) { self.invalid = true; }
    pub fn share_data(&mut self, other: &Result) {
        self.kind = other.kind; self.precision = other.precision;
        self.single = other.single.clone(); self.image = other.image.clone();
        self.domain = other.domain; self.invalid = other.invalid;
    }
    pub fn release(&mut self) { self.single = None; self.image = None; }
    pub fn should_compute(&self) -> bool { self.reference_count > 0 }
    pub fn set_reference_count(&mut self, count: i32) { self.reference_count = count; }
    pub fn type_name(kind: ResultType) -> &'static str {
        match kind { ResultType::Float => "float", ResultType::Int => "int",
            ResultType::Bool => "bool", ResultType::Float2 => "float2",
            ResultType::Float3 => "float3", ResultType::Float4 => "float4",
            ResultType::Color => "color", ResultType::String => "string",
            ResultType::Menu => "menu", ResultType::Matrix => "matrix",
            ResultType::Rotation => "rotation", ResultType::Bundle => "bundle",
            ResultType::Closure => "closure", ResultType::Image => "image",
            ResultType::Object => "object", ResultType::Scene => "scene" }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RenderData {
    pub size_percentage: i32, pub frame_current: i32,
    pub frames_per_second: i32, pub frames_per_second_base: f32,
    pub compositor_denoise_final_quality: i32,
    pub compositor_denoise_preview_quality: i32,
}
impl Default for RenderData {
    fn default() -> Self { Self { size_percentage: 100, frame_current: 1,
        frames_per_second: 24, frames_per_second_base: 1.0,
        compositor_denoise_final_quality: 2, compositor_denoise_preview_quality: 1 } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DenoiseQuality { Fast = 0, Balanced = 1, High = 2 }
#[derive(Clone, Debug, Default)]
pub struct MetaData { pub entries: Vec<(String, String)> }
#[derive(Clone, Debug, Default)]
pub struct StaticCacheManager {
    pub cached_shaders: std::collections::HashMap<(String, ResultPrecision), u64>,
    pub reset_count: u64,
}
impl StaticCacheManager {
    pub fn get_shader(&mut self, info_name: &str, precision: ResultPrecision) -> u64 {
        *self.cached_shaders.entry((info_name.to_string(), precision))
            .or_insert_with(|| hash_combine(hash_str(info_name), precision as u64))
    }
    pub fn reset(&mut self) { self.cached_shaders.clear(); self.reset_count += 1; }
}
#[derive(Clone, Debug, Default)]
pub struct ComputeContextCache {
    entries: std::collections::HashMap<Vec<String>, u64>, next_id: u64,
}
impl ComputeContextCache {
    pub fn for_group_node(&mut self, parent: &[String], node_id: &str) -> Vec<String> {
        let mut path = parent.to_vec();
        path.push(node_id.to_string());
        if !self.entries.contains_key(&path) {
            self.next_id += 1;
            self.entries.insert(path.clone(), self.next_id);
        }
        path
    }
    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
}
#[derive(Clone, Debug)]
pub struct EvalLog { pub node_times: Vec<(String, f64)>, pub warnings: Vec<(String, String)> }
#[derive(Clone, Debug)]
pub struct CompositorContext {
    pub cache_manager: StaticCacheManager,
    pub compute_context_cache: ComputeContextCache,
    pub render_data: RenderData,
    pub use_gpu_flag: bool,
    pub compositing_domain: Domain,
    pub canceled: bool,
}
impl Default for CompositorContext {
    fn default() -> Self { Self { cache_manager: StaticCacheManager::default(),
        compute_context_cache: ComputeContextCache::default(),
        render_data: RenderData::default(), use_gpu_flag: false,
        compositing_domain: Domain::new([1920, 1080]), canceled: false } }
}
impl CompositorContext {
    pub fn new(cache_manager: StaticCacheManager,
               compute_context_cache: ComputeContextCache) -> Self {
        Self { cache_manager, compute_context_cache, ..Self::default() }
    }
    pub fn use_gpu(&self) -> bool { self.use_gpu_flag }
    pub fn get_pass(&self, _scene_id: u64, _layer: i32, _pass_name: &str) -> Result {
        let mut invalid = self.create_result(ResultType::Color);
        invalid.allocate_invalid();
        invalid
    }
    pub fn get_render_data(&self) -> &RenderData { &self.render_data }
    pub fn get_view_name(&self) -> &'static str { "" }
    pub fn get_precision(&self) -> ResultPrecision { ResultPrecision::Full }
    pub fn populate_meta_data_for_pass(&self, _scene_id: u64, _layer: i32,
                                       _pass_name: &str, _meta: &mut MetaData) {}
    pub fn render_context(&self) -> Option<u64> { None }
    pub fn is_viewport(&self) -> bool { false }
    pub fn nodes_evaluation_log(&self) -> Option<&EvalLog> { None }
    pub fn supports_canceling(&self) -> bool { false }
    pub fn is_canceled(&self) -> bool { self.canceled }
    pub fn get_render_percentage(&self) -> f32 {
        self.render_data.size_percentage as f32 / 100.0
    }
    pub fn get_frame_number(&self) -> i32 { self.render_data.frame_current }
    pub fn get_time(&self) -> f32 {
        let frame_rate = self.render_data.frames_per_second as f32
            / self.render_data.frames_per_second_base;
        self.get_frame_number() as f32 / frame_rate
    }
    pub fn get_denoise_quality(&self) -> DenoiseQuality {
        let value = if self.render_context().is_some() {
            self.render_data.compositor_denoise_final_quality
        } else { self.render_data.compositor_denoise_preview_quality };
        match value { 0 => DenoiseQuality::Fast, 2 => DenoiseQuality::High,
                      _ => DenoiseQuality::Balanced }
    }
    pub fn get_shader(&mut self, info_name: &str) -> u64 {
        let precision = self.get_precision();
        self.get_shader_with_precision(info_name, precision)
    }
    pub fn get_shader_with_precision(&mut self, info_name: &str,
                                     precision: ResultPrecision) -> u64 {
        self.cache_manager.get_shader(info_name, precision)
    }
    pub fn create_result(&self, kind: ResultType) -> Result {
        self.create_result_with_precision(kind, self.get_precision())
    }
    pub fn create_result_with_precision(&self, kind: ResultType,
                                        precision: ResultPrecision) -> Result {
        Result::new(kind, precision)
    }
    pub fn cache_manager(&mut self) -> &mut StaticCacheManager { &mut self.cache_manager }
    pub fn compute_context_cache(&self) -> &ComputeContextCache { &self.compute_context_cache }
    pub fn get_strip(&self) -> Option<u64> { None }
    pub fn get_compositing_domain(&self) -> Domain { self.compositing_domain }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn time_and_defaults() {
        let mut ctx = CompositorContext::default();
        ctx.render_data.frame_current = 48;
        assert_eq!(ctx.get_time(), 2.0);
        assert_eq!(ctx.get_render_percentage(), 1.0);
        assert!(ctx.get_pass(0, 0, "Combined").invalid);
        assert_eq!(ctx.get_shader("blur"), ctx.get_shader("blur"));
    }
}
