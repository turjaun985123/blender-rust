//! Shader operation: links node inputs, generates shader code, binds resources.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/intern/shader_operation.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1243;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: material/GPU binding modelled as plans; code generation implemented as text emission";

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

/// How a node input is linked into the generated shader.
#[derive(Clone, Debug, PartialEq)]
pub enum InputLink {
    Unavailable,
    Constant([f32; 4]),
    Implicit(String),
    Internal(String),
    External(String),
}

/// A planned resource binding for dispatch.
#[derive(Clone, Debug, PartialEq)]
pub struct BindingPlan {
    pub name: String,
    pub slot: u32,
    pub is_image: bool,
    pub result_type: ResultType,
}

/// An operation executing a generated compute shader over a domain.
#[derive(Clone, Debug, Default)]
pub struct ShaderOperation {
    pub core: OperationCore,
    pub node_name: String,
    pub links: HashMap<String, InputLink>,
    pub material_resources: Vec<String>,
}

impl ShaderOperation {
    pub fn new(node_name: &str) -> Self {
        Self { core: OperationCore::new(), node_name: node_name.to_string(),
               links: HashMap::new(), material_resources: Vec::new() }
    }

    pub fn link_node_input_unavailable(&mut self, identifier: &str) {
        self.links.insert(identifier.to_string(), InputLink::Unavailable);
    }
    pub fn link_node_input_constant(&mut self, identifier: &str, value: [f32; 4]) {
        self.links.insert(identifier.to_string(), InputLink::Constant(value));
    }
    pub fn link_node_input_implicit(&mut self, identifier: &str, implicit: &str) {
        self.links.insert(identifier.to_string(), InputLink::Implicit(implicit.to_string()));
    }
    pub fn link_node_input_internal(&mut self, identifier: &str, source: &str) {
        self.links.insert(identifier.to_string(), InputLink::Internal(source.to_string()));
    }
    pub fn link_node_input_external(&mut self, identifier: &str, source: &str) {
        self.links.insert(identifier.to_string(), InputLink::External(source.to_string()));
    }

    /// Link every declared input according to how it is connected.
    pub fn link_node_inputs(&mut self, inputs: &[(&str, Option<&str>, Option<[f32; 4]>)]) {
        for (identifier, source, constant) in inputs {
            match (source, constant) {
                (Some(source), _) => self.link_node_input_external(identifier, source),
                (None, Some(value)) => self.link_node_input_constant(identifier, *value),
                (None, None) => self.link_node_input_unavailable(identifier),
            }
        }
    }

    pub fn get_source_output_type(&self, identifier: &str) -> Option<ResultType> {
        self.core.get_input(identifier).map(|r| r.result_type)
            .or_else(|| self.core.get_input_descriptor(identifier).map(|d| d.result_type))
    }

    pub fn declare_operation_input(&mut self, identifier: &str, result_type: ResultType) {
        let realization = if result_type.is_single_value_only() {
            InputRealizationMode::SingleValue
        } else {
            InputRealizationMode::OnDomain
        };
        self.core.declare_input_descriptor(identifier,
            InputDescriptor { result_type, realization });
    }

    pub fn populate_operation_result(&mut self, identifier: &str, result_type: ResultType) {
        self.core.populate_result(identifier, result_type);
    }

    pub fn populate_results_for_node(&mut self, outputs: &[(&str, ResultType)]) {
        for (identifier, result_type) in outputs {
            self.populate_operation_result(identifier, *result_type);
        }
    }

    /// Type conversion needed when a linked source type differs from the input.
    pub fn convert_input_link_type(source: ResultType, target: ResultType) -> Option<String> {
        if source == target { return None; }
        Some(format!("convert_{}_to_{}", type_word(source), type_word(target)))
    }

    pub fn generate_code_for_inputs(&self) -> String {
        let mut code = String::new();
        let mut names: Vec<&String> = self.links.keys().collect();
        names.sort();
        for name in names {
            match &self.links[name] {
                InputLink::Unavailable => {
                    code.push_str(&format!("  /* {name}: unavailable, default */\n"));
                }
                InputLink::Constant(v) => {
                    code.push_str(&format!(
                        "  float4 {name} = float4({}, {}, {}, {});\n", v[0], v[1], v[2], v[3]));
                }
                InputLink::Implicit(kind) => {
                    code.push_str(&format!("  float4 {name} = implicit_{kind}();\n"));
                }
                InputLink::Internal(source) | InputLink::External(source) => {
                    code.push_str(&format!("  float4 {name} = texture_load({source}_tx, texel);\n"));
                }
            }
        }
        code
    }

    pub fn generate_code_for_outputs(&self) -> String {
        let mut code = String::new();
        let mut names: Vec<&String> = self.core.results.keys().collect();
        names.sort();
        for name in names {
            code.push_str(&format!("  imageStore({name}_img, texel, {name});\n"));
        }
        code
    }

    pub fn generate_code(&self) -> String {
        format!("void main() {{\n  int2 texel = int2(gl_GlobalInvocationID.xy);\n{}{}}}\n",
                self.generate_code_for_inputs(), self.generate_code_for_outputs())
    }

    pub fn construct_material(&mut self, resources: &[&str]) {
        self.material_resources = resources.iter().map(|r| r.to_string()).collect();
    }

    pub fn bind_material_resources(&self) -> Vec<BindingPlan> {
        self.material_resources.iter().enumerate().map(|(i, name)| BindingPlan {
            name: name.clone(), slot: i as u32, is_image: false,
            result_type: ResultType::Color,
        }).collect()
    }

    pub fn bind_inputs(&self) -> Vec<BindingPlan> {
        let mut names: Vec<&String> = self.core.input_descriptors.keys().collect();
        names.sort();
        names.iter().enumerate().map(|(i, name)| BindingPlan {
            name: (*name).clone(), slot: i as u32, is_image: false,
            result_type: self.core.input_descriptors[*name].result_type,
        }).collect()
    }

    pub fn bind_outputs(&self) -> Vec<BindingPlan> {
        let mut names: Vec<&String> = self.core.results.keys().collect();
        names.sort();
        names.iter().enumerate().map(|(i, name)| BindingPlan {
            name: (*name).clone(), slot: i as u32, is_image: true,
            result_type: self.core.results[*name].result_type,
        }).collect()
    }

    /// Execute: allocate outputs on the computed domain and return the
    /// dispatch plan (workgroups) for the generated shader.
    pub fn execute(&mut self) -> [i32; 2] {
        let domain = self.core.compute_domain();
        let identifiers: Vec<String> = self.core.results.keys().cloned().collect();
        for identifier in identifiers {
            if let Some(result) = self.core.get_result_mut(&identifier) {
                if result.should_compute() {
                    if result.result_type.is_single_value_only() {
                        result.allocate_single_value([0.0; 4]);
                    } else {
                        result.allocate_texture(domain);
                    }
                }
            }
        }
        self.core.evaluated = true;
        [(domain.size[0] + 15) / 16, (domain.size[1] + 15) / 16]
    }
}

fn type_word(result_type: ResultType) -> &'static str {
    match result_type {
        ResultType::Float => "float", ResultType::Color => "color",
        ResultType::Float2 => "float2", ResultType::Float3 => "float3",
        ResultType::Float4 => "float4", ResultType::Int => "int",
        ResultType::Int2 => "int2", ResultType::Int3 => "int3",
        ResultType::Int4 => "int4", ResultType::Bool => "bool",
        _ => "value",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_code_and_bindings() {
        let mut op = ShaderOperation::new("Mix");
        op.declare_operation_input("Image", ResultType::Color);
        op.populate_results_for_node(&[("Image", ResultType::Color)]);
        op.link_node_inputs(&[("Image", Some("prev"), None),
                              ("Factor", None, Some([0.5, 0.0, 0.0, 0.0]))]);
        let code = op.generate_code();
        assert!(code.contains("texture_load(prev_tx, texel)"));
        assert!(code.contains("imageStore(Image_img, texel, Image)"));
        assert_eq!(op.bind_outputs()[0].is_image, true);
        assert_eq!(ShaderOperation::convert_input_link_type(
            ResultType::Float, ResultType::Color).unwrap(), "convert_float_to_color");
        assert!(ShaderOperation::convert_input_link_type(
            ResultType::Color, ResultType::Color).is_none());
        let mut input = Result::new(ResultType::Color);
        input.allocate_texture(Domain::identity([32, 16]));
        op.core.map_input_to_result("Image", input);
        assert_eq!(op.execute(), [2, 1]);
    }
}
