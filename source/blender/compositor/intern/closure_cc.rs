//! Closure creation including builtins.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/intern/closure.cc";
pub const ORIGINAL_LINES: u32 = 94;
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
pub struct Zone {
    pub id: u64, pub name: String,
    pub border_link_identifiers: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ComputeContext { pub path: Vec<String> }
impl ComputeContext {
    pub fn root() -> Self { Self { path: Vec::new() } }
    pub fn child(&self, name: &str) -> Self {
        let mut path = self.path.clone(); path.push(name.to_string()); Self { path }
    }
    pub fn parents_num(&self) -> usize { self.path.len() }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClosureSocketValueType { None, FloatCurve, VectorCurves, RgbCurves, ColorRamp }
#[derive(Clone, Debug, PartialEq)]
pub struct CurveMapping { pub points: Vec<[f32; 2]> }
impl CurveMapping {
    pub fn evaluate(&self, x: f32) -> f32 {
        if self.points.is_empty() { return x; }
        let mut pts = self.points.clone();
        pts.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap());
        if x <= pts[0][0] { return pts[0][1]; }
        for pair in pts.windows(2) {
            if x <= pair[1][0] {
                let t = (x - pair[0][0]) / (pair[1][0] - pair[0][0]).max(1e-6);
                return pair[0][1] + (pair[1][1] - pair[0][1]) * t;
            }
        }
        pts[pts.len() - 1][1]
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ColorBand { pub stops: Vec<(f32, [f32; 4])> }
impl ColorBand {
    pub fn evaluate(&self, x: f32) -> [f32; 4] {
        if self.stops.is_empty() { return [x, x, x, 1.0]; }
        let mut stops = self.stops.clone();
        stops.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        if x <= stops[0].0 { return stops[0].1; }
        for pair in stops.windows(2) {
            if x <= pair[1].0 {
                let t = (x - pair[0].0) / (pair[1].0 - pair[0].0).max(1e-6);
                let mut out = [0.0; 4];
                for c in 0..4 { out[c] = pair[0].1[c] + (pair[1].1[c] - pair[0].1[c]) * t; }
                return out;
            }
        }
        stops[stops.len() - 1].1
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ClosureSocketValue {
    pub kind: ClosureSocketValueType,
    pub curve_mapping: Option<CurveMapping>, pub color_ramp: Option<ColorBand>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum BuiltinKind { FloatCurve(CurveMapping), VectorCurves(CurveMapping),
                       RgbCurves(CurveMapping), ColorRamp(ColorBand) }
#[derive(Clone, Debug)]
pub struct Closure {
    pub zone: Zone,
    pub captured_values: std::collections::HashMap<String, Result>,
    pub compute_context: ComputeContext,
    pub owned_tree_id: Option<u64>,
    pub builtin: Option<BuiltinKind>,
}
pub type ClosurePtr = std::sync::Arc<Closure>;
impl Closure {
    pub fn create(zone: Zone, captured_values: std::collections::HashMap<String, Result>,
                  compute_context: ComputeContext) -> ClosurePtr {
        std::sync::Arc::new(Self { zone, captured_values, compute_context,
                                   owned_tree_id: None, builtin: None })
    }
    pub fn create_builtin(socket_value: &ClosureSocketValue,
                          compute_context: ComputeContext) -> Option<ClosurePtr> {
        let builtin = match socket_value.kind {
            ClosureSocketValueType::None => return None,
            ClosureSocketValueType::FloatCurve =>
                BuiltinKind::FloatCurve(socket_value.curve_mapping.clone()?),
            ClosureSocketValueType::VectorCurves =>
                BuiltinKind::VectorCurves(socket_value.curve_mapping.clone()?),
            ClosureSocketValueType::RgbCurves =>
                BuiltinKind::RgbCurves(socket_value.curve_mapping.clone()?),
            ClosureSocketValueType::ColorRamp =>
                BuiltinKind::ColorRamp(socket_value.color_ramp.clone()?),
        };
        Some(std::sync::Arc::new(Self {
            zone: Zone { id: 0, name: "builtin".to_string(), border_link_identifiers: Vec::new() },
            captured_values: std::collections::HashMap::new(), compute_context,
            owned_tree_id: Some(1), builtin: Some(builtin) }))
    }
    pub fn create_builtin_from_properties(
        kind: ClosureSocketValueType,
        properties: &std::collections::HashMap<String, ClosureSocketValue>,
        compute_context: ComputeContext) -> Option<ClosurePtr> {
        let mut value = ClosureSocketValue { kind, curve_mapping: None, color_ramp: None };
        if let Some(prop) = properties.get("curve_mapping") {
            value.curve_mapping = prop.curve_mapping.clone();
        }
        if let Some(prop) = properties.get("color_ramp") {
            value.color_ramp = prop.color_ramp.clone();
        }
        Self::create_builtin(&value, compute_context)
    }
    pub fn evaluate_builtin(&self, input: &Value) -> Option<Value> {
        match &self.builtin {
            Some(BuiltinKind::FloatCurve(curve)) =>
                Some(Value::Float(curve.evaluate(input.as_float()))),
            Some(BuiltinKind::VectorCurves(curve)) => {
                let v = match input { Value::Float3(v) => *v, _ => [input.as_float(); 3] };
                Some(Value::Float3([curve.evaluate(v[0]), curve.evaluate(v[1]),
                                    curve.evaluate(v[2])]))
            }
            Some(BuiltinKind::RgbCurves(curve)) => {
                let v = match input { Value::Color(v) => *v, _ => [input.as_float(); 4] };
                Some(Value::Color([curve.evaluate(v[0]), curve.evaluate(v[1]),
                                   curve.evaluate(v[2]), v[3]]))
            }
            Some(BuiltinKind::ColorRamp(band)) =>
                Some(Value::Color(band.evaluate(input.as_float()))),
            None => None,
        }
    }
    pub fn delete_self(mut self) {
        for result in self.captured_values.values_mut() { result.release(); }
        self.captured_values.clear();
        self.owned_tree_id = None;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn builtin_curve_closure() {
        let value = ClosureSocketValue { kind: ClosureSocketValueType::FloatCurve,
            curve_mapping: Some(CurveMapping { points: vec![[0.0, 0.0], [1.0, 1.0]] }),
            color_ramp: None };
        let closure = Closure::create_builtin(&value, ComputeContext::root()).unwrap();
        assert_eq!(closure.evaluate_builtin(&Value::Float(0.25)), Some(Value::Float(0.25)));
        let none = ClosureSocketValue { kind: ClosureSocketValueType::None,
                                        curve_mapping: None, color_ramp: None };
        assert!(Closure::create_builtin(&none, ComputeContext::root()).is_none());
    }
}
