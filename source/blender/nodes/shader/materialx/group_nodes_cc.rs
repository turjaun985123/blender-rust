//! Rust port of `source/blender/nodes/shader/materialx/group_nodes.cc`: group input/output MaterialX parsing.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/materialx/group_nodes.cc";
pub const ORIGINAL_LINES: u32 = 162;
pub const STATUS: &str = "written-partial: MaterialX node-graph mode represented by flag; valid-name sanitization approximated";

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

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct SocketRecord {
    pub identifier: String,
    pub socket_type: i32,
    pub default: Option<MxValue>,
    pub available: bool,
    pub link: Option<LinkRecord>,
}
impl SocketRecord {
    pub fn new(identifier: &str, socket_type: i32) -> Self {
        Self { identifier: identifier.to_string(), socket_type, default: None,
               available: true, link: None }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct LinkRecord {
    pub from_node: u64,
    pub from_socket: String,
    pub is_used: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind { Regular, Reroute, Group, GroupInput, GroupOutput }
#[derive(Clone, Debug, PartialEq)]
pub struct NodeRecord {
    pub id: u64,
    pub name: String,
    pub legacy_type: i32,
    pub kind: NodeKind,
    pub inputs: Vec<SocketRecord>,
    pub outputs: Vec<SocketRecord>,
    /// Group tree id for group nodes.
    pub group_tree: Option<u64>,
    pub has_materialx_fn: bool,
}
impl NodeRecord {
    pub fn input_by_identifier(&self, identifier: &str) -> Option<&SocketRecord> {
        self.inputs.iter().find(|s| s.identifier == identifier)
    }
    pub fn output_by_identifier(&self, identifier: &str) -> Option<&SocketRecord> {
        self.outputs.iter().find(|s| s.identifier == identifier)
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeRecord {
    pub id: u64,
    pub name: String,
    pub nodes: Vec<NodeRecord>,
    pub has_link_cycle: bool,
}
impl TreeRecord {
    pub fn node(&self, id: u64) -> Option<&NodeRecord> {
        self.nodes.iter().find(|n| n.id == id)
    }
    pub fn group_output_node(&self) -> Option<&NodeRecord> {
        self.nodes.iter().find(|n| n.kind == NodeKind::GroupOutput)
    }
    pub fn group_input_nodes(&self) -> Vec<&NodeRecord> {
        self.nodes.iter().filter(|n| n.kind == NodeKind::GroupInput).collect()
    }
}
/// All trees by id, plus per-node MaterialX compute callbacks. A callback
/// receives a parser facade and returns the item for its output socket.
pub struct Registry {
    pub trees: HashMap<u64, TreeRecord>,
    pub warnings: Vec<String>,
}
impl Registry {
    pub fn new() -> Self { Self { trees: HashMap::new(), warnings: Vec::new() } }
}
impl Default for Registry { fn default() -> Self { Self::new() } }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExportParams {
    pub output_node_name: String,
    pub new_active_uvmap_name: String,
    pub original_active_uvmap_name: String,
}

pub const USE_MATERIALX_NODEGRAPH: bool = false;

pub fn valid_name(name: &str) -> String {
    let mut res: String = name.chars().map(|c| {
        if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }
    }).collect();
    if res.starts_with('_') { res = format!("node{res}"); }
    res
}
pub fn out_name(identifier: &str) -> String { valid_name(&format!("out_{identifier}")) }
pub fn in_name(identifier: &str) -> String { valid_name(&format!("in_{identifier}")) }

/// Callbacks into the base parser: fetch an input by index as link or value.
pub struct GroupCallbacks<'a> {
    pub get_input_link: &'a mut dyn FnMut(usize, ItemType) -> NodeItem,
    pub get_input_value: &'a mut dyn FnMut(usize, ItemType) -> NodeItem,
    pub create_output: &'a mut dyn FnMut(&str, NodeItem) -> NodeItem,
    pub create_input: &'a mut dyn FnMut(&str, NodeItem) -> NodeItem,
    pub existing_output: &'a dyn Fn(&str) -> Option<NodeItem>,
    pub existing_input: &'a dyn Fn(&str) -> Option<NodeItem>,
}

/// Group node: parse the group's output node inside a child graph named
/// after the group (skipping the ID prefix). Missing output node -> empty.
pub fn group_compute(registry: &Registry, group_node: &NodeRecord,
                     socket_out_index: usize, to_type: ItemType,
                     use_group_default: bool,
                     parse_group_output: &mut dyn FnMut(&TreeRecord, &NodeRecord,
                         usize, ItemType, bool) -> NodeItem) -> NodeItem {
    let group = match group_node.group_tree
        .and_then(|id| registry.trees.get(&id)) {
        Some(g) => g, None => return NodeItem::empty(),
    };
    match group.group_output_node() {
        Some(output_node) => parse_group_output(group, output_node,
                                                socket_out_index, to_type,
                                                use_group_default),
        None => NodeItem::empty(),
    }
}
pub fn group_compute_full(item: NodeItem, to_type: ItemType) -> NodeItem {
    if to_type.is_arithmetic() { item.convert(to_type) } else { item }
}

/// Group output: without node-graphs, forward the matching input (value when
/// group defaults apply, otherwise the link). With node-graphs, materialize
/// every input as a graph output and return the requested one.
pub fn group_output_compute(node: &NodeRecord, socket_out_index: usize,
                            to_type: ItemType, use_group_default: bool,
                            use_nodegraph: bool,
                            callbacks: &mut GroupCallbacks) -> NodeItem {
    if use_nodegraph {
        let mut outputs = Vec::new();
        for (i, socket) in node.inputs.iter().enumerate() {
            let value_type = if to_type.is_arithmetic() { ItemType::Any } else { to_type };
            let mut value = (callbacks.get_input_value)(i, value_type);
            if value.value.is_some() {
                value = NodeItem::empty().create_node("constant", value.item_type,
                    vec![("value", value)]);
            }
            if value.is_truthy() {
                outputs.push((callbacks.create_output)(
                    &out_name(&socket.identifier), value));
            }
        }
        return outputs.get(socket_out_index).cloned().unwrap_or_else(NodeItem::empty);
    }
    if use_group_default {
        (callbacks.get_input_value)(socket_out_index, to_type)
    } else {
        (callbacks.get_input_link)(socket_out_index, to_type)
    }
}
pub fn group_output_compute_full(node: &NodeRecord, socket_out_identifier: &str,
                                 socket_out_index: usize, to_type: ItemType,
                                 use_group_default: bool, use_nodegraph: bool,
                                 callbacks: &mut GroupCallbacks) -> NodeItem {
    if use_nodegraph {
        if let Some(existing) = (callbacks.existing_output)(&out_name(socket_out_identifier)) {
            if existing.is_output { return existing; }
        }
    }
    group_output_compute(node, socket_out_index, to_type,
                         use_group_default, use_nodegraph, callbacks)
}

/// Group input: forward to the parent group node's matching input.
pub fn group_input_compute(socket_out_index: usize, to_type: ItemType,
                           use_group_default: bool, use_nodegraph: bool,
                           socket_out_identifier: &str,
                           parent: &mut GroupCallbacks,
                           local: &mut GroupCallbacks) -> NodeItem {
    if use_nodegraph {
        let mut value = (parent.get_input_link)(socket_out_index, to_type);
        if !value.is_truthy() { return NodeItem::empty(); }
        if value.value.is_some() {
            value = NodeItem::empty().create_node("constant", value.item_type,
                vec![("value", value)]);
        }
        return (local.create_input)(&in_name(socket_out_identifier), value);
    }
    if use_group_default {
        (parent.get_input_value)(socket_out_index, to_type)
    } else {
        (parent.get_input_link)(socket_out_index, to_type)
    }
}
pub fn group_input_compute_full(socket_out_index: usize, to_type: ItemType,
                                use_group_default: bool, use_nodegraph: bool,
                                socket_out_identifier: &str,
                                parent: &mut GroupCallbacks,
                                local: &mut GroupCallbacks) -> NodeItem {
    if use_nodegraph {
        if let Some(existing) = (local.existing_input)(&in_name(socket_out_identifier)) {
            if existing.is_input { return existing; }
        }
    }
    group_input_compute(socket_out_index, to_type, use_group_default,
                        use_nodegraph, socket_out_identifier, parent, local)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn forwarding() {
        let node = NodeRecord { id: 1, name: "Group Output".into(), legacy_type: 0,
            kind: NodeKind::GroupOutput,
            inputs: vec![SocketRecord::new("Color", socket_type::RGBA)],
            outputs: vec![], group_tree: None, has_materialx_fn: false };
        let mut link = |_: usize, _: ItemType| NodeItem::val(MxValue::Float(1.0));
        let mut value = |_: usize, _: ItemType| NodeItem::val(MxValue::Float(2.0));
        let mut create_out = |_: &str, item: NodeItem| item;
        let mut create_in = |_: &str, item: NodeItem| item;
        let existing = |_: &str| None;
        let mut callbacks = GroupCallbacks {
            get_input_link: &mut link, get_input_value: &mut value,
            create_output: &mut create_out, create_input: &mut create_in,
            existing_output: &existing, existing_input: &existing };
        let linked = group_output_compute(&node, 0, ItemType::Float, false, false,
                                          &mut callbacks);
        assert_eq!(linked.value, Some(MxValue::Float(1.0)));
        let defaulted = group_output_compute(&node, 0, ItemType::Float, true, false,
                                             &mut callbacks);
        assert_eq!(defaulted.value, Some(MxValue::Float(2.0)));
        assert_eq!(out_name("Color"), "out_Color");
    }
}
