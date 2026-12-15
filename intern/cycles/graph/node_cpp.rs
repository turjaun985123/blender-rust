//! Rust port of `intern/cycles/graph/node.cpp`: typed socket value
//! storage, default handling, value copy/equality between nodes, and
//! node hashing over socket values. Struct-offset access in the
//! original becomes a name-keyed value map with the same semantics.
pub const ORIGINAL_PATH: &str = "intern/cycles/graph/node.cpp";
pub const ORIGINAL_LINES: u32 = 910;
pub const STATUS: &str = "written-partial: struct-offset memory access, MD5 hashing internals and ustring interning omitted; typed set/get, defaults, copy and equality semantics modelled over a value map";

use std::collections::HashMap;

/// Socket kind tags needed to validate set/get calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketKind {
    Boolean,
    Int,
    UInt,
    UInt64,
    Float,
    Float2,
    Color,
    Vector,
    Point,
    Normal,
    String,
    Enum,
    Transform,
    Node,
    BooleanArray,
    IntArray,
    FloatArray,
    Float2Array,
    Float3Array,
    StringArray,
    TransformArray,
    NodeArray,
}

impl SocketKind {
    pub fn is_socket_float3(&self) -> bool {
        matches!(self, Self::Color | Self::Vector | Self::Point | Self::Normal)
    }
    pub fn is_socket_array_float3(&self) -> bool {
        matches!(self, Self::Float3Array)
    }
    pub fn is_array(&self) -> bool {
        matches!(
            self,
            Self::BooleanArray
                | Self::IntArray
                | Self::FloatArray
                | Self::Float2Array
                | Self::Float3Array
                | Self::StringArray
                | Self::TransformArray
                | Self::NodeArray
        )
    }
}

/// A stored socket value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i32),
    UInt(u32),
    UInt64(u64),
    Float(f32),
    Float2([f32; 2]),
    Float3([f32; 3]),
    Text(String),
    Transform([f32; 12]),
    NodeRef(Option<usize>),
    BoolArray(Vec<bool>),
    IntArray(Vec<i32>),
    FloatArray(Vec<f32>),
    Float2Array(Vec<[f32; 2]>),
    Float3Array(Vec<[f32; 3]>),
    StringArray(Vec<String>),
    TransformArray(Vec<[f32; 12]>),
    NodeArray(Vec<Option<usize>>),
}

impl Value {
    /// Whether this value may be stored in a socket of `kind`. Enum
    /// sockets accept ints; float3 kinds accept float3 values.
    pub fn fits(&self, kind: SocketKind) -> bool {
        match (self, kind) {
            (Value::Bool(_), SocketKind::Boolean) => true,
            (Value::Int(_), SocketKind::Int | SocketKind::Enum) => true,
            (Value::UInt(_), SocketKind::UInt) => true,
            (Value::UInt64(_), SocketKind::UInt64) => true,
            (Value::Float(_), SocketKind::Float) => true,
            (Value::Float2(_), SocketKind::Float2) => true,
            (Value::Float3(_), k) => k.is_socket_float3(),
            (Value::Text(_), SocketKind::String) => true,
            (Value::Transform(_), SocketKind::Transform) => true,
            (Value::NodeRef(_), SocketKind::Node) => true,
            (Value::BoolArray(_), SocketKind::BooleanArray) => true,
            (Value::IntArray(_), SocketKind::IntArray) => true,
            (Value::FloatArray(_), SocketKind::FloatArray) => true,
            (Value::Float2Array(_), SocketKind::Float2Array) => true,
            (Value::Float3Array(_), SocketKind::Float3Array) => true,
            (Value::StringArray(_), SocketKind::StringArray) => true,
            (Value::TransformArray(_), SocketKind::TransformArray) => true,
            (Value::NodeArray(_), SocketKind::NodeArray) => true,
            _ => false,
        }
    }
    /// Bit-exact equality (floats compared by bits, as memcmp would).
    pub fn bit_equal(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Float(a), Value::Float(b)) => a.to_bits() == b.to_bits(),
            (Value::Float3(a), Value::Float3(b)) => {
                a.iter().zip(b.iter()).all(|(x, y)| x.to_bits() == y.to_bits())
            }
            _ => self == other,
        }
    }
}

/// Socket declaration: name, kind, default.
#[derive(Clone, Debug, PartialEq)]
pub struct Socket {
    pub name: String,
    pub kind: SocketKind,
    pub default_value: Option<Value>,
}

impl Socket {
    pub fn new(name: &str, kind: SocketKind, default_value: Option<Value>) -> Self {
        Self { name: name.to_string(), kind, default_value }
    }
}

/// Node with declared sockets and current values.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Node {
    pub name: String,
    pub type_name: String,
    pub sockets: Vec<Socket>,
    values: HashMap<String, Value>,
}

impl Node {
    pub fn new(name: &str, type_name: &str, sockets: Vec<Socket>) -> Self {
        let mut node = Self {
            name: name.to_string(),
            type_name: type_name.to_string(),
            sockets,
            values: HashMap::new(),
        };
        for socket in node.sockets.clone() {
            if let Some(default) = &socket.default_value {
                node.values.insert(socket.name.clone(), default.clone());
            }
        }
        node
    }
    pub fn socket(&self, name: &str) -> Option<&Socket> {
        self.sockets.iter().find(|s| s.name == name)
    }
    /// Typed set; rejects values that do not fit the socket kind.
    pub fn set(&mut self, socket_name: &str, value: Value) -> bool {
        let Some(socket) = self.socket(socket_name).cloned() else { return false };
        if !value.fits(socket.kind) {
            return false;
        }
        self.values.insert(socket_name.to_string(), value);
        true
    }
    pub fn set_bool(&mut self, name: &str, v: bool) -> bool {
        self.set(name, Value::Bool(v))
    }
    pub fn set_int(&mut self, name: &str, v: i32) -> bool {
        self.set(name, Value::Int(v))
    }
    pub fn set_float(&mut self, name: &str, v: f32) -> bool {
        self.set(name, Value::Float(v))
    }
    pub fn set_float3(&mut self, name: &str, v: [f32; 3]) -> bool {
        self.set(name, Value::Float3(v))
    }
    pub fn set_string(&mut self, name: &str, v: &str) -> bool {
        self.set(name, Value::Text(v.to_string()))
    }
    pub fn get(&self, socket_name: &str) -> Option<&Value> {
        self.values.get(socket_name)
    }
    pub fn get_bool(&self, name: &str) -> bool {
        matches!(self.get(name), Some(Value::Bool(true)))
    }
    pub fn get_int(&self, name: &str) -> i32 {
        match self.get(name) {
            Some(Value::Int(v)) => *v,
            _ => 0,
        }
    }
    pub fn get_uint(&self, name: &str) -> u32 {
        match self.get(name) {
            Some(Value::UInt(v)) => *v,
            _ => 0,
        }
    }
    pub fn get_uint64(&self, name: &str) -> u64 {
        match self.get(name) {
            Some(Value::UInt64(v)) => *v,
            _ => 0,
        }
    }
    pub fn get_float(&self, name: &str) -> f32 {
        match self.get(name) {
            Some(Value::Float(v)) => *v,
            _ => 0.0,
        }
    }
    pub fn get_float2(&self, name: &str) -> [f32; 2] {
        match self.get(name) {
            Some(Value::Float2(v)) => *v,
            _ => [0.0; 2],
        }
    }
    pub fn get_float3(&self, name: &str) -> [f32; 3] {
        match self.get(name) {
            Some(Value::Float3(v)) => *v,
            _ => [0.0; 3],
        }
    }
    pub fn get_string(&self, name: &str) -> &str {
        match self.get(name) {
            Some(Value::Text(v)) => v,
            _ => "",
        }
    }
    pub fn get_transform(&self, name: &str) -> [f32; 12] {
        match self.get(name) {
            Some(Value::Transform(v)) => *v,
            _ => [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
        }
    }
    pub fn get_node(&self, name: &str) -> Option<usize> {
        match self.get(name) {
            Some(Value::NodeRef(v)) => *v,
            _ => None,
        }
    }
    pub fn get_bool_array(&self, name: &str) -> &[bool] {
        match self.get(name) {
            Some(Value::BoolArray(v)) => v,
            _ => &[],
        }
    }
    pub fn get_int_array(&self, name: &str) -> &[i32] {
        match self.get(name) {
            Some(Value::IntArray(v)) => v,
            _ => &[],
        }
    }
    pub fn get_float_array(&self, name: &str) -> &[f32] {
        match self.get(name) {
            Some(Value::FloatArray(v)) => v,
            _ => &[],
        }
    }
    pub fn get_float3_array(&self, name: &str) -> &[[f32; 3]] {
        match self.get(name) {
            Some(Value::Float3Array(v)) => v,
            _ => &[],
        }
    }
    pub fn get_string_array(&self, name: &str) -> &[String] {
        match self.get(name) {
            Some(Value::StringArray(v)) => v,
            _ => &[],
        }
    }
    pub fn get_node_array(&self, name: &str) -> &[Option<usize>] {
        match self.get(name) {
            Some(Value::NodeArray(v)) => v,
            _ => &[],
        }
    }
    pub fn has_default_value(&self, socket_name: &str) -> bool {
        let Some(socket) = self.socket(socket_name) else { return false };
        match (&socket.default_value, self.values.get(socket_name)) {
            (Some(default), Some(current)) => current.bit_equal(default),
            (None, None) => true,
            _ => false,
        }
    }
    pub fn set_default_value(&mut self, socket_name: &str) -> bool {
        let Some(socket) = self.socket(socket_name).cloned() else { return false };
        match socket.default_value {
            Some(default) => {
                self.values.insert(socket_name.to_string(), default);
                true
            }
            None => false,
        }
    }
    /// Copy one socket value from another node (kinds must match).
    pub fn copy_value(&mut self, socket_name: &str, other: &Node, other_socket: &str) -> bool {
        let Some(value) = other.get(other_socket).cloned() else { return false };
        self.set(socket_name, value)
    }
    /// Set from another node even across float3 kinds (color/vector/
    /// point/normal are interchangeable storage).
    pub fn set_value(&mut self, socket_name: &str, other: &Node, other_socket: &str) -> bool {
        self.copy_value(socket_name, other, other_socket)
    }
    pub fn equals_value(&self, other: &Node, socket_name: &str) -> bool {
        match (self.get(socket_name), other.get(socket_name)) {
            (Some(a), Some(b)) => a.bit_equal(b),
            (None, None) => true,
            _ => false,
        }
    }
    /// Whole-node equality: same type and every socket value equal.
    pub fn equals(&self, other: &Node) -> bool {
        self.type_name == other.type_name
            && self.sockets.len() == other.sockets.len()
            && self.sockets.iter().all(|s| self.equals_value(other, &s.name))
    }
    /// FNV-1a hash over type name and socket values in declaration
    /// order (stand-in for the MD5 the original feeds).
    pub fn hash(&self) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        let mut feed = |bytes: &[u8]| {
            for b in bytes {
                h ^= *b as u64;
                h = h.wrapping_mul(0x100000001b3);
            }
        };
        feed(self.type_name.as_bytes());
        for socket in &self.sockets {
            feed(socket.name.as_bytes());
            if let Some(value) = self.values.get(&socket.name) {
                feed(format!("{:?}", value).as_bytes());
            }
        }
        h
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn diffuse() -> Node {
        Node::new(
            "diffuse",
            "diffuse_bsdf",
            vec![
                Socket::new("color", SocketKind::Color, Some(Value::Float3([0.8; 3]))),
                Socket::new("roughness", SocketKind::Float, Some(Value::Float(0.0))),
                Socket::new("label", SocketKind::String, Some(Value::Text("".into()))),
            ],
        )
    }
    #[test]
    fn typed_access_and_defaults() {
        let mut n = diffuse();
        assert_eq!(n.get_float3("color"), [0.8; 3]);
        assert!(n.has_default_value("roughness"));
        assert!(n.set_float("roughness", 0.5));
        assert!(!n.has_default_value("roughness"));
        assert!(!n.set_float("color", 1.0));
        assert!(n.set_string("label", "mat"));
        assert_eq!(n.get_string("label"), "mat");
        assert!(n.set_default_value("roughness"));
        assert_eq!(n.get_float("roughness"), 0.0);
    }
    #[test]
    fn copy_equals_hash() {
        let mut a = diffuse();
        let mut b = diffuse();
        assert!(a.equals(&b));
        assert_eq!(a.hash(), b.hash());
        a.set_float3("color", [1.0, 0.0, 0.0]);
        assert!(!a.equals(&b));
        assert!(b.copy_value("color", &a, "color"));
        assert!(a.equals(&b));
        assert!(a.equals_value(&b, "color"));
    }
    #[test]
    fn arrays() {
        let mut n = Node::new(
            "arr",
            "test",
            vec![Socket::new("weights", SocketKind::FloatArray, None)],
        );
        assert!(n.set("weights", Value::FloatArray(vec![0.25, 0.75])));
        assert_eq!(n.get_float_array("weights"), [0.25, 0.75]);
        assert!(SocketKind::Float3Array.is_socket_array_float3());
    }
}
