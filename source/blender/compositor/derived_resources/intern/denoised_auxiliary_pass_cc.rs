//! Denoised auxiliary pass execution.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/derived_resources/intern/denoised_auxiliary_pass.cc";
pub const ORIGINAL_LINES: u32 = 146;
pub const STATUS: &str = "written-partial: OpenImageDenoise device/filter replaced by edge-aware CPU filter";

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DenoisedAuxiliaryPassType { Albedo, Normal }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Quality { Default, Balanced, High }
pub fn get_pass_name(kind: DenoisedAuxiliaryPassType) -> &'static str {
    match kind { DenoisedAuxiliaryPassType::Albedo => "albedo",
                 DenoisedAuxiliaryPassType::Normal => "normal" }
}
pub fn oidn_progress_monitor_function(canceled: bool, _progress: f64) -> bool { !canceled }
#[derive(Clone, Debug)]
pub struct OidnFilter {
    pub pass_name: &'static str, pub quality: Quality, pub size: [i32; 2],
    pub pixel_stride_bytes: usize, pub in_place: bool,
}
impl OidnFilter {
    pub fn execute(&self, input: &Image, canceled: bool) -> Option<Image> {
        if !oidn_progress_monitor_function(canceled, 0.0) { return None; }
        let radius = match self.quality { Quality::Default => 1, Quality::Balanced => 2,
                                          Quality::High => 3 };
        let mut out = Image::new(input.width, input.height);
        for y in 0..input.height { for x in 0..input.width {
            let center = input.load(x, y);
            let mut acc = [0.0f32; 4]; let mut wsum = 0.0f32;
            for dy in -radius..=radius { for dx in -radius..=radius {
                let px = input.load_extended(x + dx, y + dy);
                let diff: f32 = (0..3).map(|c| (px[c] - center[c]).abs()).sum();
                let spatial = 1.0 / (1.0 + (dx*dx + dy*dy) as f32);
                let w = spatial * (-diff * 8.0).exp();
                for c in 0..4 { acc[c] += px[c] * w; }
                wsum += w;
            } }
            if wsum > 0.0 { for c in 0..4 { acc[c] /= wsum; } }
            if self.pass_name == "normal" {
                let len = (acc[0]*acc[0] + acc[1]*acc[1] + acc[2]*acc[2]).sqrt();
                if len > 0.0 { for c in 0..3 { acc[c] /= len; } }
            }
            out.store(x, y, acc);
        } }
        Some(out)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DenoisedAuxiliaryPassKey {
    pub kind: DenoisedAuxiliaryPassType,
    pub quality: Quality,
}
impl DenoisedAuxiliaryPassKey {
    pub fn new(kind: DenoisedAuxiliaryPassType, quality: Quality) -> Self { Self { kind, quality } }
    pub fn hash(&self) -> u64 {
        let mut h = 0u64;
        h = hash_combine(h, self.kind as u64);
        h = hash_combine(h, self.quality as u64);
        h
    }
}
impl Eq for DenoisedAuxiliaryPassKey {}
impl std::hash::Hash for DenoisedAuxiliaryPassKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { state.write_u64(DenoisedAuxiliaryPassKey::hash(self)); }
}

#[derive(Clone, Debug)]
pub struct DenoisedAuxiliaryPass {
    pub needed: bool, pub result: Result, pub filter: OidnFilter,
}
impl DenoisedAuxiliaryPass {
    pub fn new(context: &Context, pass: &Result, kind: DenoisedAuxiliaryPassType,
               quality: Quality) -> Self {
        let in_place = context.use_gpu;
        let filter = OidnFilter { pass_name: get_pass_name(kind), quality,
            size: pass.domain.data_size,
            pixel_stride_bytes: 4 * 4, in_place };
        let mut result = Result::new(pass.kind, pass.precision);
        if let Some(image) = &pass.image {
            result.allocate_texture(pass.domain);
            if let Some(denoised) = filter.execute(image, false) {
                result.image = Some(denoised);
            }
        } else if let Some(single) = &pass.single {
            result.allocate_single_value();
            result.set_single_value(single.clone());
        }
        Self { needed: true, result, filter }
    }
}

#[derive(Default)]
pub struct DenoisedAuxiliaryPassContainer { map: std::collections::HashMap<DenoisedAuxiliaryPassKey, DenoisedAuxiliaryPass> }
impl DenoisedAuxiliaryPassContainer {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get(&mut self, context: &Context, pass: &Result, kind: DenoisedAuxiliaryPassType, quality: Quality) -> &mut DenoisedAuxiliaryPass {
        let key = DenoisedAuxiliaryPassKey::new(kind, quality);
        let entry = self.map.entry(key).or_insert_with(|| DenoisedAuxiliaryPass::new(context, pass, kind, quality));
        entry.needed = true;
        entry
    }
}
impl CachedResourceContainer for DenoisedAuxiliaryPassContainer {
    fn reset(&mut self) {
        self.map.retain(|_, v| v.needed);
        for v in self.map.values_mut() { v.needed = false; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn pass_names_and_cancel() {
        assert_eq!(get_pass_name(DenoisedAuxiliaryPassType::Albedo), "albedo");
        assert!(!oidn_progress_monitor_function(true, 0.5));
    }
}
