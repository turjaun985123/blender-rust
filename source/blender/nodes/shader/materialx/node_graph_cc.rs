//! Rust port of `source/blender/nodes/shader/materialx/node_graph.cc`: unique MaterialX node naming.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/materialx/node_graph.cc";
pub const ORIGINAL_LINES: u32 = 178;
pub const STATUS: &str = "written-partial: MaterialX/USD valid-name sanitization approximated (invalid chars to underscore); graph element represented by name sets";

/// Item types in upstream order (arithmetic types ordered by cast rank).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum ItemType {
    Any = 0, Empty, Multioutput, String, Filename,
    Boolean, Integer, Float, Vector2, Vector3, Color3, Vector4, Color4,
    Bsdf, Edf, DisplacementShader, SurfaceShader, Material, SurfaceOpacity,
}
impl ItemType {
    pub fn type_str(self) -> &'static str {
        match self {
            ItemType::Any => "any", ItemType::Empty => "",
            ItemType::Multioutput => "multioutput", ItemType::String => "string",
            ItemType::Filename => "filename", ItemType::Boolean => "boolean",
            ItemType::Integer => "integer", ItemType::Float => "float",
            ItemType::Vector2 => "vector2", ItemType::Vector3 => "vector3",
            ItemType::Vector4 => "vector4", ItemType::Color3 => "color3",
            ItemType::Color4 => "color4", ItemType::Bsdf => "BSDF",
            ItemType::Edf => "EDF", ItemType::DisplacementShader => "displacementshader",
            ItemType::SurfaceShader => "surfaceshader", ItemType::Material => "material",
            ItemType::SurfaceOpacity => "opacity",
        }
    }
    pub fn is_arithmetic(self) -> bool {
        self >= ItemType::Boolean && self <= ItemType::Color4
    }
}
/// Socket datatypes (DNA_node_types.h).
pub mod socket_type {
    pub const FLOAT: i32 = 0; pub const VECTOR: i32 = 1; pub const RGBA: i32 = 2;
    pub const SHADER: i32 = 3; pub const BOOLEAN: i32 = 4; pub const INT: i32 = 6;
    pub const STRING: i32 = 7; pub const CUSTOM: i32 = -1;
}
#[derive(Clone, Debug, PartialEq)]
pub enum MxValue {
    Bool(bool), Int(i32), Float(f32), Vector3([f32; 3]), Color4([f32; 4]),
    Color3([f32; 3]), String(String),
}
impl MxValue {
    pub fn value_type(&self) -> ItemType {
        match self {
            MxValue::Bool(_) => ItemType::Boolean, MxValue::Int(_) => ItemType::Integer,
            MxValue::Float(_) => ItemType::Float, MxValue::Vector3(_) => ItemType::Vector3,
            MxValue::Color4(_) => ItemType::Color4, MxValue::Color3(_) => ItemType::Color3,
            MxValue::String(_) => ItemType::String,
        }
    }
}
/// Expression-record stand-in for a MaterialX item.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeItem {
    pub item_type: ItemType,
    pub category: Option<String>,
    pub name: Option<String>,
    pub value: Option<MxValue>,
    pub inputs: Vec<(String, NodeItem)>,
    pub is_input: bool,
    pub is_output: bool,
}
impl NodeItem {
    pub fn empty() -> Self {
        Self { item_type: ItemType::Empty, category: None, name: None, value: None,
               inputs: Vec::new(), is_input: false, is_output: false }
    }
    pub fn is_truthy(&self) -> bool {
        self.value.is_some() || self.category.is_some() || self.is_input || self.is_output
    }
    pub fn val(value: MxValue) -> Self {
        let ty = value.value_type();
        Self { value: Some(value), item_type: ty, ..Self::empty() }
    }
    pub fn create_node(&self, category: &str, ty: ItemType,
                       inputs: Vec<(&str, NodeItem)>) -> Self {
        Self { item_type: ty, category: Some(category.to_string()),
               inputs: inputs.into_iter().filter(|(_, i)| i.is_truthy())
                   .map(|(n, i)| (n.to_string(), i)).collect(),
               ..Self::empty() }
    }
    pub fn set_input(&mut self, name: &str, item: NodeItem) {
        if let Some(slot) = self.inputs.iter_mut().find(|(n, _)| n == name) {
            slot.1 = item;
        } else { self.inputs.push((name.to_string(), item)); }
    }
    pub fn convert(&self, to_type: ItemType) -> Self {
        if self.item_type == ItemType::Empty || self.item_type == to_type
            || to_type == ItemType::Any { return self.clone(); }
        match to_type {
            ItemType::Edf if self.item_type.is_arithmetic() =>
                self.create_node("uniform_edf", ItemType::Edf,
                    vec![("color", self.convert(ItemType::Color3))]),
            ItemType::DisplacementShader if self.item_type.is_arithmetic() =>
                self.create_node("displacement", ItemType::DisplacementShader,
                    vec![("displacement", self.convert(ItemType::Vector3))]),
            ItemType::SurfaceOpacity => self.convert(ItemType::Float),
            ItemType::Bsdf | ItemType::SurfaceShader | ItemType::Material
            | ItemType::Edf | ItemType::DisplacementShader => Self::empty(),
            _ if self.item_type.is_arithmetic() && to_type.is_arithmetic() =>
                self.create_node("convert", to_type, vec![("in", self.clone())]),
            _ => Self::empty(),
        }
    }
    pub fn is_convertible(from_socket_type: i32, to_type: ItemType) -> bool {
        use socket_type as s;
        match to_type {
            ItemType::Any => true,
            ItemType::Empty | ItemType::Multioutput => false,
            ItemType::String | ItemType::Filename => from_socket_type == s::STRING,
            ItemType::Boolean => from_socket_type == s::BOOLEAN,
            ItemType::Integer => from_socket_type == s::INT,
            ItemType::Float | ItemType::Vector2 | ItemType::Vector3 | ItemType::Color3
            | ItemType::Vector4 | ItemType::Color4 | ItemType::DisplacementShader =>
                matches!(from_socket_type, s::FLOAT | s::VECTOR | s::RGBA),
            ItemType::Edf =>
                matches!(from_socket_type, s::FLOAT | s::VECTOR | s::RGBA | s::SHADER),
            ItemType::Bsdf | ItemType::SurfaceShader | ItemType::Material
            | ItemType::SurfaceOpacity => from_socket_type == s::SHADER,
        }
    }
}

use std::collections::{HashMap, HashSet};

pub const ANONYMOUS_NODE_NAME_PREFIX: &str = "node";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExportParams {
    pub output_node_name: String,
    pub new_active_uvmap_name: String,
    pub original_active_uvmap_name: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NodeKey {
    pub node_id: u64, pub socket_name: String,
    pub to_type: ItemType, pub graph_element_id: u64,
}

/// Valid MaterialX/USD name: invalid characters become underscores and a
/// leading underscore is prefixed so the name does not start with one.
pub fn valid_name(name: &str) -> String {
    let mut res: String = name.chars().map(|c| {
        if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }
    }).collect();
    if res.starts_with('_') { res = format!("node{res}"); }
    res
}

/// Blender unique-name rule with `_` delimiter: append `_001`, `_002`, ...,
/// continuing from an existing numeric suffix when present.
pub fn uniquename<F: Fn(&str) -> bool>(is_taken: F, name: &str) -> String {
    if !is_taken(name) { return name.to_string(); }
    let (left, mut number) = split_name_number(name);
    loop {
        number += 1;
        let candidate = if left.is_empty() {
            format!("_{number:03}")
        } else { format!("{left}_{number:03}") };
        if !is_taken(&candidate) { return candidate; }
    }
}
fn split_name_number(name: &str) -> (String, i32) {
    if let Some(pos) = name.rfind('_') {
        let suffix = &name[pos + 1..];
        if !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit()) {
            if let Ok(n) = suffix.parse::<i32>() {
                return (name[..pos].to_string(), n);
            }
        }
    }
    (name.to_string(), 0)
}

#[derive(Clone, Debug, Default)]
pub struct NodeGraph {
    pub depsgraph_id: Option<u64>,
    pub material_id: Option<u64>,
    pub export_params: ExportParams,
    pub graph_element_id: u64,
    pub key_to_name_map: HashMap<NodeKey, String>,
    pub used_node_names: HashSet<String>,
    pub node_name_prefix: String,
    pub node_names: HashSet<String>,
    pub input_names: HashSet<String>,
    pub output_names: HashSet<String>,
    /// Whether child graphs become real MaterialX node-graphs (upstream
    /// compile-time option, off by default).
    pub use_nodegraph: bool,
}
impl NodeGraph {
    pub fn new(depsgraph_id: Option<u64>, material_id: Option<u64>,
               export_params: ExportParams, graph_element_id: u64) -> Self {
        Self { depsgraph_id, material_id, export_params, graph_element_id,
               ..Self::default() }
    }
    /// Child graph for a node group. Without node-graphs the child shares the
    /// parent element and accumulates a name prefix; with node-graphs it gets
    /// its own element and a fresh name cache.
    pub fn child(&self, child_name: &str) -> Self {
        let valid_child = valid_name(child_name);
        let mut child = self.clone();
        if self.use_nodegraph {
            child.graph_element_id = self.graph_element_id.wrapping_add(1);
            child.key_to_name_map = HashMap::new();
        } else {
            child.node_name_prefix =
                format!("{}{}_", self.node_name_prefix, valid_child);
        }
        child
    }
    pub fn empty_node(&self) -> NodeItem { NodeItem::empty() }
    pub fn get_node(&self, name: &str) -> NodeItem {
        if self.node_names.contains(name) {
            NodeItem { name: Some(name.to_string()),
                       category: Some(String::new()), ..NodeItem::empty() }
        } else { NodeItem::empty() }
    }
    pub fn get_output(&self, name: &str) -> NodeItem {
        if self.output_names.contains(name) {
            NodeItem { name: Some(name.to_string()), is_output: true, ..NodeItem::empty() }
        } else { NodeItem::empty() }
    }
    pub fn get_input(&self, name: &str) -> NodeItem {
        if self.input_names.contains(name) {
            NodeItem { name: Some(name.to_string()), is_input: true, ..NodeItem::empty() }
        } else { NodeItem::empty() }
    }
    /// Unique name for a Blender node's output: node name, plus socket name
    /// when the node has several outputs, plus the target type when set.
    /// Cached per (node, socket, type, graph) so conflicts stay stable.
    pub fn unique_node_name(&mut self, node_id: u64, node_name: &str,
                            socket_out_name: &str, output_count: usize,
                            to_type: ItemType) -> String {
        let key = NodeKey { node_id, socket_name: socket_out_name.to_string(),
                            to_type, graph_element_id: self.graph_element_id };
        if let Some(existing) = self.key_to_name_map.get(&key) {
            return existing.clone();
        }
        let mut name = node_name.to_string();
        if !socket_out_name.is_empty() && output_count > 1 {
            name = format!("{name}_{socket_out_name}");
        }
        if to_type != ItemType::Empty {
            name = format!("{name}_{}", to_type.type_str());
        }
        name = format!("{}{}", self.node_name_prefix, valid_name(&name));
        if name.starts_with(ANONYMOUS_NODE_NAME_PREFIX) {
            name = format!("b{name}");
        }
        let output_name = self.export_params.output_node_name.clone();
        let taken = |candidate: &str| candidate == output_name
            || self.node_names.contains(candidate)
            || self.used_node_names.contains(candidate);
        name = uniquename(taken, &name);
        self.used_node_names.insert(name.clone());
        self.key_to_name_map.insert(key, name.clone());
        name
    }
    pub fn set_output_node_name(&mut self, item: &mut NodeItem) {
        if item.category.is_some() {
            item.name = Some(self.export_params.output_node_name.clone());
            self.node_names.insert(self.export_params.output_node_name.clone());
        }
    }
    pub fn unique_anonymous_node_name(existing: &HashSet<String>) -> String {
        uniquename(|c| existing.contains(c), ANONYMOUS_NODE_NAME_PREFIX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn naming() {
        assert_eq!(valid_name("_foo bar"), "node_foo_bar");
        let mut graph = NodeGraph::new(None, None, ExportParams {
            output_node_name: "out".into(), ..ExportParams::default() }, 1);
        let a = graph.unique_node_name(1, "node_tex", "Color", 2, ItemType::Float);
        assert_eq!(a, "bnode_tex_Color_float");
        // Cached: same key returns the same name.
        assert_eq!(graph.unique_node_name(1, "node_tex", "Color", 2, ItemType::Float), a);
        let b = graph.unique_node_name(2, "node_tex", "Color", 2, ItemType::Float);
        assert_eq!(b, "bnode_tex_Color_float_001");
        let child = graph.child("My Group");
        assert_eq!(child.node_name_prefix, "My_Group_");
    }
}
