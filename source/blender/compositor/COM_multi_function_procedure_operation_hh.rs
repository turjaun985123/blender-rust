//! Pixel compile unit executed as a multi-function procedure.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! CPU paths operate on plain stand-ins defined in this module;
//! GPU work is represented as dispatch/binding plans.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/COM_multi_function_procedure_operation.hh";
pub const ORIGINAL_LINES: u32 = 122;
pub const STATUS: &str = "written-partial: procedure building/execution on CPU values; mf::Procedure executor omitted";

use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq)]
pub struct Image { pub width: i32, pub height: i32, pub pixels: Vec<[f32; 4]> }
impl Image {
    pub fn new(width: i32, height: i32) -> Self {
        let (w, h) = (width.max(0), height.max(0));
        Self { width: w, height: h, pixels: vec![[0.0; 4]; (w * h) as usize] }
    }
    pub fn filled(width: i32, height: i32, value: [f32; 4]) -> Self {
        let mut img = Self::new(width, height);
        for p in img.pixels.iter_mut() { *p = value; }
        img
    }
    pub fn size(&self) -> [i32; 2] { [self.width, self.height] }
    pub fn is_empty(&self) -> bool { self.width <= 0 || self.height <= 0 }
    fn index(&self, x: i32, y: i32) -> usize { (y * self.width + x) as usize }
    pub fn load(&self, x: i32, y: i32) -> [f32; 4] {
        if x < 0 || y < 0 || x >= self.width || y >= self.height { [0.0; 4] }
        else { self.pixels[self.index(x, y)] }
    }
    pub fn load_extended(&self, x: i32, y: i32) -> [f32; 4] {
        if self.is_empty() { return [0.0; 4]; }
        self.load(x.clamp(0, self.width - 1), y.clamp(0, self.height - 1))
    }
    pub fn load_wrapped(&self, x: i32, y: i32, ex: Extension, ey: Extension) -> [f32; 4] {
        match (wrap_coord(x, self.width, ex), wrap_coord(y, self.height, ey)) {
            (Some(wx), Some(wy)) => self.load(wx, wy),
            _ => [0.0; 4],
        }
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
    pub fn sample_bilinear(&self, u: f32, v: f32, ex: Extension, ey: Extension) -> [f32; 4] {
        // Coordinates are in texel space; texel centres sit at integers.
        let (x0, y0) = (u.floor() as i32, v.floor() as i32);
        let (fx, fy) = (u - x0 as f32, v - y0 as f32);
        let mut out = [0.0f32; 4];
        for (dx, dy, w) in [(0, 0, (1.0 - fx) * (1.0 - fy)), (1, 0, fx * (1.0 - fy)),
                            (0, 1, (1.0 - fx) * fy), (1, 1, fx * fy)] {
            let p = self.load_wrapped(x0 + dx, y0 + dy, ex, ey);
            for c in 0..4 { out[c] += p[c] * w; }
        }
        out
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Interpolation { Nearest, Bilinear, Bicubic, Anisotropic }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Extension { Extend, Repeat, Clip }
pub fn interpolation_name(i: Interpolation) -> &'static str {
    match i { Interpolation::Nearest => "Nearest", Interpolation::Bilinear => "Bilinear",
              Interpolation::Bicubic => "Bicubic", Interpolation::Anisotropic => "Anisotropic" }
}
pub fn extension_name(e: Extension) -> &'static str {
    match e { Extension::Extend => "Extend", Extension::Repeat => "Repeat", Extension::Clip => "Clip" }
}
/// Map an out-of-range coordinate according to the extension mode; `None` is clipped away.
pub fn wrap_coord(coord: i32, size: i32, mode: Extension) -> Option<i32> {
    if size <= 0 { return None; }
    match mode {
        Extension::Extend => Some(coord.clamp(0, size - 1)),
        Extension::Repeat => Some(coord.rem_euclid(size)),
        Extension::Clip => if coord >= 0 && coord < size { Some(coord) } else { None },
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RealizationOptions {
    pub interpolation: Interpolation, pub extension_x: Extension, pub extension_y: Extension,
}
impl Default for RealizationOptions {
    fn default() -> Self {
        Self { interpolation: Interpolation::Bilinear,
               extension_x: Extension::Clip, extension_y: Extension::Clip }
    }
}

pub type Mat3 = [f32; 9]; // row-major 3x3
pub const MAT3_IDENTITY: Mat3 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
pub fn mat3_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut out = [0.0f32; 9];
    for r in 0..3 { for c in 0..3 {
        out[r * 3 + c] = a[r * 3] * b[c] + a[r * 3 + 1] * b[3 + c] + a[r * 3 + 2] * b[6 + c];
    } }
    out
}
pub fn mat3_apply(m: &Mat3, p: [f32; 2]) -> [f32; 2] {
    [m[0] * p[0] + m[1] * p[1] + m[2], m[3] * p[0] + m[4] * p[1] + m[5]]
}
pub fn mat3_inverse(m: &Mat3) -> Option<Mat3> {
    let det = m[0] * (m[4] * m[8] - m[5] * m[7]) - m[1] * (m[3] * m[8] - m[5] * m[6])
        + m[2] * (m[3] * m[7] - m[4] * m[6]);
    if det.abs() < 1e-12 { return None; }
    let inv = 1.0 / det;
    Some([(m[4] * m[8] - m[5] * m[7]) * inv, (m[2] * m[7] - m[1] * m[8]) * inv,
          (m[1] * m[5] - m[2] * m[4]) * inv, (m[5] * m[6] - m[3] * m[8]) * inv,
          (m[0] * m[8] - m[2] * m[6]) * inv, (m[2] * m[3] - m[0] * m[5]) * inv,
          (m[3] * m[7] - m[4] * m[6]) * inv, (m[1] * m[6] - m[0] * m[7]) * inv,
          (m[0] * m[4] - m[1] * m[3]) * inv])
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Domain {
    pub data_size: [i32; 2], pub display_size: [i32; 2], pub data_offset: [i32; 2],
    pub pixel_size: [f32; 2], pub transformation: Mat3,
    pub realization_options: RealizationOptions,
}
impl Domain {
    pub fn new(size: [i32; 2]) -> Self {
        Self { data_size: size, display_size: size, data_offset: [0, 0],
               pixel_size: [1.0, 1.0], transformation: MAT3_IDENTITY,
               realization_options: RealizationOptions::default() }
    }
    pub fn with_transformation(size: [i32; 2], transformation: Mat3) -> Self {
        let mut d = Self::new(size); d.transformation = transformation; d
    }
    pub fn identity() -> Self { Self::new([1, 1]) }
    pub fn size(&self) -> [i32; 2] { self.data_size }
    pub fn transform(&mut self, m: &Mat3) { self.transformation = mat3_mul(m, &self.transformation); }
    pub fn transformed(mut self, m: &Mat3) -> Self { self.transform(m); self }
    pub fn transposed(&self) -> Self {
        Self { data_size: [self.data_size[1], self.data_size[0]],
               display_size: [self.display_size[1], self.display_size[0]],
               data_offset: [self.data_offset[1], self.data_offset[0]],
               pixel_size: [self.pixel_size[1], self.pixel_size[0]],
               transformation: [self.transformation[0], self.transformation[3], self.transformation[6],
                                self.transformation[1], self.transformation[4], self.transformation[7],
                                self.transformation[2], self.transformation[5], self.transformation[8]],
               realization_options: RealizationOptions {
                   interpolation: self.realization_options.interpolation,
                   extension_x: self.realization_options.extension_y,
                   extension_y: self.realization_options.extension_x } }
    }
    /// Bake rotation/scale into an expanded axis-aligned size; optionally drop translation.
    pub fn realize_transformation(&self, realize_translation: bool) -> Self {
        let (w, h) = (self.data_size[0] as f32, self.data_size[1] as f32);
        let corners = [[0.0, 0.0], [w, 0.0], [0.0, h], [w, h]]
            .map(|p| mat3_apply(&self.transformation, p));
        let min_x = corners.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
        let max_x = corners.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max);
        let min_y = corners.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let max_y = corners.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
        let size = [((max_x - min_x).ceil() as i32).max(1), ((max_y - min_y).ceil() as i32).max(1)];
        let mut out = Self::new(size);
        out.display_size = size;
        out.pixel_size = self.pixel_size;
        out.realization_options = self.realization_options;
        if !realize_translation {
            out.transformation[2] = min_x; out.transformation[5] = min_y;
        }
        out
    }
    pub fn is_equal(a: &Domain, b: &Domain, epsilon: f32) -> bool {
        a.data_size == b.data_size && a.display_size == b.display_size
            && a.data_offset == b.data_offset
            && a.transformation.iter().zip(b.transformation.iter())
                .all(|(x, y)| (x - y).abs() <= epsilon)
    }
    pub fn is_identity_transformation(&self) -> bool {
        self.transformation.iter().zip(MAT3_IDENTITY.iter()).all(|(x, y)| (x - y).abs() < 1e-6)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResultType { Float, Float2, Float3, Float4, Color, Int, Int2, Int3, Int4, Bool,
                      Float4x4, Menu, Quaternion, Text, Object, Image, Font, Scene, Mask,
                      Bundle, Closure }
impl ResultType {
    pub fn channels_count(self) -> i64 {
        match self { ResultType::Float | ResultType::Int | ResultType::Bool => 1,
                     ResultType::Float2 | ResultType::Int2 => 2,
                     ResultType::Float3 | ResultType::Int3 => 3,
                     ResultType::Float4 | ResultType::Color | ResultType::Int4
                     | ResultType::Quaternion => 4,
                     ResultType::Float4x4 => 16, _ => 0 }
    }
    pub fn is_single_value_only(self) -> bool {
        matches!(self, ResultType::Float4x4 | ResultType::Menu | ResultType::Quaternion
                 | ResultType::Text | ResultType::Object | ResultType::Image | ResultType::Font
                 | ResultType::Scene | ResultType::Mask | ResultType::Bundle | ResultType::Closure)
    }
    pub fn type_name(self) -> &'static str {
        match self { ResultType::Float => "Float", ResultType::Float2 => "Float2",
            ResultType::Float3 => "Float3", ResultType::Float4 => "Float4",
            ResultType::Color => "Color", ResultType::Int => "Int", ResultType::Int2 => "Int2",
            ResultType::Int3 => "Int3", ResultType::Int4 => "Int4", ResultType::Bool => "Bool",
            ResultType::Float4x4 => "Float4x4", ResultType::Menu => "Menu",
            ResultType::Quaternion => "Quaternion", ResultType::Text => "String",
            ResultType::Object => "Object", ResultType::Image => "Image",
            ResultType::Font => "Font", ResultType::Scene => "Scene", ResultType::Mask => "Mask",
            ResultType::Bundle => "Bundle", ResultType::Closure => "Closure" }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResultPrecision { Full, Half }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResultStorageType { SingleValue, GpuImage, CpuImage }

#[derive(Clone, Debug, PartialEq)]
pub enum Value { None, Float(f32), Float2([f32; 2]), Float3([f32; 3]), Float4([f32; 4]),
                 Color([f32; 4]), Int(i32), Int2([i32; 2]), Int3([i32; 3]), Int4([i32; 4]),
                 Bool(bool), Matrix([f32; 16]), Menu(String), Quaternion([f32; 4]),
                 Text(String), Reference(i64) }
impl Value {
    pub fn default_for(ty: ResultType) -> Value {
        match ty { ResultType::Float => Value::Float(0.0), ResultType::Float2 => Value::Float2([0.0; 2]),
            ResultType::Float3 => Value::Float3([0.0; 3]), ResultType::Float4 => Value::Float4([0.0; 4]),
            ResultType::Color => Value::Color([0.0, 0.0, 0.0, 1.0]),
            ResultType::Int => Value::Int(0), ResultType::Int2 => Value::Int2([0; 2]),
            ResultType::Int3 => Value::Int3([0; 3]), ResultType::Int4 => Value::Int4([0; 4]),
            ResultType::Bool => Value::Bool(false),
            ResultType::Float4x4 => { let mut m = [0.0; 16];
                for i in 0..4 { m[i * 4 + i] = 1.0; } Value::Matrix(m) }
            ResultType::Menu => Value::Menu(String::new()),
            ResultType::Quaternion => Value::Quaternion([1.0, 0.0, 0.0, 0.0]),
            ResultType::Text => Value::Text(String::new()), _ => Value::Reference(0) }
    }
    pub fn to_color(&self) -> [f32; 4] {
        match self { Value::Float(v) => [*v, *v, *v, 1.0], Value::Float2(v) => [v[0], v[1], 0.0, 1.0],
            Value::Float3(v) => [v[0], v[1], v[2], 1.0],
            Value::Float4(v) | Value::Color(v) | Value::Quaternion(v) => *v,
            Value::Int(v) => [*v as f32, *v as f32, *v as f32, 1.0],
            Value::Int2(v) => [v[0] as f32, v[1] as f32, 0.0, 1.0],
            Value::Int3(v) => [v[0] as f32, v[1] as f32, v[2] as f32, 1.0],
            Value::Int4(v) => [v[0] as f32, v[1] as f32, v[2] as f32, v[3] as f32],
            Value::Bool(b) => { let v = if *b { 1.0 } else { 0.0 }; [v, v, v, 1.0] }
            _ => [0.0, 0.0, 0.0, 1.0] }
    }
    pub fn to_float(&self) -> f32 { self.to_color()[0] }
    pub fn is_truthy(&self) -> bool {
        match self { Value::Bool(b) => *b, Value::None => false, v => v.to_float() != 0.0 }
    }
    /// Convert this value to the requested result type (scalar/vector/color/int/bool rules).
    pub fn convert_to(&self, ty: ResultType) -> Value {
        let c = self.to_color();
        match ty { ResultType::Float => Value::Float(c[0]),
            ResultType::Float2 => Value::Float2([c[0], c[1]]),
            ResultType::Float3 => Value::Float3([c[0], c[1], c[2]]),
            ResultType::Float4 => Value::Float4(c), ResultType::Color => Value::Color(c),
            ResultType::Int => Value::Int(c[0] as i32),
            ResultType::Int2 => Value::Int2([c[0] as i32, c[1] as i32]),
            ResultType::Int3 => Value::Int3([c[0] as i32, c[1] as i32, c[2] as i32]),
            ResultType::Int4 => Value::Int4([c[0] as i32, c[1] as i32, c[2] as i32, c[3] as i32]),
            ResultType::Bool => Value::Bool(self.is_truthy()),
            _ => Value::default_for(ty) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuDispatch { pub shader: &'static str, pub groups: [u32; 3] }
pub fn dispatch_for(shader: &'static str, size: [i32; 2]) -> GpuDispatch {
    dispatch_with_group(shader, size, 16)
}
pub fn dispatch_with_group(shader: &'static str, size: [i32; 2], group: i32) -> GpuDispatch {
    let g = group.max(1);
    GpuDispatch { shader, groups: [((size[0].max(0) + g - 1) / g) as u32,
                                   ((size[1].max(0) + g - 1) / g) as u32, 1] }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GpuBinding { pub name: String, pub kind: &'static str, pub size: [i32; 2] }

#[derive(Clone, Debug, PartialEq)]
pub struct Result {
    pub ty: ResultType, pub precision: ResultPrecision, pub storage: ResultStorageType,
    pub image: Option<Image>, pub single: Value, pub domain: Domain,
    pub reference_count: i32, pub allocated: bool, pub non_color_data: bool,
}
impl Result {
    pub fn new(ty: ResultType) -> Self { Self::with_precision(ty, ResultPrecision::Half) }
    pub fn with_precision(ty: ResultType, precision: ResultPrecision) -> Self {
        Self { ty, precision, storage: ResultStorageType::SingleValue, image: None,
               single: Value::None, domain: Domain::identity(), reference_count: 1,
               allocated: false, non_color_data: false }
    }
    pub fn single(ty: ResultType, value: Value) -> Self {
        let mut r = Self::new(ty); r.allocate_single_value(); r.set_single_value(value); r
    }
    pub fn from_image(ty: ResultType, image: Image) -> Self {
        let mut r = Self::new(ty);
        r.domain = Domain::new(image.size()); r.image = Some(image);
        r.storage = ResultStorageType::CpuImage; r.allocated = true; r
    }
    pub fn result_type(&self) -> ResultType { self.ty }
    pub fn set_type(&mut self, ty: ResultType) { self.ty = ty; }
    pub fn precision(&self) -> ResultPrecision { self.precision }
    pub fn set_precision(&mut self, p: ResultPrecision) { self.precision = p; }
    pub fn is_single_value(&self) -> bool { self.storage == ResultStorageType::SingleValue }
    pub fn is_allocated(&self) -> bool { self.allocated }
    pub fn domain(&self) -> Domain { self.domain }
    pub fn set_domain(&mut self, d: Domain) { self.domain = d; }
    pub fn channels_count(&self) -> i64 { self.ty.channels_count() }
    pub fn size_in_bytes(&self) -> i64 {
        if self.is_single_value() { return self.channels_count() * 4; }
        let px = (self.domain.data_size[0].max(0) as i64) * (self.domain.data_size[1].max(0) as i64);
        let bytes = if self.precision == ResultPrecision::Half { 2 } else { 4 };
        px * self.channels_count().max(1) * bytes
    }
    pub fn allocate_texture(&mut self, size: [i32; 2]) { self.allocate_texture_domain(Domain::new(size)); }
    pub fn allocate_texture_domain(&mut self, domain: Domain) {
        self.domain = domain;
        self.image = Some(Image::new(domain.data_size[0], domain.data_size[1]));
        self.storage = ResultStorageType::CpuImage; self.allocated = true;
    }
    pub fn allocate_single_value(&mut self) {
        self.storage = ResultStorageType::SingleValue; self.image = None;
        self.single = Value::default_for(self.ty); self.domain = Domain::identity();
        self.allocated = true;
    }
    pub fn allocate_invalid(&mut self) {
        self.allocated = false; self.image = None; self.single = Value::None;
    }
    pub fn set_single_value(&mut self, value: Value) { self.single = value; self.allocated = true; }
    pub fn single_value(&self) -> Value { self.single.clone() }
    pub fn get_float_default(&self) -> f32 {
        if self.is_single_value() { self.single.to_float() } else { 0.0 }
    }
    pub fn get_color_default(&self) -> [f32; 4] {
        if self.is_single_value() { self.single.to_color() } else { [0.0, 0.0, 0.0, 1.0] }
    }
    pub fn load_pixel(&self, x: i32, y: i32) -> [f32; 4] {
        if self.is_single_value() { return self.single.to_color(); }
        self.image.as_ref().map(|i| i.load(x, y)).unwrap_or([0.0; 4])
    }
    pub fn load_pixel_extended(&self, x: i32, y: i32) -> [f32; 4] {
        if self.is_single_value() { return self.single.to_color(); }
        self.image.as_ref().map(|i| i.load_extended(x, y)).unwrap_or([0.0; 4])
    }
    pub fn load_pixel_wrapped(&self, x: i32, y: i32, ex: Extension, ey: Extension) -> [f32; 4] {
        if self.is_single_value() { return self.single.to_color(); }
        self.image.as_ref().map(|i| i.load_wrapped(x, y, ex, ey)).unwrap_or([0.0; 4])
    }
    pub fn load_pixel_fallback(&self, x: i32, y: i32, fallback: [f32; 4]) -> [f32; 4] {
        let s = self.domain.data_size;
        if x < 0 || y < 0 || x >= s[0] || y >= s[1] { fallback } else { self.load_pixel(x, y) }
    }
    pub fn store_pixel(&mut self, x: i32, y: i32, value: [f32; 4]) {
        if let Some(img) = self.image.as_mut() { img.store(x, y, value); }
    }
    pub fn sample(&self, coord: [f32; 2], interpolation: Interpolation,
                  ex: Extension, ey: Extension) -> [f32; 4] {
        if self.is_single_value() { return self.single.to_color(); }
        let img = match self.image.as_ref() { Some(i) => i, None => return [0.0; 4] };
        match interpolation {
            Interpolation::Nearest => img.load_wrapped(coord[0].round() as i32,
                                                       coord[1].round() as i32, ex, ey),
            // Bicubic/anisotropic fall back to bilinear on the CPU stand-in path.
            _ => img.sample_bilinear(coord[0], coord[1], ex, ey),
        }
    }
    pub fn set_reference_count(&mut self, count: i32) { self.reference_count = count; }
    pub fn decrement_reference_count(&mut self, count: i32) {
        self.reference_count -= count;
        if self.reference_count <= 0 { self.release(); }
    }
    pub fn should_compute(&self) -> bool { self.reference_count > 0 }
    pub fn release(&mut self) { self.image = None; self.allocated = false; }
    pub fn share_data(&mut self, source: &Result) {
        self.ty = source.ty; self.precision = source.precision; self.storage = source.storage;
        self.image = source.image.clone(); self.single = source.single.clone();
        self.domain = source.domain; self.allocated = source.allocated;
    }
    pub fn upload_to_gpu(&self) -> Result {
        let mut r = self.clone();
        if !r.is_single_value() { r.storage = ResultStorageType::GpuImage; }
        r
    }
    pub fn download_to_cpu(&self) -> Result {
        let mut r = self.clone();
        if !r.is_single_value() { r.storage = ResultStorageType::CpuImage; }
        r
    }
    pub fn bind_as_texture(&self, name: &str) -> GpuBinding {
        GpuBinding { name: name.to_string(), kind: "texture", size: self.domain.data_size }
    }
    pub fn bind_as_image(&self, name: &str, read: bool) -> GpuBinding {
        GpuBinding { name: name.to_string(),
                     kind: if read { "image_read" } else { "image_write" },
                     size: self.domain.data_size }
    }
    pub fn transform(&mut self, m: &Mat3) { self.domain.transform(m); }
    pub fn set_transformation(&mut self, m: Mat3) { self.domain.transformation = m; }
    pub fn realization_options(&self) -> RealizationOptions { self.domain.realization_options }
    pub fn set_realization_options(&mut self, o: RealizationOptions) {
        self.domain.realization_options = o;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputRealizationMode { None, Transforms, OperationDomain }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ImplicitInputType { UniformImageCoordinates, SceneFrame }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputDescriptor {
    pub ty: ResultType, pub realization_mode: InputRealizationMode,
    pub implicit_input: Option<ImplicitInputType>, pub domain_priority: i32,
    pub expects_single_value: bool, pub skip_type_conversion: bool,
}
impl InputDescriptor {
    pub fn new(ty: ResultType) -> Self {
        Self { ty, realization_mode: InputRealizationMode::OperationDomain, implicit_input: None,
               domain_priority: 0, expects_single_value: false, skip_type_conversion: false }
    }
    pub fn with_priority(mut self, priority: i32) -> Self { self.domain_priority = priority; self }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Socket { pub name: String, pub identifier: String, pub ty: ResultType,
                    pub is_output: bool, pub linked: bool, pub available: bool,
                    pub default_value: Value }
impl Socket {
    pub fn input(name: &str, ty: ResultType) -> Self {
        Self { name: name.into(), identifier: name.into(), ty, is_output: false,
               linked: false, available: true, default_value: Value::default_for(ty) }
    }
    pub fn output(name: &str, ty: ResultType) -> Self {
        let mut s = Self::input(name, ty); s.is_output = true; s
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Node { pub name: String, pub idname: String, pub inputs: Vec<Socket>,
                  pub outputs: Vec<Socket>, pub is_pixel: bool, pub preview_needed: bool }
impl Node {
    pub fn new(name: &str, idname: &str) -> Self {
        Self { name: name.into(), idname: idname.into(), inputs: Vec::new(), outputs: Vec::new(),
               is_pixel: false, preview_needed: false }
    }
    pub fn input(&self, identifier: &str) -> Option<&Socket> {
        self.inputs.iter().find(|s| s.identifier == identifier)
    }
    pub fn output(&self, identifier: &str) -> Option<&Socket> {
        self.outputs.iter().find(|s| s.identifier == identifier)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputeContext { pub hash: u64, pub path: Vec<String> }
impl ComputeContext {
    pub fn new(hash: u64) -> Self { Self { hash, path: Vec::new() } }
    pub fn child(&self, name: &str) -> Self {
        Self { hash: hash_combine(self.hash, hash_str(name)),
               path: { let mut p = self.path.clone(); p.push(name.into()); p } }
    }
}
impl Default for ComputeContext { fn default() -> Self { Self::new(0) } }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Schedule { pub tree_name: String, pub zone: Option<String>,
                      pub nodes: Vec<String>, pub unneeded_inputs: Vec<String> }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShaderHandle { pub name: &'static str, pub precision: ResultPrecision }

#[derive(Clone, Debug, PartialEq)]
pub struct Context {
    pub use_gpu_flag: bool, pub frame_number: i32, pub fps: f32,
    pub render_percentage: f32, pub compositing_size: [i32; 2],
    pub precision: ResultPrecision, pub canceled: bool, pub canceling_supported: bool,
    pub viewport: bool, pub side_effect_outputs: u8, pub view_name: String,
    pub denoise_quality: i32,
}
impl Default for Context {
    fn default() -> Self {
        Self { use_gpu_flag: false, frame_number: 1, fps: 24.0, render_percentage: 100.0,
               compositing_size: [1920, 1080], precision: ResultPrecision::Half,
               canceled: false, canceling_supported: true, viewport: false,
               side_effect_outputs: 0, view_name: String::new(), denoise_quality: 1 }
    }
}
impl Context {
    pub fn use_gpu(&self) -> bool { self.use_gpu_flag }
    pub fn get_frame_number(&self) -> i32 { self.frame_number }
    pub fn get_render_percentage(&self) -> f32 { self.render_percentage }
    pub fn get_time(&self) -> f32 {
        if self.fps > 0.0 { (self.frame_number - 1) as f32 / self.fps } else { 0.0 }
    }
    pub fn get_precision(&self) -> ResultPrecision { self.precision }
    pub fn is_viewport(&self) -> bool { self.viewport }
    pub fn supports_canceling(&self) -> bool { self.canceling_supported }
    pub fn is_canceled(&self) -> bool { self.canceled }
    pub fn get_compositing_domain(&self) -> Domain { Domain::new(self.compositing_size) }
    pub fn create_result(&self, ty: ResultType) -> Result {
        Result::with_precision(ty, self.precision)
    }
    pub fn get_shader(&self, name: &'static str) -> ShaderHandle {
        ShaderHandle { name, precision: self.precision }
    }
}

/// Shared operation state: declared inputs, mapped input results, produced results.
#[derive(Clone, Debug, PartialEq)]
pub struct OpBase {
    pub context: Context, pub results: HashMap<String, Result>,
    pub descriptors: HashMap<String, InputDescriptor>,
    pub mapped_inputs: HashMap<String, Result>, pub warnings: Vec<String>,
    pub log: Vec<String>,
}
impl OpBase {
    pub fn new(context: Context) -> Self {
        Self { context, results: HashMap::new(), descriptors: HashMap::new(),
               mapped_inputs: HashMap::new(), warnings: Vec::new(), log: Vec::new() }
    }
    pub fn declare_input_descriptor(&mut self, identifier: &str, descriptor: InputDescriptor) {
        self.descriptors.insert(identifier.into(), descriptor);
    }
    pub fn get_input_descriptor(&self, identifier: &str) -> Option<InputDescriptor> {
        self.descriptors.get(identifier).copied()
    }
    pub fn map_input_to_result(&mut self, identifier: &str, result: Result) {
        self.mapped_inputs.insert(identifier.into(), result);
    }
    pub fn get_input(&self, identifier: &str) -> Result {
        if let Some(r) = self.mapped_inputs.get(identifier) { return r.clone(); }
        let ty = self.descriptors.get(identifier).map(|d| d.ty).unwrap_or(ResultType::Float);
        Result::single(ty, Value::default_for(ty))
    }
    pub fn populate_result(&mut self, identifier: &str, ty: ResultType) {
        self.results.entry(identifier.into()).or_insert_with(|| self.context.create_result(ty));
    }
    pub fn get_result(&mut self, identifier: &str) -> &mut Result {
        self.results.entry(identifier.into())
            .or_insert_with(|| self.context.create_result(ResultType::Float))
    }
    pub fn take_result(&mut self, identifier: &str) -> Result {
        self.results.remove(identifier)
            .unwrap_or_else(|| Result::single(ResultType::Float, Value::Float(0.0)))
    }
    pub fn free_results(&mut self) {
        for r in self.results.values_mut() { r.release(); }
        self.results.clear();
    }
    /// Default domain rule: highest-priority (lowest number) non-single input wins.
    pub fn compute_domain(&self) -> Domain {
        let mut best: Option<(i32, Domain)> = None;
        for (identifier, descriptor) in self.descriptors.iter() {
            if let Some(input) = self.mapped_inputs.get(identifier) {
                if input.is_single_value() { continue; }
                let replace = best.map(|(p, _)| descriptor.domain_priority < p).unwrap_or(true);
                if replace { best = Some((descriptor.domain_priority, input.domain)); }
            }
        }
        best.map(|(_, d)| d).unwrap_or_else(Domain::identity)
    }
    pub fn add_warning(&mut self, message: &str) { self.warnings.push(message.into()); }
}

pub fn luminance(color: [f32; 4], coefficients: [f32; 3]) -> f32 {
    color[0] * coefficients[0] + color[1] * coefficients[1] + color[2] * coefficients[2]
}
pub fn hash_combine(seed: u64, value: u64) -> u64 {
    let mut h = seed ^ value.wrapping_add(0x9e37_79b9_7f4a_7c15);
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^ (h >> 31)
}
pub fn hash_str(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}
pub fn hash_f32(v: f32) -> u64 { hash_combine(0, v.to_bits() as u64) }
/// Iterate every texel of a size in row-major order (CPU stand-in for parallel_for).
pub fn for_each_texel<F: FnMut(i32, i32)>(size: [i32; 2], mut f: F) {
    for y in 0..size[1].max(0) { for x in 0..size[0].max(0) { f(x, y); } }
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VariableKind { Input, Constant, Implicit, Internal, Output }
#[derive(Clone, Debug, PartialEq)]
pub struct Variable { pub id: usize, pub kind: VariableKind, pub ty: ResultType,
                      pub source: String }
#[derive(Clone, Debug, PartialEq)]
pub struct ProcedureStep { pub node_name: String, pub inputs: Vec<usize>,
                           pub outputs: Vec<usize>,
                           pub function: fn(&[Value]) -> Vec<Value> }
#[derive(Clone, Debug, PartialEq)]
pub struct MultiFunctionProcedureOperation {
    pub base: OpBase, pub is_single_value: bool, pub compute_context: ComputeContext,
    pub variables: Vec<Variable>, pub steps: Vec<ProcedureStep>,
    pub parameter_identifiers: Vec<String>, pub output_variables: HashSet<usize>,
    pub output_map: HashMap<String, usize>,
}
impl MultiFunctionProcedureOperation {
    pub fn new(context: Context, is_single_value: bool, compute_context: ComputeContext) -> Self {
        Self { base: OpBase::new(context), is_single_value, compute_context,
               variables: Vec::new(), steps: Vec::new(), parameter_identifiers: Vec::new(),
               output_variables: HashSet::new(), output_map: HashMap::new() }
    }
    fn add_variable(&mut self, kind: VariableKind, ty: ResultType, source: &str) -> usize {
        let id = self.variables.len();
        self.variables.push(Variable { id, kind, ty, source: source.into() });
        id
    }
    pub fn get_constant_input_variable(&mut self, socket: &Socket) -> usize {
        self.add_variable(VariableKind::Constant, socket.ty, &socket.identifier)
    }
    pub fn get_implicit_input_variable(&mut self, implicit: ImplicitInputType) -> usize {
        let ty = match implicit { ImplicitInputType::SceneFrame => ResultType::Float,
                                  ImplicitInputType::UniformImageCoordinates => ResultType::Float2 };
        self.add_variable(VariableKind::Implicit, ty, "implicit")
    }
    pub fn get_default_value_variable(&mut self, ty: ResultType) -> usize {
        self.add_variable(VariableKind::Constant, ty, "default")
    }
    pub fn convert_variable(&mut self, variable: usize, expected: ResultType) -> usize {
        if self.variables[variable].ty == expected { return variable; }
        self.add_variable(VariableKind::Internal, expected, "conversion")
    }
    pub fn add_step(&mut self, node_name: &str, inputs: Vec<usize>, output_types: &[ResultType],
                    function: fn(&[Value]) -> Vec<Value>) -> Vec<usize> {
        let outputs: Vec<usize> = output_types.iter()
            .map(|t| self.add_variable(VariableKind::Internal, *t, node_name)).collect();
        self.steps.push(ProcedureStep { node_name: node_name.into(), inputs,
                                        outputs: outputs.clone(), function });
        outputs
    }
    pub fn mark_output(&mut self, identifier: &str, variable: usize) {
        self.output_variables.insert(variable);
        self.output_map.insert(identifier.into(), variable);
        self.parameter_identifiers.push(identifier.into());
        self.base.populate_result(identifier, self.variables[variable].ty);
    }
    /// Execute the procedure per texel (or once for single values).
    pub fn execute(&mut self) {
        let domain = self.base.compute_domain();
        let size = if self.is_single_value { [1, 1] } else { domain.data_size };
        let mut outputs: HashMap<String, Result> = HashMap::new();
        for (i, identifier) in self.parameter_identifiers.iter().enumerate() {
            let _ = i;
            let ty = self.base.results.get(identifier).map(|r| r.ty).unwrap_or(ResultType::Float);
            let mut r = self.base.context.create_result(ty);
            if self.is_single_value { r.allocate_single_value(); }
            else { r.allocate_texture_domain(domain); }
            outputs.insert(identifier.clone(), r);
        }
        let input_values: Vec<Value> = self.variables.iter().map(|v| {
            match v.kind {
                VariableKind::Input => self.base.get_input(&v.source).single.clone(),
                _ => Value::default_for(v.ty),
            }
        }).collect();
        for_each_texel(size, |x, y| {
            let mut values = input_values.clone();
            for (i, v) in self.variables.iter().enumerate() {
                if v.kind == VariableKind::Input {
                    let input = self.base.get_input(&v.source);
                    values[i] = Value::Color(input.load_pixel(x, y)).convert_to(v.ty);
                }
            }
            for step in &self.steps {
                let args: Vec<Value> = step.inputs.iter().map(|i| values[*i].clone()).collect();
                let produced = (step.function)(&args);
                for (slot, value) in step.outputs.iter().zip(produced) { values[*slot] = value; }
            }
            for identifier in &self.parameter_identifiers {
                if let Some(out) = outputs.get_mut(identifier) {
                    let var = self.output_map.get(identifier).copied().unwrap_or(0);
                    let value = values.get(var).cloned().unwrap_or(Value::None);
                    if self.is_single_value { out.set_single_value(value); }
                    else { out.store_pixel(x, y, value.to_color()); }
                }
            }
        });
        self.base.results = outputs;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke() {

    fn double(args: &[Value]) -> Vec<Value> { vec![Value::Float(args[0].to_float() * 2.0)] }
    let mut op = MultiFunctionProcedureOperation::new(
        Context::default(), true, ComputeContext::default());
    let input = op.add_variable(VariableKind::Input, ResultType::Float, "in");
    let outs = op.add_step("double", vec![input], &[ResultType::Float], double);
    op.mark_output("out", outs[0]);
    op.base.map_input_to_result("in", Result::single(ResultType::Float, Value::Float(4.0)));
    op.execute();
    assert_eq!(op.base.take_result("out").get_float_default(), 8.0);
    }
}
