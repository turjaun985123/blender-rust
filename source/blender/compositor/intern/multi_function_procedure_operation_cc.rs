//! Multi-function procedure compilation and execution.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/intern/multi_function_procedure_operation.cc";
pub const ORIGINAL_LINES: u32 = 536;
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

#[derive(Clone, Debug, PartialEq)]
pub enum Instruction {
    Call { function: String, inputs: Vec<usize>, outputs: Vec<usize> },
    Constant { value: Value, output: usize },
    InputParameter { identifier: String, output: usize },
    OutputParameter { variable: usize },
    Destruct { variable: usize },
    Return,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Variable { pub id: usize, pub kind: ResultType }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Procedure {
    pub instructions: Vec<Instruction>,
    pub variables: Vec<Variable>,
    pub prepared: bool,
}
impl Procedure {
    pub fn new_variable(&mut self, kind: ResultType) -> usize {
        let id = self.variables.len();
        self.variables.push(Variable { id, kind });
        id
    }
    pub fn validate(&self) -> bool {
        self.instructions.iter().all(|instruction| match instruction {
            Instruction::Call { inputs, outputs, .. } =>
                inputs.iter().chain(outputs).all(|v| *v < self.variables.len()),
            Instruction::Constant { output, .. }
            | Instruction::InputParameter { output, .. } => *output < self.variables.len(),
            Instruction::OutputParameter { variable }
            | Instruction::Destruct { variable } => *variable < self.variables.len(),
            Instruction::Return => true,
        })
    }
    pub fn prepare_for_execution(&mut self) { self.prepared = true; }
    pub fn move_destructs_up(&mut self) {
        // Destructs move as early as their last use allows; the stand-in
        // keeps them directly before the return instruction.
        let destructs: Vec<Instruction> = self.instructions.iter()
            .filter(|i| matches!(i, Instruction::Destruct { .. })).cloned().collect();
        self.instructions.retain(|i| !matches!(i, Instruction::Destruct { .. }
                                                   | Instruction::Return));
        self.instructions.extend(destructs);
        self.instructions.push(Instruction::Return);
    }
}
#[derive(Clone, Debug)]
pub struct MultiFunction {
    pub name: String,
    pub input_types: Vec<ResultType>,
    pub output_types: Vec<ResultType>,
    pub evaluate: fn(&[Value]) -> Vec<Value>,
}
#[derive(Clone, Debug)]
pub struct MultiFunctionProcedureOperation {
    pub operation: Operation,
    pub procedure: Procedure,
    pub is_single_value: bool,
    pub parameter_identifiers: Vec<String>,
    pub output_variables: Vec<usize>,
    implicit_variables: Vec<usize>,
    output_to_variable: std::collections::HashMap<String, usize>,
    implicit_input_to_variable: std::collections::HashMap<ImplicitInputType, usize>,
    pub node_domains: std::collections::HashMap<String, Domain>,
    pub functions: std::collections::HashMap<String, MultiFunction>,
    pub logged_outputs: Vec<String>,
    pub preview_outputs: Vec<String>,
}
impl MultiFunctionProcedureOperation {
    pub fn new(is_single_value: bool) -> Self {
        Self { operation: Operation::default(), procedure: Procedure::default(),
               is_single_value, parameter_identifiers: Vec::new(),
               output_variables: Vec::new(), implicit_variables: Vec::new(),
               output_to_variable: std::collections::HashMap::new(),
               implicit_input_to_variable: std::collections::HashMap::new(),
               node_domains: std::collections::HashMap::new(),
               functions: std::collections::HashMap::new(),
               logged_outputs: Vec::new(), preview_outputs: Vec::new() }
    }
    pub fn get_default_value_variable(&mut self, kind: ResultType) -> usize {
        let variable = self.procedure.new_variable(kind);
        self.procedure.instructions.push(Instruction::Constant {
            value: Value::default_for(kind), output: variable });
        self.implicit_variables.push(variable);
        variable
    }
    pub fn get_constant_input_variable(&mut self, input: &Socket) -> usize {
        let variable = self.procedure.new_variable(input.kind);
        self.procedure.instructions.push(Instruction::Constant {
            value: input.default_value.clone(), output: variable });
        self.implicit_variables.push(variable);
        variable
    }
    pub fn get_implicit_input_variable(&mut self, input: &Socket) -> usize {
        let implicit = input.implicit_input.unwrap_or(ImplicitInputType::SceneFrame);
        if let Some(variable) = self.implicit_input_to_variable.get(&implicit) {
            return *variable;
        }
        let index = self.implicit_input_to_variable.len();
        let identifier = format!("implicit_input{index}");
        let kind = match implicit {
            ImplicitInputType::UniformImageCoordinates => ResultType::Float2,
            ImplicitInputType::SceneFrame => ResultType::Int };
        self.operation.declare_input_descriptor(&identifier, InputDescriptor {
            kind, expects_single_value: false, realization_none: false,
            implicit_input: Some(implicit) });
        let variable = self.procedure.new_variable(kind);
        self.procedure.instructions.push(Instruction::InputParameter {
            identifier: identifier.clone(), output: variable });
        self.parameter_identifiers.push(identifier);
        self.implicit_input_to_variable.insert(implicit, variable);
        variable
    }
    pub fn get_multi_function_input_variable(&mut self, input: &Socket,
                                             output_key: &str,
                                             external: Option<&Result>) -> usize {
        if let Some(result) = external {
            if let Some(single) = &result.single {
                let variable = self.procedure.new_variable(result.kind);
                self.procedure.instructions.push(Instruction::Constant {
                    value: single.clone(), output: variable });
                self.implicit_variables.push(variable);
                return variable;
            }
        }
        if let Some(variable) = self.output_to_variable.get(output_key) {
            return *variable;
        }
        let index = self.parameter_identifiers.len();
        let identifier = format!("input{index}");
        let kind = external.map(|r| r.kind).unwrap_or(input.kind);
        self.operation.declare_input_descriptor(&identifier, InputDescriptor {
            kind, expects_single_value: false, realization_none: false,
            implicit_input: None });
        let variable = self.procedure.new_variable(kind);
        self.procedure.instructions.push(Instruction::InputParameter {
            identifier: identifier.clone(), output: variable });
        self.parameter_identifiers.push(identifier);
        self.output_to_variable.insert(output_key.to_string(), variable);
        variable
    }
    pub fn convert_variable(&mut self, variable: usize, expected: ResultType) -> usize {
        let kind = self.procedure.variables[variable].kind;
        if kind == expected { return variable; }
        if !is_convertible(kind, expected) {
            return self.get_default_value_variable(expected);
        }
        let converted = self.procedure.new_variable(expected);
        self.procedure.instructions.push(Instruction::Call {
            function: format!("convert_{}_to_{}", Result::type_name(kind),
                              Result::type_name(expected)),
            inputs: vec![variable], outputs: vec![converted] });
        self.implicit_variables.push(converted);
        converted
    }
    pub fn get_input_variables(&mut self, node: &Node, function: &MultiFunction,
                               unneeded: &[String],
                               external: &std::collections::HashMap<String, Result>)
        -> Vec<usize> {
        let mut variables = Vec::new();
        let mut available_index = 0;
        for input in &node.inputs {
            if !is_socket_available(input) { continue; }
            let expected = function.input_types.get(available_index)
                .copied().unwrap_or(input.kind);
            available_index += 1;
            let variable = if unneeded.contains(&input.identifier) {
                self.get_default_value_variable(expected)
            } else if let Some(output) = &input.linked_output {
                if let Some(existing) = self.output_to_variable.get(output).copied() {
                    existing
                } else {
                    self.get_multi_function_input_variable(
                        input, output, external.get(output))
                }
            } else if input.implicit_input.is_some() {
                self.get_implicit_input_variable(input)
            } else {
                self.get_constant_input_variable(input)
            };
            variables.push(self.convert_variable(variable, expected));
        }
        variables
    }
    pub fn assign_output_variables(&mut self, node: &Node, variables: &[usize],
                                   needed_outputs: &[String]) {
        let mut available_index = 0;
        for output in &node.outputs {
            if !is_socket_available(output) { continue; }
            let variable = variables[available_index];
            available_index += 1;
            let key = format!("{}:{}", node.identifier, output.identifier);
            self.output_to_variable.insert(key, variable);
            if needed_outputs.contains(&output.identifier) {
                self.populate_operation_result(output, variable);
            }
        }
    }
    pub fn populate_operation_result(&mut self, output: &Socket, variable: usize) {
        let identifier = format!("output{}", self.output_variables.len());
        self.operation.populate_result(&identifier, output.kind);
        let converted = self.convert_variable(variable, output.kind);
        self.procedure.instructions.push(
            Instruction::OutputParameter { variable: converted });
        self.output_variables.push(converted);
        self.parameter_identifiers.push(identifier);
    }
    pub fn build_procedure(&mut self, nodes: &[Node], needed_outputs: &[String],
                           unneeded: &[String],
                           external: &std::collections::HashMap<String, Result>) {
        for node in nodes {
            let Some(function) = self.functions.get(&node.idname).cloned() else { continue };
            let inputs = self.get_input_variables(node, &function, unneeded, external);
            let mut outputs = Vec::new();
            for kind in &function.output_types {
                outputs.push(self.procedure.new_variable(*kind));
            }
            self.procedure.instructions.push(Instruction::Call {
                function: function.name.clone(), inputs, outputs: outputs.clone() });
            self.assign_output_variables(node, &outputs, needed_outputs);
            self.node_domains.entry(node.identifier.clone())
                .or_insert_with(|| Domain::new([1, 1]));
        }
        let output_set: std::collections::HashSet<usize> =
            self.output_variables.iter().copied().collect();
        let mut destructs: Vec<usize> = self.output_to_variable.values().copied()
            .chain(self.implicit_variables.iter().copied())
            .chain(self.implicit_input_to_variable.values().copied())
            .filter(|v| !output_set.contains(v)).collect();
        destructs.sort_unstable();
        destructs.dedup();
        for variable in destructs {
            self.procedure.instructions.push(Instruction::Destruct { variable });
        }
        self.procedure.instructions.push(Instruction::Return);
        self.procedure.prepare_for_execution();
        self.procedure.move_destructs_up();
        debug_assert!(self.procedure.validate());
    }
    /// Execute the built procedure over single values or per-pixel images.
    pub fn execute(&mut self, domain: Domain) {
        let size = if self.is_single_value { 1 }
                   else { (domain.data_size[0] * domain.data_size[1]).max(0) as usize };
        let mut values: std::collections::HashMap<usize, Vec<Value>> =
            std::collections::HashMap::new();
        let instructions = self.procedure.instructions.clone();
        for instruction in &instructions {
            match instruction {
                Instruction::Constant { value, output } => {
                    values.insert(*output, vec![value.clone(); size.max(1)]);
                }
                Instruction::InputParameter { identifier, output } => {
                    let kind = self.procedure.variables[*output].kind;
                    let input = self.operation.inputs.get(identifier);
                    let column: Vec<Value> = (0..size.max(1)).map(|i| {
                        match input {
                            Some(result) if result.is_single_value() =>
                                result.single.clone().unwrap(),
                            Some(result) => result.image.as_ref()
                                .and_then(|img| img.pixels.get(i))
                                .map(|px| Value::Color(*px))
                                .and_then(|v| v.convert(kind))
                                .unwrap_or_else(|| Value::default_for(kind)),
                            None => Value::default_for(kind),
                        }
                    }).collect();
                    values.insert(*output, column);
                }
                Instruction::Call { function, inputs, outputs } => {
                    if let Some(converted) = function.strip_prefix("convert_") {
                        let _ = converted;
                        let kind = self.procedure.variables[outputs[0]].kind;
                        let column = values.get(&inputs[0]).cloned().unwrap_or_default()
                            .iter().map(|v| v.convert(kind)
                                .unwrap_or_else(|| Value::default_for(kind))).collect();
                        values.insert(outputs[0], column);
                    } else if let Some(multi) = self.functions.values()
                        .find(|f| &f.name == function).cloned() {
                        let mut columns: Vec<Vec<Value>> =
                            outputs.iter().map(|_| Vec::with_capacity(size.max(1))).collect();
                        for i in 0..size.max(1) {
                            let args: Vec<Value> = inputs.iter().map(|v| {
                                values.get(v).and_then(|c| c.get(i)).cloned()
                                    .unwrap_or(Value::Float(0.0)) }).collect();
                            for (column, value) in columns.iter_mut()
                                .zip((multi.evaluate)(&args)) {
                                column.push(value);
                            }
                        }
                        for (output, column) in outputs.iter().zip(columns) {
                            values.insert(*output, column);
                        }
                    }
                }
                Instruction::OutputParameter { variable } => {
                    let index = self.output_variables.iter()
                        .position(|v| v == variable).unwrap_or(0);
                    let identifier = format!("output{index}");
                    let kind = self.procedure.variables[*variable].kind;
                    let column = values.get(variable).cloned().unwrap_or_default();
                    let result = self.operation.get_result(&identifier);
                    result.kind = kind;
                    if self.is_single_value {
                        result.allocate_single_value();
                        if let Some(value) = column.into_iter().next() {
                            result.set_single_value(value);
                        }
                    } else {
                        result.allocate_texture(domain);
                        if let Some(image) = &mut result.image {
                            for (pixel, value) in image.pixels.iter_mut().zip(column) {
                                *pixel = match value {
                                    Value::Color(v) | Value::Float4(v) => v,
                                    other => { let f = other.as_float(); [f, f, f, 1.0] }
                                };
                            }
                        }
                    }
                }
                Instruction::Destruct { variable } => { values.remove(variable); }
                Instruction::Return => {}
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn add_one(args: &[Value]) -> Vec<Value> {
        vec![Value::Float(args[0].as_float() + 1.0)]
    }
    #[test] fn builds_and_executes_procedure() {
        let mut op = MultiFunctionProcedureOperation::new(true);
        op.functions.insert("AddOne".into(), MultiFunction {
            name: "add_one".into(), input_types: vec![ResultType::Float],
            output_types: vec![ResultType::Float], evaluate: add_one });
        let mut node = Node { identifier: "N".into(), idname: "AddOne".into(),
            inputs: vec![Socket::new("Value", ResultType::Float)],
            outputs: vec![Socket::new("Value", ResultType::Float)], group_id: None };
        node.inputs[0].default_value = Value::Float(2.0);
        op.build_procedure(&[node], &["Value".to_string()], &[],
                           &std::collections::HashMap::new());
        assert!(op.procedure.validate());
        op.execute(Domain::new([1, 1]));
        assert_eq!(op.operation.results["output0"].single, Some(Value::Float(3.0)));
    }
}
