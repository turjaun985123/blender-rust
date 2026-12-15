//! Rust port of `intern/cycles/graph/node_type.cpp`: socket storage
//! sizes, node type registration (inputs/outputs with modified-flag
//! bit assignment), and the global type registry with lazy init.
pub const ORIGINAL_PATH: &str = "intern/cycles/graph/node_type.cpp";
pub const ORIGINAL_LINES: u32 = 304;
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// Socket value kind (local mirror so this file stands alone).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SocketValueType {
    Undefined,
    Boolean,
    Float,
    Int,
    UInt,
    UInt64,
    Color,
    Vector,
    Point,
    Normal,
    Point2,
    Closure,
    String,
    Enum,
    Transform,
    Node,
    BooleanArray,
    FloatArray,
    IntArray,
    ColorArray,
    VectorArray,
    PointArray,
    NormalArray,
    Point2Array,
    StringArray,
    TransformArray,
    NodeArray,
}

impl SocketValueType {
    pub fn is_array(&self) -> bool {
        matches!(
            self,
            Self::BooleanArray
                | Self::FloatArray
                | Self::IntArray
                | Self::ColorArray
                | Self::VectorArray
                | Self::PointArray
                | Self::NormalArray
                | Self::Point2Array
                | Self::StringArray
                | Self::TransformArray
                | Self::NodeArray
        )
    }
    pub fn is_float3(&self) -> bool {
        matches!(self, Self::Color | Self::Vector | Self::Point | Self::Normal)
    }
    /// Bytes occupied in the node struct (storage) or in packed form.
    /// Float3 packs to 12 bytes but stores as 16 with padding; arrays
    /// store as a fat pointer-sized handle; strings as an interned id.
    pub fn size(&self, packed: bool) -> usize {
        match self {
            Self::Undefined | Self::Closure => 0,
            Self::Boolean => 1,
            Self::Float | Self::Int | Self::UInt | Self::Enum => 4,
            Self::UInt64 => 8,
            Self::Color | Self::Vector | Self::Point | Self::Normal => {
                if packed { 12 } else { 16 }
            }
            Self::Point2 => 8,
            Self::String => 8,
            Self::Transform => 48,
            Self::Node => 8,
            _ if self.is_array() => 24,
            _ => 0,
        }
    }
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::Undefined => "undefined",
            Self::Boolean => "boolean",
            Self::Float => "float",
            Self::Int => "int",
            Self::UInt => "uint",
            Self::UInt64 => "uint64",
            Self::Color => "color",
            Self::Vector => "vector",
            Self::Point => "point",
            Self::Normal => "normal",
            Self::Point2 => "point2",
            Self::Closure => "closure",
            Self::String => "string",
            Self::Enum => "enum",
            Self::Transform => "transform",
            Self::Node => "node",
            Self::BooleanArray => "boolean_array",
            Self::FloatArray => "float_array",
            Self::IntArray => "int_array",
            Self::ColorArray => "color_array",
            Self::VectorArray => "vector_array",
            Self::PointArray => "point_array",
            Self::NormalArray => "normal_array",
            Self::Point2Array => "point2_array",
            Self::StringArray => "string_array",
            Self::TransformArray => "transform_array",
            Self::NodeArray => "node_array",
        }
    }
    pub const ALL: [Self; 27] = [
        Self::Undefined, Self::Boolean, Self::Float, Self::Int, Self::UInt,
        Self::UInt64, Self::Color, Self::Vector, Self::Point, Self::Normal,
        Self::Point2, Self::Closure, Self::String, Self::Enum, Self::Transform,
        Self::Node, Self::BooleanArray, Self::FloatArray, Self::IntArray,
        Self::ColorArray, Self::VectorArray, Self::PointArray, Self::NormalArray,
        Self::Point2Array, Self::StringArray, Self::TransformArray, Self::NodeArray,
    ];
}

/// Largest socket storage size (transform dominates).
pub fn max_size() -> usize {
    SocketValueType::ALL.iter().map(|t| t.size(false)).max().unwrap_or(0)
}

/// Zeroed default-value buffer large enough for any socket type.
pub fn zero_default_value() -> Vec<u8> {
    vec![0u8; max_size()]
}

/// One registered socket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SocketType {
    pub name: String,
    pub ui_name: String,
    pub value_type: SocketValueType,
    pub struct_offset: i32,
    pub has_default: bool,
    pub enum_name: Option<String>,
    pub node_type_name: Option<String>,
    pub flags: i32,
    pub modified_flag_bit: u8,
}

impl SocketType {
    pub fn storage_size(&self) -> usize {
        self.value_type.size(false)
    }
    pub fn packed_size(&self) -> usize {
        self.value_type.size(true)
    }
    pub fn is_array(&self) -> bool {
        self.value_type.is_array()
    }
}

/// Node type under registration / registered.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodeType {
    pub name: String,
    pub is_shader: bool,
    pub base_name: Option<String>,
    pub inputs: Vec<SocketType>,
    pub outputs: Vec<SocketType>,
    next_modified_bit: u8,
}

impl NodeType {
    pub fn new(name: &str, is_shader: bool, base_name: Option<String>) -> Self {
        Self { name: name.to_string(), is_shader, base_name, ..Self::default() }
    }
    /// Register an input; each input claims the next modified-flag bit
    /// (wrapping within the 128-bit mask) in registration order.
    #[allow(clippy::too_many_arguments)]
    pub fn register_input(
        &mut self,
        name: &str,
        ui_name: &str,
        value_type: SocketValueType,
        struct_offset: i32,
        has_default: bool,
        enum_name: Option<String>,
        node_type_name: Option<String>,
        flags: i32,
    ) {
        let bit = self.next_modified_bit;
        self.next_modified_bit = (self.next_modified_bit + 1) % 128;
        self.inputs.push(SocketType {
            name: name.to_string(),
            ui_name: ui_name.to_string(),
            value_type,
            struct_offset,
            has_default,
            enum_name,
            node_type_name,
            flags,
            modified_flag_bit: bit,
        });
    }
    pub fn register_output(&mut self, name: &str, ui_name: &str, value_type: SocketValueType) {
        self.outputs.push(SocketType {
            name: name.to_string(),
            ui_name: ui_name.to_string(),
            value_type,
            struct_offset: -1,
            has_default: false,
            enum_name: None,
            node_type_name: None,
            flags: 0,
            modified_flag_bit: 0,
        });
    }
    pub fn find_input(&self, name: &str) -> Option<&SocketType> {
        self.inputs.iter().find(|s| s.name == name)
    }
    pub fn find_output(&self, name: &str) -> Option<&SocketType> {
        self.outputs.iter().find(|s| s.name == name)
    }
}

/// Global registry mirror: types by name, on-init callbacks queued
/// until first use, then run exactly once.
#[derive(Default)]
pub struct NodeTypeRegistry {
    types: HashMap<String, NodeType>,
    order: Vec<String>,
    on_init: Vec<fn(&mut NodeTypeRegistry)>,
    initialised: bool,
}

impl NodeTypeRegistry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register_on_init(&mut self, init: fn(&mut NodeTypeRegistry)) -> bool {
        if self.initialised {
            return false;
        }
        self.on_init.push(init);
        true
    }
    pub fn ensure_types_initialized(&mut self) {
        if self.initialised {
            return;
        }
        self.initialised = true;
        let callbacks = std::mem::take(&mut self.on_init);
        for cb in callbacks {
            cb(self);
        }
    }
    pub fn add(&mut self, node_type: NodeType) -> bool {
        if self.types.contains_key(&node_type.name) {
            return false;
        }
        self.order.push(node_type.name.clone());
        self.types.insert(node_type.name.clone(), node_type);
        true
    }
    pub fn find(&mut self, name: &str) -> Option<&NodeType> {
        self.ensure_types_initialized();
        self.types.get(name)
    }
    pub fn type_names(&mut self) -> Vec<String> {
        self.ensure_types_initialized();
        self.order.clone()
    }
    pub fn len(&self) -> usize {
        self.types.len()
    }
    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn register_diffuse(reg: &mut NodeTypeRegistry) {
        let mut nt = NodeType::new("diffuse_bsdf", true, None);
        nt.register_input("color", "Color", SocketValueType::Color, 0, true, None, None, 1);
        nt.register_input("roughness", "Roughness", SocketValueType::Float, 16, true, None, None, 1);
        nt.register_output("closure", "BSDF", SocketValueType::Closure);
        reg.add(nt);
    }
    #[test]
    fn sizes() {
        assert_eq!(SocketValueType::Color.size(false), 16);
        assert_eq!(SocketValueType::Color.size(true), 12);
        assert_eq!(max_size(), 48);
        assert_eq!(zero_default_value().len(), 48);
        assert!(SocketValueType::Normal.is_float3());
    }
    #[test]
    fn registry_lazy_init() {
        let mut reg = NodeTypeRegistry::new();
        assert!(reg.register_on_init(register_diffuse));
        assert_eq!(reg.len(), 0);
        let nt = reg.find("diffuse_bsdf").unwrap();
        assert_eq!(nt.inputs.len(), 2);
        assert_eq!(nt.inputs[0].modified_flag_bit, 0);
        assert_eq!(nt.inputs[1].modified_flag_bit, 1);
        assert_eq!(nt.find_input("color").unwrap().storage_size(), 16);
        assert_eq!(reg.type_names(), vec!["diffuse_bsdf".to_string()]);
        assert!(!reg.register_on_init(register_diffuse));
        assert!(!reg.add(NodeType::new("diffuse_bsdf", true, None)));
    }
}
