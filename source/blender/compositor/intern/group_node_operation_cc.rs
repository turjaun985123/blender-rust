//! Group node operation.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/intern/group_node_operation.cc";
pub const ORIGINAL_LINES: u32 = 138;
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
pub struct Socket {
    pub identifier: String, pub kind: ResultType, pub available: bool,
    pub default_value: Value, pub linked_output: Option<String>,
    pub implicit_input: Option<ImplicitInputType>,
}
impl Socket {
    pub fn new(identifier: &str, kind: ResultType) -> Self {
        Self { identifier: identifier.to_string(), kind, available: true,
               default_value: Value::default_for(kind), linked_output: None,
               implicit_input: None }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ImplicitInputType { UniformImageCoordinates, SceneFrame }
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub identifier: String, pub idname: String,
    pub inputs: Vec<Socket>, pub outputs: Vec<Socket>,
    pub group_id: Option<u64>,
}
impl Node {
    pub fn is_group(&self) -> bool { self.group_id.is_some() }
}
#[derive(Clone, Debug, PartialEq)]
pub struct NodeTree {
    pub id: u64, pub name: String, pub nodes: Vec<Node>,
    pub interface_inputs: Vec<Socket>, pub interface_outputs: Vec<Socket>,
    pub missing: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputDescriptor {
    pub kind: ResultType, pub expects_single_value: bool,
    pub realization_none: bool, pub implicit_input: Option<ImplicitInputType>,
}
impl InputDescriptor {
    pub fn from_socket(socket: &Socket) -> Self {
        Self { kind: socket.kind, expects_single_value: false,
               realization_none: false, implicit_input: socket.implicit_input }
    }
}
pub fn is_socket_available(socket: &Socket) -> bool { socket.available }
#[derive(Clone, Debug, Default)]
pub struct Operation {
    pub inputs: std::collections::HashMap<String, Result>,
    pub results: std::collections::HashMap<String, Result>,
    pub input_descriptors: std::collections::HashMap<String, InputDescriptor>,
    pub warnings: Vec<(String, String)>,
}
impl Operation {
    pub fn declare_input_descriptor(&mut self, identifier: &str, descriptor: InputDescriptor) {
        self.input_descriptors.insert(identifier.to_string(), descriptor);
    }
    pub fn populate_result(&mut self, identifier: &str, kind: ResultType) {
        self.results.entry(identifier.to_string())
            .or_insert_with(|| Result::new(kind, ResultPrecision::Full));
    }
    pub fn get_result(&mut self, identifier: &str) -> &mut Result {
        self.results.entry(identifier.to_string())
            .or_insert_with(|| Result::new(ResultType::Float, ResultPrecision::Full))
    }
    pub fn get_input(&self, identifier: &str) -> Option<&Result> {
        self.inputs.get(identifier)
    }
    pub fn map_input_to_result(&mut self, identifier: &str, result: Result) {
        self.inputs.insert(identifier.to_string(), result);
    }
    pub fn allocate_default_remaining_outputs(&mut self) {
        for result in self.results.values_mut() {
            if result.single.is_none() && result.image.is_none() {
                result.allocate_single_value();
            }
        }
    }
}

pub const NODES_STACK_LIMIT: usize = 100;
#[derive(Clone, Debug)]
pub struct GroupNodeOperation {
    pub node: Node,
    pub operation: Operation,
    pub compute_context_path: Vec<String>,
    pub warnings: Vec<String>,
}
impl GroupNodeOperation {
    pub fn new(node: Node, compute_context_path: Vec<String>) -> Self {
        let mut operation = Operation::default();
        for input in &node.inputs {
            if !is_socket_available(input) { continue; }
            let mut descriptor = InputDescriptor::from_socket(input);
            descriptor.expects_single_value = false;
            descriptor.realization_none = true;
            operation.declare_input_descriptor(&input.identifier, descriptor);
        }
        for output in &node.outputs {
            if is_socket_available(output) {
                operation.populate_result(&output.identifier, output.kind);
            }
        }
        Self { node, operation, compute_context_path, warnings: Vec::new() }
    }
    pub fn get_node_group<'a>(&self, trees: &'a [NodeTree]) -> Option<&'a NodeTree> {
        let id = self.node.group_id?;
        trees.iter().find(|t| t.id == id)
    }
    pub fn execute(&mut self, trees: &[NodeTree],
                   evaluate_group: impl Fn(&NodeTree, &mut Operation, &[String])) {
        let Some(group) = self.get_node_group(trees).cloned() else {
            self.operation.allocate_default_remaining_outputs();
            return;
        };
        if group.missing {
            self.operation.allocate_default_remaining_outputs();
            return;
        }
        if self.compute_context_path.len() >= NODES_STACK_LIMIT {
            self.warnings.push("Stack limit reached. Group node is ignored.".to_string());
            self.operation.allocate_default_remaining_outputs();
            return;
        }
        let mut child_path = self.compute_context_path.clone();
        child_path.push(self.node.identifier.clone());
        let mut inner = Operation::default();
        for input in &group.interface_inputs {
            inner.declare_input_descriptor(&input.identifier,
                                           InputDescriptor::from_socket(input));
        }
        for output in &group.interface_outputs {
            inner.populate_result(&output.identifier, output.kind);
        }
        self.set_reference_counts(&group, &mut inner);
        let _temporary_inputs = self.map_inputs(&group, &mut inner);
        evaluate_group(&group, &mut inner, &child_path);
        self.write_outputs(&group, &mut inner);
    }
    pub fn set_reference_counts(&self, group: &NodeTree, inner: &mut Operation) {
        for output in &group.interface_outputs {
            let should_compute = self.operation.results.get(&output.identifier)
                .map(|r| r.should_compute()).unwrap_or(false);
            inner.get_result(&output.identifier)
                .set_reference_count(if should_compute { 1 } else { 0 });
        }
    }
    pub fn map_inputs(&self, group: &NodeTree, inner: &mut Operation) -> Vec<Result> {
        let mut temporary = Vec::new();
        for input in &group.interface_inputs {
            let mut shared = Result::new(input.kind, ResultPrecision::Full);
            if let Some(result) = self.operation.inputs.get(&input.identifier) {
                shared.share_data(result);
            } else {
                shared.allocate_single_value();
                shared.set_single_value(input.default_value.clone());
            }
            inner.map_input_to_result(&input.identifier, shared.clone());
            temporary.push(shared);
        }
        temporary
    }
    pub fn write_outputs(&mut self, group: &NodeTree, inner: &mut Operation) {
        for output in &group.interface_outputs {
            let should_compute = self.operation.results.get(&output.identifier)
                .map(|r| r.should_compute()).unwrap_or(false);
            if should_compute {
                if let Some(inner_result) = inner.results.get(&output.identifier).cloned() {
                    self.operation.get_result(&output.identifier).share_data(&inner_result);
                }
            }
        }
    }
}
pub fn get_group_node_operation(node: Node, compute_context_path: Vec<String>)
    -> GroupNodeOperation {
    GroupNodeOperation::new(node, compute_context_path)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn group_passthrough() {
        let mut node = Node { identifier: "Group".into(), idname: "NodeGroup".into(),
            inputs: vec![Socket::new("Value", ResultType::Float)],
            outputs: vec![Socket::new("Value", ResultType::Float)], group_id: Some(1) };
        node.inputs[0].available = true;
        let tree = NodeTree { id: 1, name: "G".into(), nodes: Vec::new(), missing: false,
            interface_inputs: vec![Socket::new("Value", ResultType::Float)],
            interface_outputs: vec![Socket::new("Value", ResultType::Float)] };
        let mut op = get_group_node_operation(node, Vec::new());
        let mut input = Result::new(ResultType::Float, ResultPrecision::Full);
        input.allocate_single_value();
        input.set_single_value(Value::Float(3.0));
        op.operation.map_input_to_result("Value", input);
        op.execute(&[tree], |_tree, inner, _path| {
            let value = inner.inputs["Value"].clone();
            inner.get_result("Value").share_data(&value);
        });
        assert_eq!(op.operation.results["Value"].single, Some(Value::Float(3.0)));
    }
    #[test] fn missing_group_defaults() {
        let node = Node { identifier: "G".into(), idname: "NodeGroup".into(),
            inputs: Vec::new(), outputs: vec![Socket::new("Value", ResultType::Float)],
            group_id: Some(99) };
        let mut op = get_group_node_operation(node, Vec::new());
        op.execute(&[], |_, _, _| panic!("must not evaluate"));
        assert_eq!(op.operation.results["Value"].single, Some(Value::Float(0.0)));
    }
}
