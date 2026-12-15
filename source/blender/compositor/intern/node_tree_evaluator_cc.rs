//! Node tree evaluator: walks the schedule, builds operations and pixel compile units.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/intern/node_tree_evaluator.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 727;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: node operations modelled as named units; pixel compile unit limits approximated";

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

/// Limits for one pixel compile unit before it must be flushed.
pub const MAX_PIXEL_UNIT_INPUTS: usize = 16;
pub const MAX_PIXEL_UNIT_OUTPUTS: usize = 16;

/// A scheduled node to evaluate.
#[derive(Clone, Debug, PartialEq)]
pub struct EvalNode {
    pub name: String,
    pub is_pixel: bool,
    pub is_zone: bool,
    pub single_value: bool,
    pub inputs: Vec<(String, Option<(String, String)>)>, // id, (node, output)
    pub outputs: Vec<(String, ResultType)>,
}

/// Evaluates a scheduled node tree into results keyed "node:output".
#[derive(Clone, Debug, Default)]
pub struct NodeTreeEvaluator {
    pub results: HashMap<String, Result>,
    pub pixel_compile_unit: Vec<String>,
    pub evaluated_nodes: Vec<String>,
    pub cancelled: bool,
}

impl NodeTreeEvaluator {
    pub fn new() -> Self { Self::default() }

    pub fn get_result_from_output_socket(&self, node: &str, output: &str) -> Option<&Result> {
        self.results.get(&format!("{node}:{output}"))
    }

    pub fn cancel_evaluation(&mut self) { self.cancelled = true; }

    pub fn is_pixel_node_single_value(node: &EvalNode) -> bool { node.single_value }

    pub fn pixel_compile_unit_has_too_many_inputs(&self, nodes: &[EvalNode]) -> bool {
        let count: usize = self.pixel_compile_unit.iter()
            .filter_map(|name| nodes.iter().find(|n| &n.name == name))
            .map(|n| n.inputs.len()).sum();
        count > MAX_PIXEL_UNIT_INPUTS
    }

    pub fn pixel_compile_unit_has_too_many_outputs(&self, nodes: &[EvalNode]) -> bool {
        let count: usize = self.pixel_compile_unit.iter()
            .filter_map(|name| nodes.iter().find(|n| &n.name == name))
            .map(|n| n.outputs.len()).sum();
        count > MAX_PIXEL_UNIT_OUTPUTS
    }

    pub fn is_pixel_compile_unit_single_value(&self, nodes: &[EvalNode]) -> bool {
        !self.pixel_compile_unit.is_empty() && self.pixel_compile_unit.iter()
            .filter_map(|name| nodes.iter().find(|n| &n.name == name))
            .all(|n| n.single_value)
    }

    pub fn should_compile_pixel_compile_unit(&self, nodes: &[EvalNode]) -> bool {
        !self.pixel_compile_unit.is_empty()
            && (self.pixel_compile_unit_has_too_many_inputs(nodes)
                || self.pixel_compile_unit_has_too_many_outputs(nodes))
    }

    pub fn add_node_to_pixel_compile_unit(&mut self, node: &EvalNode) {
        self.pixel_compile_unit.push(node.name.clone());
    }

    pub fn reset_pixel_compile_unit(&mut self) { self.pixel_compile_unit.clear(); }

    /// Domain of a pixel node: largest linked input domain, else 1x1.
    pub fn compute_pixel_node_domain(&self, node: &EvalNode) -> Domain {
        let mut best = Domain::identity([1, 1]);
        for (_, link) in &node.inputs {
            if let Some((from_node, from_output)) = link {
                if let Some(result) = self.get_result_from_output_socket(from_node, from_output) {
                    if result.domain.size[0] * result.domain.size[1]
                        > best.size[0] * best.size[1] {
                        best = result.domain;
                    }
                }
            }
        }
        best
    }

    /// Map a node's inputs to existing results; unlinked inputs get defaults.
    pub fn map_node_operation_inputs_to_their_results(&self, node: &EvalNode)
        -> HashMap<String, Result> {
        let mut mapped = HashMap::new();
        for (identifier, link) in &node.inputs {
            match link {
                Some((from_node, from_output)) => {
                    if let Some(result) =
                        self.get_result_from_output_socket(from_node, from_output) {
                        mapped.insert(identifier.clone(), result.clone());
                    }
                }
                None => {
                    let mut default = Result::new(ResultType::Float);
                    default.allocate_single_value([0.0; 4]);
                    mapped.insert(identifier.clone(), default);
                }
            }
        }
        mapped
    }

    pub fn map_unlinked_input(&self, result_type: ResultType, default: [f32; 4]) -> Result {
        let mut result = Result::new(result_type);
        result.allocate_single_value(default);
        result
    }

    fn store_outputs(&mut self, node: &EvalNode, outputs: HashMap<String, Result>) {
        for (identifier, result_type) in &node.outputs {
            let result = outputs.get(identifier).cloned()
                .unwrap_or_else(|| {
                    let mut invalid = Result::new(*result_type);
                    invalid.allocate_invalid();
                    invalid
                });
            self.results.insert(format!("{}:{}", node.name, identifier), result);
        }
        self.evaluated_nodes.push(node.name.clone());
    }

    pub fn evaluate_node<F: FnMut(&EvalNode, &HashMap<String, Result>) -> HashMap<String, Result>>(
        &mut self, node: &EvalNode, execute: &mut F) {
        let inputs = self.map_node_operation_inputs_to_their_results(node);
        let outputs = if self.cancelled { HashMap::new() } else { execute(node, &inputs) };
        self.store_outputs(node, outputs);
    }

    pub fn evaluate_zone<F: FnMut(&EvalNode, &HashMap<String, Result>) -> HashMap<String, Result>>(
        &mut self, node: &EvalNode, execute: &mut F) {
        self.evaluate_node(node, execute);
    }

    pub fn evaluate_pixel_compile_unit<F: FnMut(&EvalNode, &HashMap<String, Result>)
        -> HashMap<String, Result>>(&mut self, nodes: &[EvalNode], execute: &mut F) {
        let unit: Vec<EvalNode> = self.pixel_compile_unit.iter()
            .filter_map(|name| nodes.iter().find(|n| &n.name == name).cloned()).collect();
        for node in &unit {
            self.evaluate_node(node, execute);
        }
        self.reset_pixel_compile_unit();
    }

    /// Evaluate the whole schedule in order, batching pixel nodes into
    /// compile units and flushing when limits or node kinds demand it.
    pub fn evaluate<F: FnMut(&EvalNode, &HashMap<String, Result>) -> HashMap<String, Result>>(
        &mut self, schedule: &[EvalNode], mut execute: F) {
        for node in schedule {
            if self.cancelled {
                self.store_outputs(node, HashMap::new());
                continue;
            }
            if node.is_pixel && !node.is_zone {
                self.add_node_to_pixel_compile_unit(node);
                if self.should_compile_pixel_compile_unit(schedule) {
                    self.evaluate_pixel_compile_unit(schedule, &mut execute);
                }
            } else {
                if !self.pixel_compile_unit.is_empty() {
                    self.evaluate_pixel_compile_unit(schedule, &mut execute);
                }
                if node.is_zone {
                    self.evaluate_zone(node, &mut execute);
                } else {
                    self.evaluate_node(node, &mut execute);
                }
            }
        }
        if !self.pixel_compile_unit.is_empty() {
            self.evaluate_pixel_compile_unit(schedule, &mut execute);
        }
    }

    /// Reference counts for zone external inputs: one per consuming node.
    pub fn compute_zone_external_input_reference_counts(nodes: &[EvalNode])
        -> HashMap<String, i32> {
        let mut counts: HashMap<String, i32> = HashMap::new();
        for node in nodes {
            for (_, link) in &node.inputs {
                if let Some((from_node, from_output)) = link {
                    *counts.entry(format!("{from_node}:{from_output}")).or_insert(0) += 1;
                }
            }
        }
        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(name: &str, is_pixel: bool, link: Option<(&str, &str)>) -> EvalNode {
        EvalNode { name: name.into(), is_pixel, is_zone: false, single_value: false,
            inputs: vec![("In".into(), link.map(|(n, o)| (n.into(), o.into())))],
            outputs: vec![("Out".into(), ResultType::Float)] }
    }

    #[test]
    fn evaluates_in_order_with_links() {
        let schedule = vec![node("A", true, None), node("B", true, Some(("A", "Out"))),
                            node("Viewer", false, Some(("B", "Out")))];
        let mut evaluator = NodeTreeEvaluator::new();
        evaluator.evaluate(&schedule, |node, inputs| {
            let base = inputs.get("In").map(|r| r.single_value[0]).unwrap_or(0.0);
            let mut result = Result::new(ResultType::Float);
            result.allocate_single_value([base + 1.0, 0.0, 0.0, 0.0]);
            let mut out = HashMap::new();
            out.insert("Out".to_string(), result);
            let _ = node;
            out
        });
        assert_eq!(evaluator.evaluated_nodes, vec!["A", "B", "Viewer"]);
        assert_eq!(evaluator.get_result_from_output_socket("Viewer", "Out")
            .unwrap().single_value[0], 3.0);
    }
}
