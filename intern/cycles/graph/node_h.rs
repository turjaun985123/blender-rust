//! Rust port of `intern/cycles/graph/node.h`: the graph node base —
//! typed socket value access, modified-flag tracking, ownership and
//! reference counting. Socket values are carried in a value enum
//! instead of struct offsets.
pub const ORIGINAL_PATH: &str = "intern/cycles/graph/node.h";
pub const ORIGINAL_LINES: u32 = 236;
pub const STATUS: &str = "written";

use std::collections::HashMap;
use std::sync::atomic::{AtomicI32, Ordering};

/// Forward-declared collaborators.
pub const FORWARD_DECLS: [&str; 4] = ["MD5Hash", "Node", "NodeType", "Transform"];

/// 3x4 affine transform (row-major), identity by default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform(pub [f32; 12]);

impl Default for Transform {
    fn default() -> Self {
        Self([1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0])
    }
}

/// A socket value of any declared kind.
#[derive(Clone, Debug, PartialEq)]
pub enum SocketValue {
    Bool(bool),
    Int(i32),
    UInt(u32),
    UInt64(u64),
    Float(f32),
    Float2([f32; 2]),
    Float3([f32; 3]),
    Text(String),
    Transform(Transform),
    NodeRef(Option<usize>),
    BoolArray(Vec<bool>),
    IntArray(Vec<i32>),
    FloatArray(Vec<f32>),
    Float2Array(Vec<[f32; 2]>),
    Float3Array(Vec<[f32; 3]>),
    StringArray(Vec<String>),
    TransformArray(Vec<Transform>),
    NodeArray(Vec<Option<usize>>),
}

/// Socket descriptor as the node sees it (name + modified bit + default).
#[derive(Clone, Debug, PartialEq)]
pub struct SocketDesc {
    pub name: String,
    pub modified_flag_bit: u8,
    pub default_value: Option<SocketValue>,
}

/// Owner of a node (scene/shader graph), identified by name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodeOwner {
    pub name: String,
}

/// Graph node: name, type name (with base chain), socket values,
/// modified mask, owner and atomic reference count.
#[derive(Debug)]
pub struct Node {
    pub name: String,
    pub type_name: String,
    pub base_type_names: Vec<String>,
    values: HashMap<String, SocketValue>,
    defaults: HashMap<String, SocketValue>,
    modified: [u64; 2],
    owner: Option<NodeOwner>,
    ref_count: AtomicI32,
}

impl Clone for Node {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            type_name: self.type_name.clone(),
            base_type_names: self.base_type_names.clone(),
            values: self.values.clone(),
            defaults: self.defaults.clone(),
            modified: self.modified,
            owner: self.owner.clone(),
            ref_count: AtomicI32::new(self.reference_count()),
        }
    }
}

impl Node {
    pub fn new(name: &str, type_name: &str) -> Self {
        Self {
            name: name.to_string(),
            type_name: type_name.to_string(),
            base_type_names: Vec::new(),
            values: HashMap::new(),
            defaults: HashMap::new(),
            modified: [0; 2],
            owner: None,
            ref_count: AtomicI32::new(0),
        }
    }
    /// Declare a socket with its default; the current value starts at
    /// the default and the socket starts unmodified.
    pub fn declare_socket(&mut self, desc: SocketDesc) {
        if let Some(default) = &desc.default_value {
            self.defaults.insert(desc.name.clone(), default.clone());
            self.values.insert(desc.name.clone(), default.clone());
        }
    }
    fn tag_bit(&mut self, bit: u8) {
        let bit = (bit % 128) as usize;
        self.modified[bit / 64] |= 1u64 << (bit % 64);
    }
    /// Generic set: store value and tag the socket modified.
    pub fn set(&mut self, socket: &SocketDesc, value: SocketValue) {
        self.values.insert(socket.name.clone(), value);
        self.tag_bit(socket.modified_flag_bit);
    }
    pub fn get(&self, socket: &SocketDesc) -> Option<&SocketValue> {
        self.values.get(&socket.name)
    }
    pub fn get_bool(&self, socket: &SocketDesc) -> bool {
        matches!(self.get(socket), Some(SocketValue::Bool(true)))
    }
    pub fn get_int(&self, socket: &SocketDesc) -> i32 {
        match self.get(socket) {
            Some(SocketValue::Int(v)) => *v,
            _ => 0,
        }
    }
    pub fn get_float(&self, socket: &SocketDesc) -> f32 {
        match self.get(socket) {
            Some(SocketValue::Float(v)) => *v,
            _ => 0.0,
        }
    }
    pub fn get_float3(&self, socket: &SocketDesc) -> [f32; 3] {
        match self.get(socket) {
            Some(SocketValue::Float3(v)) => *v,
            _ => [0.0; 3],
        }
    }
    pub fn get_string(&self, socket: &SocketDesc) -> &str {
        match self.get(socket) {
            Some(SocketValue::Text(v)) => v,
            _ => "",
        }
    }
    pub fn get_transform(&self, socket: &SocketDesc) -> Transform {
        match self.get(socket) {
            Some(SocketValue::Transform(v)) => *v,
            _ => Transform::default(),
        }
    }
    pub fn get_node(&self, socket: &SocketDesc) -> Option<usize> {
        match self.get(socket) {
            Some(SocketValue::NodeRef(v)) => *v,
            _ => None,
        }
    }
    pub fn has_default_value(&self, socket: &SocketDesc) -> bool {
        match (self.values.get(&socket.name), self.defaults.get(&socket.name)) {
            (Some(v), Some(d)) => v == d,
            _ => false,
        }
    }
    pub fn set_default_value(&mut self, socket: &SocketDesc) {
        if let Some(default) = self.defaults.get(&socket.name).cloned() {
            self.values.insert(socket.name.clone(), default);
        }
    }
    pub fn socket_is_modified(&self, socket: &SocketDesc) -> bool {
        let bit = (socket.modified_flag_bit % 128) as usize;
        self.modified[bit / 64] & (1u64 << (bit % 64)) != 0
    }
    pub fn is_modified(&self) -> bool {
        self.modified.iter().any(|w| *w != 0)
    }
    pub fn tag_modified(&mut self) {
        self.modified = [u64::MAX; 2];
    }
    pub fn clear_modified(&mut self) {
        self.modified = [0; 2];
    }
    /// Names of modified sockets among `sockets`, for debug printing.
    pub fn modified_socket_names<'a>(&self, sockets: &'a [SocketDesc]) -> Vec<&'a str> {
        sockets
            .iter()
            .filter(|s| self.socket_is_modified(s))
            .map(|s| s.name.as_str())
            .collect()
    }
    /// Type test taking base classes into account.
    pub fn is_a(&self, type_name: &str) -> bool {
        self.type_name == type_name || self.base_type_names.iter().any(|b| b == type_name)
    }
    pub fn get_owner(&self) -> Option<&NodeOwner> {
        self.owner.as_ref()
    }
    pub fn set_owner(&mut self, owner: Option<NodeOwner>) {
        self.owner = owner;
    }
    pub fn reference_count(&self) -> i32 {
        self.ref_count.load(Ordering::SeqCst)
    }
    pub fn reference(&self) {
        self.ref_count.fetch_add(1, Ordering::SeqCst);
    }
    pub fn dereference(&self) -> i32 {
        self.ref_count.fetch_sub(1, Ordering::SeqCst) - 1
    }
    /// Approximate in-memory size: fixed part plus stored values.
    pub fn get_total_size_in_bytes(&self) -> usize {
        128 + self.values.len() * 32 + self.name.len() + self.type_name.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn roughness() -> SocketDesc {
        SocketDesc {
            name: "roughness".into(),
            modified_flag_bit: 3,
            default_value: Some(SocketValue::Float(0.5)),
        }
    }
    #[test]
    fn set_get_and_modified() {
        let mut node = Node::new("diffuse", "diffuse_bsdf");
        node.base_type_names.push("shader_node".into());
        let socket = roughness();
        node.declare_socket(socket.clone());
        assert_eq!(node.get_float(&socket), 0.5);
        assert!(node.has_default_value(&socket));
        assert!(!node.is_modified());
        node.set(&socket, SocketValue::Float(0.9));
        assert!(node.socket_is_modified(&socket));
        assert!(!node.has_default_value(&socket));
        node.set_default_value(&socket);
        assert!(node.has_default_value(&socket));
        node.clear_modified();
        assert!(!node.is_modified());
        assert!(node.is_a("shader_node"));
        assert!(node.is_a("diffuse_bsdf"));
        assert!(!node.is_a("glossy_bsdf"));
    }
    #[test]
    fn ref_count_and_owner() {
        let mut node = Node::new("n", "t");
        node.reference();
        node.reference();
        assert_eq!(node.reference_count(), 2);
        assert_eq!(node.dereference(), 1);
        node.set_owner(Some(NodeOwner { name: "scene".into() }));
        assert_eq!(node.get_owner().unwrap().name, "scene");
    }
}
