// Compositor result: typed storage, precision, sharing, reference counting, transforms.
//
// Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
// (upstream commit 7d892b4e). Written, not yet verified: this program
// writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/intern/result.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1279;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU textures/pool modelled as CPU storage and format descriptors; OCIO conversion omitted";

use std::collections::HashMap;

/// Value categories a compositor result can carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResultType { Float, Color, Float2, Float3, Float4, Int, Int2, Int3, Int4,
                      Bool, Float4x4, Menu, Quaternion, String, Object, Image, Font,
                      Scene, Text, Mask, Bundle, Closure }

impl ResultType {
    /// Whether values of this type can exist only as a single value, never a texture.
    pub fn is_single_value_only(self) -> bool {
        matches!(self, ResultType::String | ResultType::Object | ResultType::Image
                 | ResultType::Font | ResultType::Scene | ResultType::Text
                 | ResultType::Mask | ResultType::Bundle | ResultType::Closure
                 | ResultType::Menu | ResultType::Float4x4 | ResultType::Quaternion)
    }
    pub fn channel_count(self) -> u32 {
        match self {
            ResultType::Float | ResultType::Int | ResultType::Bool | ResultType::Menu => 1,
            ResultType::Float2 | ResultType::Int2 => 2,
            ResultType::Float3 | ResultType::Int3 => 3,
            ResultType::Color | ResultType::Float4 | ResultType::Int4 | ResultType::Quaternion => 4,
            ResultType::Float4x4 => 16,
            _ => 0,
        }
    }
}

/// How an input is realized before an operation consumes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputRealizationMode { None, OnDomain, SingleValue }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputDescriptor { pub result_type: ResultType, pub realization: InputRealizationMode }

/// A realized domain: size in texels plus the transform from result space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Domain {
    pub size: [i32; 2],
    pub translation: [f32; 2],
    pub scale: [f32; 2],
    pub rotation: f32,
}
impl Domain {
    pub fn identity(size: [i32; 2]) -> Self {
        Self { size, translation: [0.0, 0.0], scale: [1.0, 1.0], rotation: 0.0 }
    }
    pub fn is_identity_transform(&self) -> bool {
        self.translation == [0.0, 0.0] && self.scale == [1.0, 1.0] && self.rotation == 0.0
    }
    /// Apply the domain transform to a texel coordinate.
    pub fn transform_point(&self, p: [f32; 2]) -> [f32; 2] {
        let (s, c) = self.rotation.sin_cos();
        let x = p[0] * self.scale[0];
        let y = p[1] * self.scale[1];
        [x * c - y * s + self.translation[0], x * s + y * c + self.translation[1]]
    }
}

/// Stand-in result: typed payload plus reference counting and sharing.
#[derive(Clone, Debug, PartialEq)]
pub struct Result {
    pub result_type: ResultType,
    pub domain: Domain,
    pub single_value: [f32; 4],
    pub texels: Vec<[f32; 4]>,
    pub allocated: bool,
    pub invalid: bool,
    pub reference_count: i32,
    pub shared_from: Option<String>,
}
impl Result {
    pub fn new(result_type: ResultType) -> Self {
        Self { result_type, domain: Domain::identity([0, 0]), single_value: [0.0; 4],
               texels: Vec::new(), allocated: false, invalid: false,
               reference_count: 0, shared_from: None }
    }
    pub fn allocate_texture(&mut self, domain: Domain) {
        self.domain = domain;
        let n = (domain.size[0].max(0) * domain.size[1].max(0)) as usize;
        self.texels = vec![[0.0; 4]; n];
        self.allocated = true;
        self.invalid = false;
    }
    pub fn allocate_single_value(&mut self, value: [f32; 4]) {
        self.single_value = value;
        self.domain = Domain::identity([1, 1]);
        self.allocated = true;
        self.invalid = false;
    }
    pub fn allocate_invalid(&mut self) {
        self.allocated = true;
        self.invalid = true;
        self.texels.clear();
    }
    pub fn should_compute(&self) -> bool { !self.allocated }
    pub fn share_data(&mut self, other: &Result, source_id: &str) {
        self.result_type = other.result_type;
        self.domain = other.domain;
        self.single_value = other.single_value;
        self.texels = other.texels.clone();
        self.allocated = other.allocated;
        self.invalid = other.invalid;
        self.shared_from = Some(source_id.to_string());
    }
    pub fn set_reference_count(&mut self, count: i32) { self.reference_count = count; }
    /// Returns true when the last reference went away and data was freed.
    pub fn decrement_reference_count(&mut self) -> bool {
        self.reference_count -= 1;
        if self.reference_count <= 0 { self.free(); true } else { false }
    }
    pub fn free(&mut self) {
        self.texels.clear();
        self.allocated = false;
    }
    pub fn load(&self, x: i32, y: i32) -> [f32; 4] {
        if self.texels.is_empty() { return self.single_value; }
        let cx = x.clamp(0, (self.domain.size[0] - 1).max(0));
        let cy = y.clamp(0, (self.domain.size[1] - 1).max(0));
        self.texels[(cy * self.domain.size[0] + cx) as usize]
    }
    pub fn store(&mut self, x: i32, y: i32, value: [f32; 4]) {
        if x < 0 || y < 0 || x >= self.domain.size[0] || y >= self.domain.size[1] { return; }
        let idx = (y * self.domain.size[0] + x) as usize;
        if idx < self.texels.len() { self.texels[idx] = value; }
    }
}

/// Operation base state: declared inputs, mapped input results, own results.
#[derive(Clone, Debug, Default)]
pub struct OperationCore {
    pub inputs: HashMap<String, Result>,
    pub input_descriptors: HashMap<String, InputDescriptor>,
    pub results: HashMap<String, Result>,
    pub evaluated: bool,
    pub cancelled: bool,
}
impl OperationCore {
    pub fn new() -> Self { Self::default() }
    pub fn populate_result(&mut self, identifier: &str, result_type: ResultType) {
        self.results.entry(identifier.to_string()).or_insert_with(|| Result::new(result_type));
    }
    pub fn declare_input_descriptor(&mut self, identifier: &str, descriptor: InputDescriptor) {
        self.input_descriptors.insert(identifier.to_string(), descriptor);
    }
    pub fn get_input_descriptor(&self, identifier: &str) -> Option<InputDescriptor> {
        self.input_descriptors.get(identifier).copied()
    }
    pub fn map_input_to_result(&mut self, identifier: &str, result: Result) {
        self.inputs.insert(identifier.to_string(), result);
    }
    pub fn get_input(&self, identifier: &str) -> Option<&Result> { self.inputs.get(identifier) }
    pub fn get_result(&self, identifier: &str) -> Option<&Result> { self.results.get(identifier) }
    pub fn get_result_mut(&mut self, identifier: &str) -> Option<&mut Result> {
        self.results.get_mut(identifier)
    }
    /// Domain is the largest input domain; identity when there are no inputs.
    pub fn compute_domain(&self) -> Domain {
        let mut best = Domain::identity([0, 0]);
        for input in self.inputs.values() {
            if input.domain.size[0] * input.domain.size[1]
                > best.size[0] * best.size[1] {
                best = input.domain;
            }
        }
        best
    }
    /// Allocate every still-unallocated output as invalid (cancelled/undefined path).
    pub fn allocate_default_remaining_outputs(&mut self) {
        for result in self.results.values_mut() {
            if result.should_compute() { result.allocate_invalid(); }
        }
    }
    pub fn release_inputs(&mut self) { self.inputs.clear(); }
    pub fn free_results(&mut self) {
        for result in self.results.values_mut() { result.free(); }
    }
}

/// Storage precision of a result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultPrecision { Half, Full }

/// GPU texture format descriptor derived from type and precision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextureFormat {
    pub name: &'static str,
    pub channels: u32,
    pub bytes_per_channel: u32,
}
impl TextureFormat {
    pub fn texel_bytes(&self) -> u32 { self.channels * self.bytes_per_channel }
}

/// Format for a result type at a precision; `None` for single-value-only types.
pub fn gpu_texture_format(result_type: ResultType, precision: ResultPrecision)
    -> Option<TextureFormat> {
    let half = precision == ResultPrecision::Half;
    let fmt = |name, channels, bytes| Some(TextureFormat { name, channels, bytes_per_channel: bytes });
    match result_type {
        ResultType::Float => if half { fmt("SFLOAT_16", 1, 2) } else { fmt("SFLOAT_32", 1, 4) },
        ResultType::Color | ResultType::Float4 => {
            if half { fmt("SFLOAT_16_16_16_16", 4, 2) } else { fmt("SFLOAT_32_32_32_32", 4, 4) }
        }
        ResultType::Float3 => {
            if half { fmt("SFLOAT_16_16_16_16", 4, 2) } else { fmt("SFLOAT_32_32_32_32", 4, 4) }
        }
        ResultType::Float2 => {
            if half { fmt("SFLOAT_16_16", 2, 2) } else { fmt("SFLOAT_32_32", 2, 4) }
        }
        ResultType::Int => fmt("SINT_32", 1, 4),
        ResultType::Int2 => fmt("SINT_32_32", 2, 4),
        ResultType::Int3 | ResultType::Int4 => fmt("SINT_32_32_32_32", 4, 4),
        ResultType::Bool => fmt("UINT_8", 1, 1),
        _ => None,
    }
}

pub fn type_name(result_type: ResultType) -> &'static str {
    match result_type {
        ResultType::Float => "float", ResultType::Color => "color",
        ResultType::Float2 => "float2", ResultType::Float3 => "float3",
        ResultType::Float4 => "float4", ResultType::Int => "int",
        ResultType::Int2 => "int2", ResultType::Int3 => "int3",
        ResultType::Int4 => "int4", ResultType::Bool => "bool",
        ResultType::Float4x4 => "float4x4", ResultType::Menu => "menu",
        ResultType::Quaternion => "quaternion", ResultType::String => "string",
        ResultType::Object => "object", ResultType::Image => "image",
        ResultType::Font => "font", ResultType::Scene => "scene",
        ResultType::Text => "text", ResultType::Mask => "mask",
        ResultType::Bundle => "bundle", ResultType::Closure => "closure",
    }
}

/// Pool of reusable texture storages keyed by size and format name.
#[derive(Clone, Debug, Default)]
pub struct TexturePool {
    pub free: Vec<(String, [i32; 2], Vec<[f32; 4]>)>,
    pub allocations: u64,
    pub reuses: u64,
}
impl TexturePool {
    pub fn new() -> Self { Self::default() }
    pub fn get(&mut self, format: &str, size: [i32; 2]) -> Vec<[f32; 4]> {
        if let Some(index) = self.free.iter().position(|(f, s, _)| f == format && *s == size) {
            self.reuses += 1;
            let (_, _, mut texels) = self.free.remove(index);
            for texel in &mut texels { *texel = [0.0; 4]; }
            texels
        } else {
            self.allocations += 1;
            vec![[0.0; 4]; (size[0].max(0) * size[1].max(0)) as usize]
        }
    }
    pub fn release(&mut self, format: &str, size: [i32; 2], texels: Vec<[f32; 4]>) {
        self.free.push((format.to_string(), size, texels));
    }
}

/// Full result with precision, transform and binding state.
#[derive(Clone, Debug)]
pub struct FullResult {
    pub inner: Result,
    pub precision: ResultPrecision,
    pub transform: [[f32; 3]; 3],
    pub bound_as_texture: bool,
    pub bound_as_image: bool,
    pub on_gpu: bool,
}

impl FullResult {
    pub fn new(result_type: ResultType, precision: ResultPrecision) -> Self {
        Self { inner: Result::new(result_type), precision,
               transform: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
               bound_as_texture: false, bound_as_image: false, on_gpu: false }
    }
    pub fn result_type(&self) -> ResultType { self.inner.result_type }
    pub fn precision(&self) -> ResultPrecision { self.precision }
    pub fn is_single_value_only_type(&self) -> bool {
        self.inner.result_type.is_single_value_only()
    }
    pub fn gpu_texture_format(&self) -> Option<TextureFormat> {
        gpu_texture_format(self.inner.result_type, self.precision)
    }
    pub fn allocate_texture(&mut self, domain: Domain, pool: &mut TexturePool) {
        let format = self.gpu_texture_format().map(|f| f.name).unwrap_or("none");
        self.inner.domain = domain;
        self.inner.texels = pool.get(format, domain.size);
        self.inner.allocated = true;
        self.inner.invalid = false;
        self.on_gpu = true;
    }
    pub fn allocate_single_value(&mut self, value: [f32; 4]) {
        self.inner.allocate_single_value(value);
    }
    pub fn allocate_invalid(&mut self) { self.inner.allocate_invalid(); }
    pub fn upload_to_gpu(&mut self) { self.on_gpu = true; }
    pub fn download_to_cpu(&mut self) { self.on_gpu = false; }
    pub fn bind_as_texture(&mut self) { self.bound_as_texture = true; }
    pub fn unbind_as_texture(&mut self) { self.bound_as_texture = false; }
    pub fn bind_as_image(&mut self) { self.bound_as_image = true; }
    pub fn unbind_as_image(&mut self) { self.bound_as_image = false; }
    /// Binding a single value as a texture uploads it as a 1x1 texture.
    pub fn bind_as_texture_or_single_value(&mut self) {
        if self.inner.texels.is_empty() && self.inner.allocated {
            self.inner.texels = vec![self.inner.single_value];
            self.inner.domain = Domain::identity([1, 1]);
        }
        self.bind_as_texture();
    }
    pub fn unbind_as_texture_or_single_value(&mut self) { self.unbind_as_texture(); }
    pub fn share_data(&mut self, other: &FullResult) {
        self.inner.share_data(&other.inner, "shared");
        self.precision = other.precision;
        self.transform = other.transform;
    }
    pub fn set_transformation(&mut self, transform: [[f32; 3]; 3]) {
        self.transform = transform;
    }
    pub fn transform(&self) -> [[f32; 3]; 3] { self.transform }
    /// Realization is needed when the transform is not identity.
    pub fn get_realization_options(&self) -> (bool, Domain) {
        let identity = self.transform == [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        (!identity, self.inner.domain)
    }
    pub fn set_reference_count(&mut self, count: i32) { self.inner.set_reference_count(count); }
    pub fn decrement_reference_count(&mut self) -> bool { self.inner.decrement_reference_count() }
    pub fn release(&mut self, pool: &mut TexturePool) {
        // Mirror upstream Result::release: decrement, and only when the
        // count reaches zero free the data, returning pooled texture
        // storage to the pool. The texels must be taken before freeing,
        // since free() clears them.
        self.inner.reference_count -= 1;
        if self.inner.reference_count != 0 {
            return;
        }
        if !self.inner.texels.is_empty() {
            let format = self.gpu_texture_format().map(|f| f.name).unwrap_or("none");
            let texels = std::mem::take(&mut self.inner.texels);
            pool.release(format, self.inner.domain.size, texels);
        }
        self.inner.free();
    }
    pub fn should_compute(&self) -> bool { self.inner.should_compute() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_and_pool() {
        assert_eq!(gpu_texture_format(ResultType::Color, ResultPrecision::Half).unwrap().name,
                   "SFLOAT_16_16_16_16");
        assert!(gpu_texture_format(ResultType::String, ResultPrecision::Full).is_none());
        assert_eq!(type_name(ResultType::Quaternion), "quaternion");
        let mut pool = TexturePool::new();
        let mut result = FullResult::new(ResultType::Color, ResultPrecision::Half);
        result.allocate_texture(Domain::identity([2, 2]), &mut pool);
        result.set_reference_count(1);
        result.release(&mut pool);
        let mut again = FullResult::new(ResultType::Color, ResultPrecision::Half);
        again.allocate_texture(Domain::identity([2, 2]), &mut pool);
        assert_eq!(pool.reuses, 1);
        assert!(!again.should_compute());
    }

    #[test]
    fn single_value_binding() {
        let mut result = FullResult::new(ResultType::Float, ResultPrecision::Full);
        result.allocate_single_value([4.0, 0.0, 0.0, 0.0]);
        result.bind_as_texture_or_single_value();
        assert!(result.bound_as_texture);
        assert_eq!(result.inner.load(0, 0)[0], 4.0);
    }
}
