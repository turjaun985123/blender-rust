//! Socket/result-type mapping, input descriptors and dispatch helpers.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/intern/utilities.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 261;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: node/socket objects are stand-ins; preview and implicit-input rules simplified";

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

/// Node socket data types, mirroring the socket datatype enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketDataType { Float, Int, Boolean, Vector, IntVector, Rgba, Matrix, Menu,
                          String, Rotation, Object, Image, Font, Scene, Text, Mask,
                          Bundle, Closure, Virtual, Undefined }

#[derive(Clone, Debug, PartialEq)]
pub struct Socket {
    pub identifier: String,
    pub idname: String,
    pub data_type: SocketDataType,
    pub dimensions: Option<i32>,
    pub available: bool,
    pub linked_output: Option<String>,
    pub expects_single_value: bool,
}

pub fn is_socket_available(socket: &Socket) -> bool {
    socket.available && socket.idname != "NodeSocketVirtual"
}

/// Identifier of the output socket logically linked to this input, if any.
pub fn get_output_linked_to_input(input: &Socket) -> Option<&str> {
    input.linked_output.as_deref()
}

pub fn socket_data_type_to_result_type(data_type: SocketDataType, dimensions: Option<i32>)
    -> ResultType {
    match data_type {
        SocketDataType::Float => ResultType::Float,
        SocketDataType::Int => ResultType::Int,
        SocketDataType::Boolean => ResultType::Bool,
        SocketDataType::Vector => match dimensions.unwrap_or(3) {
            2 => ResultType::Float2,
            4 => ResultType::Float4,
            _ => ResultType::Float3,
        },
        SocketDataType::IntVector => match dimensions.unwrap_or(2) {
            3 => ResultType::Int3,
            4 => ResultType::Int4,
            _ => ResultType::Int2,
        },
        SocketDataType::Rgba => ResultType::Color,
        SocketDataType::Matrix => ResultType::Float4x4,
        SocketDataType::Menu => ResultType::Menu,
        SocketDataType::String => ResultType::String,
        SocketDataType::Rotation => ResultType::Quaternion,
        SocketDataType::Object => ResultType::Object,
        SocketDataType::Image => ResultType::Image,
        SocketDataType::Font => ResultType::Font,
        SocketDataType::Scene => ResultType::Scene,
        SocketDataType::Text => ResultType::Text,
        SocketDataType::Mask => ResultType::Mask,
        SocketDataType::Bundle => ResultType::Bundle,
        SocketDataType::Closure => ResultType::Closure,
        SocketDataType::Virtual | SocketDataType::Undefined => ResultType::Float,
    }
}

pub fn get_node_socket_result_type(socket: &Socket) -> ResultType {
    if socket.data_type == SocketDataType::Undefined {
        return ResultType::Float;
    }
    socket_data_type_to_result_type(socket.data_type, socket.dimensions)
}

pub fn get_node_interface_socket_result_type(data_type: SocketDataType, dimensions: Option<i32>)
    -> ResultType {
    socket_data_type_to_result_type(data_type, dimensions)
}

/// Pixel nodes are the ones compiled into pixel compile units; the caller
/// supplies the classification from the node declaration.
pub fn is_pixel_node(node_is_pixel: bool) -> bool { node_is_pixel }

/// Descriptor for an input socket: single-value-only types are never realized
/// on a domain; everything else follows the socket's expectation.
pub fn input_descriptor_from_input_socket(socket: &Socket) -> InputDescriptor {
    let result_type = get_node_socket_result_type(socket);
    let realization = if result_type.is_single_value_only() || socket.expects_single_value {
        InputRealizationMode::SingleValue
    } else {
        InputRealizationMode::OnDomain
    };
    InputDescriptor { result_type, realization }
}

pub fn input_descriptor_from_interface_input(data_type: SocketDataType, dimensions: Option<i32>)
    -> InputDescriptor {
    let result_type = get_node_interface_socket_result_type(data_type, dimensions);
    let realization = if result_type.is_single_value_only() {
        InputRealizationMode::SingleValue
    } else {
        InputRealizationMode::None
    };
    InputDescriptor { result_type, realization }
}

/// Workgroups needed so at least `threads_range` threads are dispatched.
pub fn compute_dispatch_threads_at_least(threads_range: [i32; 2], local_size: [i32; 2]) -> [i32; 2] {
    [
        (threads_range[0] + local_size[0].max(1) - 1) / local_size[0].max(1),
        (threads_range[1] + local_size[1].max(1) - 1) / local_size[1].max(1),
    ]
}

pub fn is_node_preview_needed(node_selected: bool, preview_enabled: bool) -> bool {
    node_selected && preview_enabled
}

/// First available colour output socket, used for node previews.
pub fn find_preview_output_socket<'a>(outputs: &'a [Socket]) -> Option<&'a Socket> {
    outputs.iter().find(|s| is_socket_available(s)
        && get_node_socket_result_type(s) == ResultType::Color)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn socket(data_type: SocketDataType) -> Socket {
        Socket { identifier: "Value".into(), idname: "NodeSocketFloat".into(), data_type,
                 dimensions: None, available: true, linked_output: None,
                 expects_single_value: false }
    }

    #[test]
    fn type_mapping() {
        assert_eq!(socket_data_type_to_result_type(SocketDataType::Vector, Some(2)), ResultType::Float2);
        assert_eq!(socket_data_type_to_result_type(SocketDataType::Vector, None), ResultType::Float3);
        assert_eq!(socket_data_type_to_result_type(SocketDataType::Rgba, None), ResultType::Color);
        assert_eq!(get_node_socket_result_type(&socket(SocketDataType::Undefined)), ResultType::Float);
        let mut virtual_socket = socket(SocketDataType::Float);
        virtual_socket.idname = "NodeSocketVirtual".into();
        assert!(!is_socket_available(&virtual_socket));
        assert_eq!(compute_dispatch_threads_at_least([17, 16], [16, 16]), [2, 1]);
    }
}
