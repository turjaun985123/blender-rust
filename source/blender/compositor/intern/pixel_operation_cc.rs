//! Pixel operation: domain computation and reference counting for compiled pixel nodes.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/intern/pixel_operation.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 314;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: shader compile units modelled as node lists; GPU binding omitted";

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

/// One node inside a pixel compile unit.
#[derive(Clone, Debug, PartialEq)]
pub struct PixelNode {
    pub name: String,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub single_value: bool,
}

/// A pixel operation compiles several pixel nodes into one shader; its domain
/// is the union of the domains its inputs are realized on.
#[derive(Clone, Debug, Default)]
pub struct PixelOperation {
    pub core: OperationCore,
    pub nodes: Vec<PixelNode>,
    pub log_lines: Vec<String>,
}

impl PixelOperation {
    pub fn new(nodes: Vec<PixelNode>) -> Self {
        Self { core: OperationCore::new(), nodes, log_lines: Vec::new() }
    }

    /// The operation domain: largest input domain, identity transform.
    pub fn compute_domain(&self) -> Domain {
        let mut domain = self.core.compute_domain();
        domain.translation = [0.0, 0.0];
        domain.scale = [1.0, 1.0];
        domain.rotation = 0.0;
        domain
    }

    /// A single node's domain is the domain of its largest realized input.
    pub fn compute_node_domain(&self, node: &PixelNode) -> Domain {
        let mut best = Domain::identity([1, 1]);
        for input in &node.inputs {
            if let Some(result) = self.core.get_input(input) {
                if result.domain.size[0] * result.domain.size[1]
                    > best.size[0] * best.size[1] {
                    best = result.domain;
                }
            }
        }
        best
    }

    pub fn get_output_identifier_from_output_socket(node_name: &str, socket: &str) -> String {
        format!("{node_name}:{socket}")
    }

    /// How many internal consumers an input has inside the compile unit.
    pub fn get_internal_input_reference_count(&self, identifier: &str) -> i32 {
        self.nodes.iter()
            .flat_map(|n| n.inputs.iter())
            .filter(|input| input.as_str() == identifier)
            .count() as i32
    }

    /// Reference counts: external users plus internal consumers.
    pub fn compute_results_reference_counts(&mut self, external_users: &HashMap<String, i32>) {
        let identifiers: Vec<String> = self.core.results.keys().cloned().collect();
        for identifier in identifiers {
            let external = external_users.get(&identifier).copied().unwrap_or(0);
            let internal = self.get_internal_input_reference_count(&identifier);
            if let Some(result) = self.core.get_result_mut(&identifier) {
                result.set_reference_count(external + internal);
            }
        }
    }

    pub fn is_single_value(&self) -> bool {
        !self.nodes.is_empty() && self.nodes.iter().all(|n| n.single_value)
    }

    pub fn log_data(&mut self) {
        self.log_lines.push(format!("pixel operation nodes={} domain={:?}",
                                    self.nodes.len(), self.compute_domain().size));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domain_and_refcounts() {
        let node = PixelNode { name: "Blur".into(), inputs: vec!["Image".into()],
                               outputs: vec!["Image".into()], single_value: false };
        let mut op = PixelOperation::new(vec![node]);
        let mut input = Result::new(ResultType::Color);
        input.allocate_texture(Domain::identity([8, 4]));
        op.core.map_input_to_result("Image", input);
        op.core.populate_result("Image", ResultType::Color);
        assert_eq!(op.compute_domain().size, [8, 4]);
        let mut external = HashMap::new();
        external.insert("Image".to_string(), 2);
        op.compute_results_reference_counts(&external);
        assert_eq!(op.core.get_result("Image").unwrap().reference_count, 3);
        assert_eq!(PixelOperation::get_output_identifier_from_output_socket("Blur", "Image"),
                   "Blur:Image");
    }
}
