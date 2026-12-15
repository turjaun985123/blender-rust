//! Realizes an input result onto a target domain (resampling with transform).
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/intern/realize_on_domain_operation.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 364;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU realization modelled as a dispatch plan; CPU path implemented";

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

/// Interpolation used when realizing onto a domain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation { Nearest, Bilinear, Bicubic }

/// A planned GPU dispatch for realization.
#[derive(Clone, Debug, PartialEq)]
pub struct RealizeDispatchPlan {
    pub shader_name: String,
    pub workgroups: [i32; 2],
    pub domain: Domain,
}

/// Realizes an input onto a target domain, applying the corrective transform
/// between the input domain and the target domain.
#[derive(Clone, Debug)]
pub struct RealizeOnDomainOperation {
    pub core: OperationCore,
    pub target_domain: Domain,
    pub interpolation: Interpolation,
    pub use_gpu: bool,
}

impl RealizeOnDomainOperation {
    pub fn new(target_domain: Domain, interpolation: Interpolation, use_gpu: bool) -> Self {
        let mut core = OperationCore::new();
        core.populate_result("Output", ResultType::Color);
        Self { core, target_domain, interpolation, use_gpu }
    }

    /// Translation that aligns the input domain origin with the target origin.
    pub fn compute_corrective_translation(input: &Domain, target: &Domain) -> [f32; 2] {
        [target.translation[0] - input.translation[0],
         target.translation[1] - input.translation[1]]
    }

    /// Jacobian of the domain transform (rotation composed with scale).
    pub fn compute_jacobian(domain: &Domain) -> [[f32; 2]; 2] {
        let (s, c) = domain.rotation.sin_cos();
        [[c * domain.scale[0], -s * domain.scale[1]],
         [s * domain.scale[0], c * domain.scale[1]]]
    }

    pub fn get_realization_shader_name(result_type: ResultType, interpolation: Interpolation)
        -> String {
        let kind = match result_type {
            ResultType::Color | ResultType::Float4 => "color",
            ResultType::Float3 => "float3",
            ResultType::Float2 => "float2",
            ResultType::Int | ResultType::Int2 | ResultType::Int3 | ResultType::Int4 => "int",
            _ => "float",
        };
        let interp = match interpolation {
            Interpolation::Nearest => "nearest",
            Interpolation::Bilinear => "bilinear",
            Interpolation::Bicubic => "bicubic",
        };
        format!("compositor_realize_on_domain_{kind}_{interp}")
    }

    pub fn realize_on_domain_gpu(&self, result_type: ResultType) -> RealizeDispatchPlan {
        RealizeDispatchPlan {
            shader_name: Self::get_realization_shader_name(result_type, self.interpolation),
            workgroups: [(self.target_domain.size[0] + 15) / 16,
                         (self.target_domain.size[1] + 15) / 16],
            domain: self.target_domain,
        }
    }

    /// CPU realization: inverse-map each target texel into input space and sample.
    pub fn realize_on_domain_cpu(&mut self) {
        let Some(input) = self.core.get_input("Input").cloned() else { return };
        let correction = Self::compute_corrective_translation(&input.domain, &self.target_domain);
        let mut output = Result::new(input.result_type);
        output.allocate_texture(self.target_domain);
        for y in 0..self.target_domain.size[1] {
            for x in 0..self.target_domain.size[0] {
                let p = self.target_domain.transform_point([x as f32, y as f32]);
                let sx = p[0] - correction[0];
                let sy = p[1] - correction[1];
                let value = match self.interpolation {
                    Interpolation::Nearest => input.load(sx.round() as i32, sy.round() as i32),
                    _ => bilinear(&input, sx, sy),
                };
                output.store(x, y, value);
            }
        }
        self.core.results.insert("Output".to_string(), output);
    }

    pub fn execute(&mut self) -> Option<RealizeDispatchPlan> {
        let result_type = self.core.get_input("Input")
            .map(|r| r.result_type).unwrap_or(ResultType::Color);
        if self.use_gpu {
            Some(self.realize_on_domain_gpu(result_type))
        } else {
            self.realize_on_domain_cpu();
            None
        }
    }

    pub fn compute_domain(&self) -> Domain { self.target_domain }

    /// Realization is only needed when domains differ in size or transform.
    pub fn construct_if_needed(input: &Domain, target: &Domain) -> bool {
        input.size != target.size || !input.is_identity_transform()
            || !target.is_identity_transform()
    }
}

fn bilinear(input: &Result, x: f32, y: f32) -> [f32; 4] {
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;
    let mut out = [0.0f32; 4];
    for ch in 0..4 {
        let top = input.load(x0, y0)[ch] * (1.0 - fx) + input.load(x0 + 1, y0)[ch] * fx;
        let bottom = input.load(x0, y0 + 1)[ch] * (1.0 - fx)
            + input.load(x0 + 1, y0 + 1)[ch] * fx;
        out[ch] = top * (1.0 - fy) + bottom * fy;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_identity_realization() {
        let mut op = RealizeOnDomainOperation::new(
            Domain::identity([2, 2]), Interpolation::Nearest, false);
        let mut input = Result::new(ResultType::Color);
        input.allocate_texture(Domain::identity([2, 2]));
        input.store(1, 0, [1.0, 0.0, 0.0, 1.0]);
        op.core.map_input_to_result("Input", input);
        assert!(op.execute().is_none());
        assert_eq!(op.core.get_result("Output").unwrap().load(1, 0), [1.0, 0.0, 0.0, 1.0]);
        assert!(!RealizeOnDomainOperation::construct_if_needed(
            &Domain::identity([2, 2]), &Domain::identity([2, 2])));
        assert_eq!(RealizeOnDomainOperation::get_realization_shader_name(
            ResultType::Color, Interpolation::Bilinear),
            "compositor_realize_on_domain_color_bilinear");
    }
}
