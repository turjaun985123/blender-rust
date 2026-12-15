//! Node group operation and scheduling.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/intern/node_group_operation.cc";
pub const ORIGINAL_LINES: u32 = 87;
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

#[derive(Clone, Debug, Default)]
pub struct EvalLog {
    pub execution_time_seconds: f64,
    pub node_execution_times: Vec<(String, f64)>,
    pub node_warnings: Vec<(String, String)>,
}
pub struct ScopedNodeGroupTimer<'a> {
    log: Option<&'a mut EvalLog>,
    start: std::time::Instant,
}
impl<'a> ScopedNodeGroupTimer<'a> {
    pub fn new(log: Option<&'a mut EvalLog>) -> Self {
        Self { log, start: std::time::Instant::now() }
    }
}
impl Drop for ScopedNodeGroupTimer<'_> {
    fn drop(&mut self) {
        if let Some(log) = &mut self.log {
            log.execution_time_seconds = self.start.elapsed().as_secs_f64();
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Schedule {
    pub node_order: Vec<String>,
    pub unneeded_inputs: Vec<String>,
}
pub fn compute_schedule(tree: &NodeTree) -> Schedule {
    // Topological order by linked dependencies, stable for equal ranks.
    let mut order: Vec<String> = Vec::new();
    let mut visited: std::collections::HashSet<String> = std::collections::HashSet::new();
    fn visit(node: &Node, tree: &NodeTree, order: &mut Vec<String>,
             visited: &mut std::collections::HashSet<String>, depth: usize) {
        if depth > 1000 || !visited.insert(node.identifier.clone()) { return; }
        for input in &node.inputs {
            if let Some(output) = &input.linked_output {
                if let Some((owner, _)) = output.split_once(':') {
                    if let Some(dep) = tree.nodes.iter().find(|n| n.identifier == owner) {
                        visit(dep, tree, order, visited, depth + 1);
                    }
                }
            }
        }
        order.push(node.identifier.clone());
    }
    for node in &tree.nodes { visit(node, tree, &mut order, &mut visited, 0); }
    Schedule { node_order: order, unneeded_inputs: Vec::new() }
}
#[derive(Clone, Debug)]
pub struct NodeGroupOperation {
    pub operation: Operation,
    pub node_group: NodeTree,
    pub compute_context_path: Vec<String>,
    pub log: Option<EvalLog>,
}
impl NodeGroupOperation {
    pub fn new(node_group: NodeTree, compute_context_path: Vec<String>) -> Self {
        let mut operation = Operation::default();
        for input in &node_group.interface_inputs {
            operation.declare_input_descriptor(&input.identifier,
                                               InputDescriptor::from_socket(input));
        }
        for output in &node_group.interface_outputs {
            operation.populate_result(&output.identifier, output.kind);
        }
        Self { operation, node_group, compute_context_path, log: None }
    }
    pub fn node_group(&self) -> &NodeTree { &self.node_group }
    pub fn execute(&mut self, evaluate: impl Fn(&Schedule, &mut Operation, &[String])) {
        let schedule = compute_schedule(&self.node_group);
        {
            let _timer = ScopedNodeGroupTimer::new(self.log.as_mut());
            evaluate(&schedule, &mut self.operation, &self.compute_context_path);
        }
        self.operation.allocate_default_remaining_outputs();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn schedule_orders_dependencies_first() {
        let mut consumer = Node { identifier: "B".into(), idname: "X".into(),
            inputs: vec![Socket::new("Value", ResultType::Float)],
            outputs: Vec::new(), group_id: None };
        consumer.inputs[0].linked_output = Some("A:Value".into());
        let producer = Node { identifier: "A".into(), idname: "X".into(),
            inputs: Vec::new(), outputs: vec![Socket::new("Value", ResultType::Float)],
            group_id: None };
        let tree = NodeTree { id: 1, name: "T".into(), nodes: vec![consumer, producer],
            interface_inputs: Vec::new(), interface_outputs: Vec::new(), missing: false };
        assert_eq!(compute_schedule(&tree).node_order, vec!["A", "B"]);
    }
}
