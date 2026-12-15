//! Rust port of `source/blender/nodes/intern/socket_value_inference.cc`: static socket value inference.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/socket_value_inference.cc";
pub const ORIGINAL_LINES: u32 = 1092;
pub const STATUS: &str = "written-partial: multi-function node evaluation and RNA/animation-data gathering substituted by caller callbacks and animated-socket set; task stack replaced by memoized recursion";

use std::collections::{HashMap, HashSet};

pub const SOCK_CUSTOM: i32 = -1;
pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_VECTOR: i32 = 1;
pub const SOCK_RGBA: i32 = 2;
pub const SOCK_SHADER: i32 = 3;
pub const SOCK_BOOLEAN: i32 = 4;
pub const SOCK_INT: i32 = 6;
pub const SOCK_STRING: i32 = 7;
pub const SOCK_MENU: i32 = 15;

#[derive(Clone, Debug, PartialEq)]
pub enum InferenceValue {
    Unknown, Bool(bool), Int(i32), Float(f32), Vector([f32; 3]), Menu(i32),
}
impl InferenceValue {
    pub fn is_unknown(&self) -> bool { matches!(self, InferenceValue::Unknown) }
    pub fn is_primitive(&self) -> bool { !self.is_unknown() }
    pub fn as_bool(&self) -> Option<bool> {
        match self { InferenceValue::Bool(b) => Some(*b), _ => None }
    }
    pub fn as_int(&self) -> Option<i32> {
        match self { InferenceValue::Int(i) => Some(*i), _ => None }
    }
    pub fn as_float(&self) -> Option<f32> {
        match self { InferenceValue::Float(f) => Some(*f), _ => None }
    }
    pub fn as_vector(&self) -> Option<[f32; 3]> {
        match self { InferenceValue::Vector(v) => Some(*v), _ => None }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchKind { Switch, IndexSwitch, MenuSwitch, Mix, MixShader }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Regular, Undefined, CustomGroup, Group, GroupInput, GroupOutput, Reroute,
    Switch(SwitchKind), SimulationInput, RepeatInput,
    ForeachInput, ForeachOutput, CaptureAttribute, Warning, EnableOutput,
    OutputNode, ImplicitConversion, FloatMath, VectorMath, IntegerMath, BooleanMath,
}
#[derive(Clone, Debug, PartialEq)]
pub struct SocketRecord {
    pub identifier: String,
    pub name: String,
    pub socket_type: i32,
    pub idname: String,
    pub available: bool,
    pub multi_input: bool,
    pub default: Option<InferenceValue>,
    pub has_declaration: bool,
    pub default_input_is_value: bool,
    /// Indices (tree-local node, output index) linked into this input.
    pub links: Vec<LinkRecord>,
    /// For outputs: (node, input index, link used) targets.
    pub targets: Vec<(usize, usize, bool)>,
}
impl SocketRecord {
    pub fn new(identifier: &str, socket_type: i32) -> Self {
        Self { identifier: identifier.to_string(), name: identifier.to_string(),
               socket_type, idname: String::new(), available: true,
               multi_input: false, default: None, has_declaration: true,
               default_input_is_value: true, links: Vec::new(), targets: Vec::new() }
    }
    pub fn is_virtual(&self) -> bool {
        self.socket_type == SOCK_CUSTOM && self.idname == "NodeSocketVirtual"
    }
    pub fn is_directly_linked(&self) -> bool {
        !self.links.is_empty() || !self.targets.is_empty()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkRecord { pub from_node: usize, pub from_output: usize, pub is_used: bool }

#[derive(Clone, Debug, PartialEq)]
pub struct NodeRecord {
    pub name: String,
    pub kind: NodeKind,
    pub muted: bool,
    pub inputs: Vec<SocketRecord>,
    pub outputs: Vec<SocketRecord>,
    pub group_tree: Option<u64>,
    pub group_missing: bool,
    /// Paired zone output node index (simulation/repeat/foreach).
    pub paired_node: Option<usize>,
    /// (input index, output index) internal links for muted nodes.
    pub internal_links: Vec<(usize, usize)>,
    /// Menu-switch enum identifiers per item / mix storage summary.
    pub menu_item_ids: Vec<i32>,
    pub mix_data_type: i32,
    pub mix_blend_is_ramp: bool,
    pub mix_clamp_factor: bool,
    pub mix_non_uniform: bool,
    pub math_operation: i32,
    pub has_multi_function: bool,
    pub has_usage_inference_fn: bool,
}
impl NodeRecord {
    pub fn new(name: &str, kind: NodeKind) -> Self {
        Self { name: name.to_string(), kind, muted: false, inputs: Vec::new(),
               outputs: Vec::new(), group_tree: None, group_missing: false,
               paired_node: None, internal_links: Vec::new(), menu_item_ids: Vec::new(),
               mix_data_type: SOCK_FLOAT, mix_blend_is_ramp: false,
               mix_clamp_factor: false, mix_non_uniform: false, math_operation: 0,
               has_multi_function: false, has_usage_inference_fn: false }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct InterfaceSocket { pub identifier: String, pub socket_type_name: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeRecord {
    pub nodes: Vec<NodeRecord>,
    pub has_link_cycle: bool,
    pub interface_inputs: Vec<InterfaceSocket>,
    pub interface_outputs: Vec<InterfaceSocket>,
}
impl TreeRecord {
    pub fn group_input_nodes(&self) -> Vec<usize> {
        self.nodes.iter().enumerate()
            .filter(|(_, n)| n.kind == NodeKind::GroupInput)
            .map(|(i, _)| i).collect()
    }
    pub fn group_output_node(&self) -> Option<usize> {
        self.nodes.iter().position(|n| n.kind == NodeKind::GroupOutput)
    }
}
/// A socket plus its compute-context path. Each frame is
/// (parent tree, group node index) for group contexts; zone contexts use
/// (tree, node) with the high bit set on the node index encoding below.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SocketKey {
    pub tree: u64,
    pub node: usize,
    pub index: usize,
    pub is_input: bool,
    pub context: Vec<(u64, usize)>,
}
impl SocketKey {
    pub fn top(tree: u64, node: usize, index: usize, is_input: bool) -> Self {
        Self { tree, node, index, is_input, context: Vec::new() }
    }
}

// Math operation codes used by the partial-evaluation rules below.
pub const NODE_MATH_MULTIPLY: i32 = 2;
pub const NODE_VECTOR_MATH_MULTIPLY: i32 = 2;
pub const NODE_VECTOR_MATH_SCALE: i32 = 10;
pub const NODE_INTEGER_MATH_MULTIPLY: i32 = 2;
pub mod boolean_math {
    pub const AND: i32 = 0; pub const OR: i32 = 1; pub const NOT: i32 = 2;
    pub const NAND: i32 = 3; pub const NOR: i32 = 4; pub const XNOR: i32 = 5;
    pub const XOR: i32 = 6; pub const IMPLY: i32 = 7; pub const NIMPLY: i32 = 8;
}

pub fn is_socket_selected_switch(socket_index: usize, condition: &InferenceValue) -> bool {
    match condition.as_bool() {
        Some(is_true) => socket_index == if is_true { 2 } else { 1 },
        None => true,
    }
}
pub fn is_socket_selected_index_switch(socket_index: usize,
                                       condition: &InferenceValue) -> bool {
    match condition.as_int() {
        Some(index) => socket_index as i32 == index + 1,
        None => true,
    }
}
pub fn is_socket_selected_menu_switch(node: &NodeRecord, socket_index: usize,
                                      condition: &InferenceValue) -> bool {
    match condition.as_int() {
        Some(menu_value) => node.menu_item_ids
            .get(socket_index.wrapping_sub(1))
            .map(|id| *id == menu_value).unwrap_or(false),
        None => true,
    }
}
pub fn is_socket_selected_mix(node: &NodeRecord, socket_name: &str,
                              condition: &InferenceValue) -> bool {
    if !condition.is_primitive() { return true; }
    if node.mix_data_type == SOCK_RGBA && !node.mix_blend_is_ramp { return true; }
    let (only_a, only_b) = if node.mix_data_type == SOCK_VECTOR && node.mix_non_uniform {
        let f = condition.as_vector().unwrap_or([0.0; 3]);
        if node.mix_clamp_factor {
            (f.iter().all(|c| *c <= 0.0), f.iter().all(|c| *c >= 1.0))
        } else { (f == [0.0; 3], f == [1.0; 3]) }
    } else {
        let f = condition.as_float().unwrap_or(0.0);
        if node.mix_clamp_factor { (f <= 0.0, f >= 1.0) }
        else { (f == 0.0, f == 1.0) }
    };
    if only_a && socket_name == "B" { return false; }
    if only_b && socket_name == "A" { return false; }
    true
}
pub fn is_socket_selected_mix_shader(socket_identifier: &str,
                                     condition: &InferenceValue) -> bool {
    match condition.as_float() {
        Some(0.0) => socket_identifier != "Shader_001",
        Some(1.0) => socket_identifier != "Shader",
        Some(_) => true,
        None => true,
    }
}
fn selected(kind: SwitchKind, node: &NodeRecord, index: usize,
            condition: &InferenceValue) -> bool {
    let socket = &node.inputs[index];
    match kind {
        SwitchKind::Switch => is_socket_selected_switch(index, condition),
        SwitchKind::IndexSwitch => is_socket_selected_index_switch(index, condition),
        SwitchKind::MenuSwitch => is_socket_selected_menu_switch(node, index, condition),
        SwitchKind::Mix => is_socket_selected_mix(node, &socket.name, condition),
        SwitchKind::MixShader =>
            is_socket_selected_mix_shader(&socket.identifier, condition),
    }
}

/// Implicit conversion between primitive inference values.
pub fn convert_value(value: &InferenceValue, from_type: i32, to_type: i32)
    -> InferenceValue {
    if !value.is_primitive() { return InferenceValue::Unknown; }
    if from_type == to_type { return value.clone(); }
    let scalar = |v: &InferenceValue| -> Option<f32> {
        match v {
            InferenceValue::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            InferenceValue::Int(i) => Some(*i as f32),
            InferenceValue::Float(f) => Some(*f),
            InferenceValue::Vector(v) => Some(v[0]),
            _ => None,
        }
    };
    match to_type {
        SOCK_BOOLEAN => scalar(value).map(|f| InferenceValue::Bool(f != 0.0))
            .unwrap_or(InferenceValue::Unknown),
        SOCK_INT => scalar(value).map(|f| InferenceValue::Int(f as i32))
            .unwrap_or(InferenceValue::Unknown),
        SOCK_FLOAT => scalar(value).map(InferenceValue::Float)
            .unwrap_or(InferenceValue::Unknown),
        SOCK_VECTOR => match value {
            InferenceValue::Vector(v) => InferenceValue::Vector(*v),
            _ => scalar(value).map(|f| InferenceValue::Vector([f; 3]))
                .unwrap_or(InferenceValue::Unknown),
        },
        SOCK_MENU => match value {
            InferenceValue::Menu(m) => InferenceValue::Menu(*m),
            InferenceValue::Int(i) => InferenceValue::Menu(*i),
            _ => InferenceValue::Unknown,
        },
        _ => InferenceValue::Unknown,
    }
}

pub struct SocketValueInferencer<'a> {
    pub trees: &'a HashMap<u64, TreeRecord>,
    pub root_tree: u64,
    /// Values for root group inputs by interface index.
    pub group_input_values: Option<&'a dyn Fn(usize) -> InferenceValue>,
    /// Top-level input sockets (by key) treated as unknown.
    pub ignored_inputs: HashSet<SocketKey>,
    /// Animated input sockets: statically unknown.
    pub animated_sockets: HashSet<SocketKey>,
    values: HashMap<SocketKey, InferenceValue>,
    visiting: HashSet<SocketKey>,
}
impl<'a> SocketValueInferencer<'a> {
    pub fn new(trees: &'a HashMap<u64, TreeRecord>, root_tree: u64) -> Self {
        Self { trees, root_tree, group_input_values: None,
               ignored_inputs: HashSet::new(), animated_sockets: HashSet::new(),
               values: HashMap::new(), visiting: HashSet::new() }
    }
    fn tree(&self, id: u64) -> Option<&TreeRecord> { self.trees.get(&id) }
    fn node(&self, key: &SocketKey) -> Option<&NodeRecord> {
        self.tree(key.tree)?.nodes.get(key.node)
    }
    fn socket(&self, key: &SocketKey) -> Option<&SocketRecord> {
        let node = self.node(key)?;
        if key.is_input { node.inputs.get(key.index) }
        else { node.outputs.get(key.index) }
    }
    pub fn get_socket_value(&mut self, key: &SocketKey) -> InferenceValue {
        if let Some(v) = self.values.get(key) { return v.clone(); }
        if self.tree(key.tree).map(|t| t.has_link_cycle).unwrap_or(false) {
            return InferenceValue::Unknown;
        }
        if !self.visiting.insert(key.clone()) { return InferenceValue::Unknown; }
        let result = self.value_task(key);
        self.visiting.remove(key);
        self.values.insert(key.clone(), result.clone());
        result
    }
    fn value_task(&mut self, key: &SocketKey) -> InferenceValue {
        let Some(node) = self.node(key).cloned() else {
            return InferenceValue::Unknown;
        };
        if node.kind == NodeKind::Undefined { return InferenceValue::Unknown; }
        if key.is_input { self.value_input(key) }
        else { self.value_output(key, &node) }
    }
    fn input_value(&mut self, key: &SocketKey, index: usize) -> InferenceValue {
        self.get_socket_value(&SocketKey { index, is_input: true, ..key.clone() })
    }
    fn value_input(&mut self, key: &SocketKey) -> InferenceValue {
        let Some(socket) = self.socket(key).cloned() else {
            return InferenceValue::Unknown;
        };
        if socket.multi_input { return InferenceValue::Unknown; }
        let source = socket.links.iter().find(|l| l.is_used).copied();
        match source {
            None => {
                if key.context.is_empty() && self.ignored_inputs.contains(key) {
                    return InferenceValue::Unknown;
                }
                if self.animated_sockets.contains(key) {
                    return InferenceValue::Unknown;
                }
                if socket.has_declaration && !socket.default_input_is_value {
                    return InferenceValue::Unknown;
                }
                socket.default.clone().unwrap_or(InferenceValue::Unknown)
            }
            Some(link) => {
                // Dangling reroutes are skipped upstream; the record model
                // marks such links unused, so they never reach here.
                let from_key = SocketKey { node: link.from_node,
                    index: link.from_output, is_input: false, ..key.clone() };
                let from_type = self.socket(&from_key)
                    .map(|s| s.socket_type).unwrap_or(SOCK_CUSTOM);
                let value = self.get_socket_value(&from_key);
                convert_value(&value, from_type, socket.socket_type)
            }
        }
    }
    fn value_output(&mut self, key: &SocketKey, node: &NodeRecord) -> InferenceValue {
        if node.muted {
            for (input, output) in &node.internal_links {
                if *output == key.index {
                    let in_key = SocketKey { index: *input, is_input: true,
                                             ..key.clone() };
                    let from_type = node.inputs[*input].socket_type;
                    let to_type = node.outputs[key.index].socket_type;
                    let value = self.get_socket_value(&in_key);
                    return convert_value(&value, from_type, to_type);
                }
            }
            return InferenceValue::Unknown;
        }
        match node.kind {
            NodeKind::Group | NodeKind::CustomGroup => {
                let Some(group_id) = node.group_tree else {
                    return InferenceValue::Unknown;
                };
                if node.group_missing { return InferenceValue::Unknown; }
                let Some(group) = self.tree(group_id).cloned() else {
                    return InferenceValue::Unknown;
                };
                if group.has_link_cycle { return InferenceValue::Unknown; }
                let Some(output_node) = group.group_output_node() else {
                    return InferenceValue::Unknown;
                };
                let mut context = key.context.clone();
                context.push((key.tree, key.node));
                self.get_socket_value(&SocketKey { tree: group_id,
                    node: output_node, index: key.index, is_input: true, context })
            }
            NodeKind::GroupInput => {
                if key.context.is_empty() {
                    return match self.group_input_values {
                        Some(f) => f(key.index),
                        None => InferenceValue::Unknown,
                    };
                }
                let (parent_tree, group_node) = *key.context.last().unwrap();
                self.get_socket_value(&SocketKey { tree: parent_tree,
                    node: group_node, index: key.index, is_input: true,
                    context: key.context[..key.context.len() - 1].to_vec() })
            }
            NodeKind::Reroute | NodeKind::ImplicitConversion => {
                let in_key = SocketKey { index: 0, is_input: true, ..key.clone() };
                let value = self.get_socket_value(&in_key);
                if node.kind == NodeKind::ImplicitConversion {
                    let from_type = node.inputs[0].socket_type;
                    let to_type = node.outputs[key.index].socket_type;
                    convert_value(&value, from_type, to_type)
                } else { value }
            }
            NodeKind::Switch(kind) => {
                if kind == SwitchKind::MenuSwitch && key.index >= 1 {
                    // Boolean "is selected" outputs.
                    let condition = self.input_value(key, 0);
                    return match condition {
                        InferenceValue::Menu(menu) => {
                            let item = node.menu_item_ids
                                .get(key.index - 1).copied();
                            InferenceValue::Bool(item == Some(menu))
                        }
                        InferenceValue::Int(menu) => {
                            let item = node.menu_item_ids
                                .get(key.index - 1).copied();
                            InferenceValue::Bool(item == Some(menu))
                        }
                        _ => InferenceValue::Unknown,
                    };
                }
                self.value_generic_switch(key, node, kind)
            }
            NodeKind::FloatMath => {
                if node.math_operation != NODE_MATH_MULTIPLY {
                    return InferenceValue::Unknown;
                }
                let a = self.input_value(key, 0).as_float();
                let b = self.input_value(key, 1).as_float();
                if a == Some(0.0) || b == Some(0.0) {
                    return InferenceValue::Float(0.0);
                }
                match (a, b) {
                    (Some(a), Some(b)) => InferenceValue::Float(a * b),
                    _ => InferenceValue::Unknown,
                }
            }
            NodeKind::VectorMath => match node.math_operation {
                NODE_VECTOR_MATH_MULTIPLY => {
                    let a = self.input_value(key, 0).as_vector();
                    let b = self.input_value(key, 1).as_vector();
                    if a == Some([0.0; 3]) || b == Some([0.0; 3]) {
                        return InferenceValue::Vector([0.0; 3]);
                    }
                    match (a, b) {
                        (Some(a), Some(b)) => InferenceValue::Vector(
                            [a[0] * b[0], a[1] * b[1], a[2] * b[2]]),
                        _ => InferenceValue::Unknown,
                    }
                }
                NODE_VECTOR_MATH_SCALE => {
                    let a = self.input_value(key, 0).as_vector();
                    let scale = self.input_value(key, 3).as_float();
                    if a == Some([0.0; 3]) || scale == Some(0.0) {
                        return InferenceValue::Vector([0.0; 3]);
                    }
                    match (a, scale) {
                        (Some(a), Some(s)) => InferenceValue::Vector(
                            [a[0] * s, a[1] * s, a[2] * s]),
                        _ => InferenceValue::Unknown,
                    }
                }
                _ => InferenceValue::Unknown,
            },
            NodeKind::IntegerMath => {
                if node.math_operation != NODE_INTEGER_MATH_MULTIPLY {
                    return InferenceValue::Unknown;
                }
                let a = self.input_value(key, 0).as_int();
                let b = self.input_value(key, 1).as_int();
                if a == Some(0) || b == Some(0) {
                    return InferenceValue::Int(0);
                }
                match (a, b) {
                    (Some(a), Some(b)) => InferenceValue::Int(a * b),
                    _ => InferenceValue::Unknown,
                }
            }
            NodeKind::BooleanMath => {
                let a = self.input_value(key, 0).as_bool();
                let b = self.input_value(key, 1).as_bool();
                let result = match node.math_operation {
                    boolean_math::AND => {
                        if a == Some(false) || b == Some(false) { Some(false) }
                        else { a.zip(b).map(|(a, b)| a && b) }
                    }
                    boolean_math::OR => {
                        if a == Some(true) || b == Some(true) { Some(true) }
                        else { a.zip(b).map(|(a, b)| a || b) }
                    }
                    boolean_math::NAND => {
                        if a == Some(false) || b == Some(false) { Some(true) }
                        else { a.zip(b).map(|(a, b)| !(a && b)) }
                    }
                    boolean_math::NOR => {
                        if a == Some(true) || b == Some(true) { Some(false) }
                        else { a.zip(b).map(|(a, b)| !(a || b)) }
                    }
                    boolean_math::IMPLY => {
                        if a == Some(false) || b == Some(true) { Some(true) }
                        else { a.zip(b).map(|(a, b)| !a || b) }
                    }
                    boolean_math::NIMPLY => {
                        if a == Some(false) || b == Some(true) { Some(false) }
                        else { a.zip(b).map(|(a, b)| a && !b) }
                    }
                    _ => None,
                };
                result.map(InferenceValue::Bool).unwrap_or(InferenceValue::Unknown)
            }
            NodeKind::Warning => self.input_value(key, 0),
            NodeKind::EnableOutput => {
                // Inputs: [enable, value]; disabled yields the type default.
                let keep = self.input_value(key, 0);
                match keep.as_bool() {
                    None => InferenceValue::Unknown,
                    Some(false) => node.outputs[key.index].default.clone()
                        .unwrap_or(InferenceValue::Unknown),
                    Some(true) => self.input_value(key, 1),
                }
            }
            _ => InferenceValue::Unknown,
        }
    }
    fn value_generic_switch(&mut self, key: &SocketKey, node: &NodeRecord,
                            kind: SwitchKind) -> InferenceValue {
        let Some(condition_i) = node.inputs.iter().position(|s| s.available)
            else { return InferenceValue::Unknown };
        let condition = self.input_value(key, condition_i);
        if condition.is_unknown() { return InferenceValue::Unknown; }
        let mut selected_inputs = Vec::new();
        for (i, input) in node.inputs.iter().enumerate() {
            if !input.available || input.is_virtual() || i == condition_i {
                continue;
            }
            if selected(kind, node, i, &condition) {
                selected_inputs.push(i);
            }
        }
        if selected_inputs.len() != 1 {
            // Zero or several (mix nodes) cannot be resolved statically here;
            // upstream falls back to multi-function evaluation when present.
            return InferenceValue::Unknown;
        }
        self.input_value(key, selected_inputs[0])
    }
}

/// RNA path pattern for animated node inputs:
/// `nodes["<name>"].inputs[<index>].default_value`.
pub fn parse_animated_input_path(path: &str) -> Option<(String, usize)> {
    let rest = path.strip_prefix("nodes[\"")?;
    let (name, rest) = rest.split_once("\"]")?;
    let rest = rest.strip_prefix(".inputs[")?;
    let (index, rest) = rest.split_once(']')?;
    if rest != ".default_value" { return None; }
    Some((name.to_string(), index.parse().ok()?))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueInferenceContext {
    GeometryNodesModifier, GeometryNodesOperator,
    CompositorStripModifier, CompositorStripEffect, CompositorSceneEffect,
}
impl ValueInferenceContext {
    pub fn uses_geometry_nodes_fn(self) -> bool {
        matches!(self, ValueInferenceContext::GeometryNodesModifier
                       | ValueInferenceContext::GeometryNodesOperator)
    }
}
/// Interface input values from modifier properties; unknown by default,
/// filled per socket by the caller's RNA getter when one exists.
pub fn get_input_inference_values<F: FnMut(usize, &InterfaceSocket)
        -> Option<InferenceValue>>(
    tree: &TreeRecord, mut getter: F) -> Vec<InferenceValue> {
    tree.interface_inputs.iter().enumerate().map(|(i, socket)| {
        getter(i, socket).unwrap_or(InferenceValue::Unknown)
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn math_partial_eval() {
        let mut math = NodeRecord::new("Math", NodeKind::FloatMath);
        math.math_operation = NODE_MATH_MULTIPLY;
        let mut a = SocketRecord::new("Value", SOCK_FLOAT);
        a.default = Some(InferenceValue::Float(0.0));
        let b = SocketRecord::new("Value_001", SOCK_FLOAT); // unknown
        math.inputs = vec![a, b];
        math.outputs = vec![SocketRecord::new("Value", SOCK_FLOAT)];
        let mut trees = HashMap::new();
        trees.insert(1, TreeRecord { nodes: vec![math], ..TreeRecord::default() });
        let mut inferencer = SocketValueInferencer::new(&trees, 1);
        assert_eq!(inferencer.get_socket_value(&SocketKey::top(1, 0, 0, false)),
                   InferenceValue::Float(0.0));
    }
    #[test] fn animated_path() {
        assert_eq!(parse_animated_input_path(
            "nodes[\"Math\"].inputs[2].default_value"),
            Some(("Math".to_string(), 2)));
        assert_eq!(parse_animated_input_path("nodes[\"Math\"].mute"), None);
    }
    #[test] fn switch_selection() {
        assert!(is_socket_selected_switch(2, &InferenceValue::Bool(true)));
        assert!(!is_socket_selected_switch(1, &InferenceValue::Bool(true)));
        assert!(is_socket_selected_index_switch(3, &InferenceValue::Int(2)));
    }
}
