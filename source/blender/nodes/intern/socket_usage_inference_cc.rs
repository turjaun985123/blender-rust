//! Rust port of `source/blender/nodes/intern/socket_usage_inference.cc`: which sockets are used / visible / disabled.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/socket_usage_inference.cc";
pub const ORIGINAL_LINES: u32 = 1171;
pub const STATUS: &str = "written-partial: task-stack evaluation replaced by memoized recursion over stand-in trees; socket value inference supplied by caller map; declaration usage callbacks represented by caller closure";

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketUsage { pub is_used: bool, pub is_visible: bool }
impl Default for SocketUsage {
    fn default() -> Self { Self { is_used: true, is_visible: true } }
}

/// Whether a switch-like node's input socket is the selected one. Unknown
/// conditions select everything.
pub fn is_socket_selected(kind: SwitchKind, node: &NodeRecord, socket_index: usize,
                          socket_name: &str, socket_identifier: &str,
                          condition: &InferenceValue) -> bool {
    if !condition.is_primitive() { return true; }
    match kind {
        SwitchKind::Switch => {
            let selected = if condition.as_bool().unwrap_or(false) { 2 } else { 1 };
            socket_index == selected
        }
        SwitchKind::IndexSwitch => {
            socket_index as i32 == condition.as_int().unwrap_or(0) + 1
        }
        SwitchKind::MenuSwitch => {
            let menu_value = condition.as_int().unwrap_or(0);
            node.menu_item_ids.get(socket_index.wrapping_sub(1))
                .map(|id| *id == menu_value).unwrap_or(false)
        }
        SwitchKind::Mix => {
            if node.mix_data_type == SOCK_RGBA && !node.mix_blend_is_ramp {
                return true;
            }
            let (only_a, only_b) = if node.mix_data_type == SOCK_VECTOR
                && node.mix_non_uniform {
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
        SwitchKind::MixShader => {
            let f = condition.as_float().unwrap_or(0.0);
            if f == 0.0 && socket_identifier == "Shader_001" { return false; }
            if f == 1.0 && socket_identifier == "Shader" { return false; }
            true
        }
    }
}

pub struct SocketUsageInferencer<'a> {
    pub trees: &'a HashMap<u64, TreeRecord>,
    pub root_tree: u64,
    /// Socket values from value inference (unknown when absent).
    pub values: &'a HashMap<SocketKey, InferenceValue>,
    pub ignore_top_level_node_muting: bool,
    usages: HashMap<SocketKey, bool>,
    disabled: HashMap<SocketKey, bool>,
    visiting: HashSet<SocketKey>,
}
impl<'a> SocketUsageInferencer<'a> {
    pub fn new(trees: &'a HashMap<u64, TreeRecord>, root_tree: u64,
               values: &'a HashMap<SocketKey, InferenceValue>,
               ignore_top_level_node_muting: bool) -> Self {
        Self { trees, root_tree, values, ignore_top_level_node_muting,
               usages: HashMap::new(), disabled: HashMap::new(),
               visiting: HashSet::new() }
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
    pub fn get_socket_value(&self, key: &SocketKey) -> InferenceValue {
        self.values.get(key).cloned().unwrap_or(InferenceValue::Unknown)
    }
    pub fn mark_top_level_node_outputs_as_used(&mut self) {
        let Some(tree) = self.tree(self.root_tree).cloned() else { return };
        for (node_i, node) in tree.nodes.iter().enumerate() {
            if node.kind == NodeKind::GroupInput { continue; }
            for out_i in 0..node.outputs.len() {
                self.usages.insert(
                    SocketKey::top(self.root_tree, node_i, out_i, false), true);
            }
        }
    }
    pub fn is_group_input_used(&mut self, input_i: usize) -> bool {
        let Some(tree) = self.tree(self.root_tree).cloned() else { return false };
        for node_i in tree.group_input_nodes() {
            let key = SocketKey::top(self.root_tree, node_i, input_i, false);
            let linked = self.socket(&key).map(|s| s.is_directly_linked())
                .unwrap_or(false);
            if linked && self.is_socket_used(&key) { return true; }
        }
        false
    }
    pub fn is_socket_used(&mut self, key: &SocketKey) -> bool {
        if let Some(used) = self.usages.get(key) { return *used; }
        if !key.is_input {
            let linked = self.socket(key).map(|s| s.is_directly_linked())
                .unwrap_or(false);
            if !linked { return false; }
        }
        if self.tree(key.tree).map(|t| t.has_link_cycle).unwrap_or(false) {
            return false;
        }
        if !self.visiting.insert(key.clone()) { return false; }
        let result = self.usage_task(key);
        self.visiting.remove(key);
        self.usages.insert(key.clone(), result);
        result
    }
    fn usage_task(&mut self, key: &SocketKey) -> bool {
        let Some(socket) = self.socket(key).cloned() else { return false };
        if !socket.available { return false; }
        let Some(node) = self.node(key).cloned() else { return false };
        if node.kind == NodeKind::Undefined { return false; }
        if key.is_input { self.usage_input(key, &node, &socket) }
        else { self.usage_output(key, &socket) }
    }
    fn with_dependents(&mut self, dependents: Vec<SocketKey>,
                       condition_inputs: Vec<SocketKey>) -> bool {
        let mut any_used = false;
        for dep in dependents {
            if !dep.is_input {
                let linked = self.socket(&dep)
                    .map(|s| s.is_directly_linked()).unwrap_or(false);
                if !linked && !self.usages.contains_key(&dep) { continue; }
            }
            if self.is_socket_used(&dep) { any_used = true; break; }
        }
        if !any_used { return false; }
        for cond in condition_inputs {
            if let Some(false) = self.get_socket_value(&cond).as_bool() {
                return false;
            }
        }
        true
    }
    fn output_keys(&self, key: &SocketKey, node: &NodeRecord) -> Vec<SocketKey> {
        (0..node.outputs.len()).map(|i| SocketKey {
            index: i, is_input: false, ..key.clone() }).collect()
    }
    fn usage_output(&mut self, key: &SocketKey, socket: &SocketRecord) -> bool {
        let dependents: Vec<SocketKey> = socket.targets.iter()
            .filter(|(_, _, used)| *used)
            .map(|(node, index, _)| SocketKey {
                node: *node, index: *index, is_input: true, ..key.clone() })
            .collect();
        self.with_dependents(dependents, vec![])
    }
    fn usage_input(&mut self, key: &SocketKey, node: &NodeRecord,
                   socket: &SocketRecord) -> bool {
        if node.muted && !(self.ignore_top_level_node_muting
                           && key.context.is_empty()) {
            let dependents: Vec<SocketKey> = node.internal_links.iter()
                .filter(|(input, _)| *input == key.index)
                .map(|(_, output)| SocketKey {
                    index: *output, is_input: false, ..key.clone() }).collect();
            return self.with_dependents(dependents, vec![]);
        }
        match node.kind {
            NodeKind::Group | NodeKind::CustomGroup => {
                let Some(group_id) = node.group_tree else { return false };
                if node.group_missing { return false; }
                let Some(group) = self.tree(group_id).cloned() else { return false };
                if group.has_link_cycle { return false; }
                let mut context = key.context.clone();
                context.push((key.tree, key.node));
                let dependents: Vec<SocketKey> = group.group_input_nodes()
                    .into_iter().filter(|node_i| {
                        group.nodes[*node_i].outputs.get(key.index)
                            .map(|s| s.is_directly_linked()).unwrap_or(false)
                    }).map(|node_i| SocketKey { tree: group_id, node: node_i,
                        index: key.index, is_input: false,
                        context: context.clone() }).collect();
                self.with_dependents(dependents, vec![])
            }
            NodeKind::GroupOutput => {
                if key.context.is_empty() { return true; }
                let (parent_tree, group_node) = *key.context.last().unwrap();
                let dependent = SocketKey { tree: parent_tree, node: group_node,
                    index: key.index, is_input: false,
                    context: key.context[..key.context.len() - 1].to_vec() };
                self.with_dependents(vec![dependent], vec![])
            }
            NodeKind::Switch(kind) => {
                if kind == SwitchKind::MenuSwitch && key.index == 0 {
                    return self.usage_fallback(key, node, socket);
                }
                self.usage_generic_switch(key, node, socket, kind)
            }
            NodeKind::SimulationInput | NodeKind::RepeatInput => {
                let Some(paired) = node.paired_node else { return false };
                let mut dependents = self.output_keys(key, node);
                if let Some(paired_node) = self.tree(key.tree)
                    .and_then(|t| t.nodes.get(paired)).cloned() {
                    dependents.extend((0..paired_node.outputs.len()).map(|i| {
                        SocketKey { node: paired, index: i, is_input: false,
                                    ..key.clone() } }));
                }
                self.with_dependents(dependents, vec![])
            }
            NodeKind::ForeachInput => {
                let Some(paired) = node.paired_node else { return false };
                if socket.identifier.starts_with("Input_") {
                    match node.outputs.iter()
                        .position(|s| s.identifier == socket.identifier) {
                        Some(i) => self.with_dependents(vec![SocketKey {
                            index: i, is_input: false, ..key.clone() }], vec![]),
                        None => false,
                    }
                } else {
                    let mut dependents = self.output_keys(key, node);
                    if let Some(paired_node) = self.tree(key.tree)
                        .and_then(|t| t.nodes.get(paired)).cloned() {
                        dependents.extend((0..paired_node.outputs.len()).map(|i| {
                            SocketKey { node: paired, index: i, is_input: false,
                                        ..key.clone() } }));
                    }
                    self.with_dependents(dependents, vec![])
                }
            }
            NodeKind::ForeachOutput => {
                match node.outputs.iter()
                    .position(|s| s.identifier == socket.identifier) {
                    Some(i) => self.with_dependents(vec![SocketKey {
                        index: i, is_input: false, ..key.clone() }], vec![]),
                    None => false,
                }
            }
            NodeKind::CaptureAttribute => {
                self.with_dependents(vec![SocketKey {
                    is_input: false, ..key.clone() }], vec![])
            }
            NodeKind::Warning => self.usage_warning(key, node),
            NodeKind::OutputNode => true,
            NodeKind::EnableOutput => {
                let output = SocketKey { index: 0, is_input: false, ..key.clone() };
                if key.index == 0 {
                    self.with_dependents(vec![output], vec![])
                } else {
                    let enable = SocketKey { index: 0, ..key.clone() };
                    self.with_dependents(vec![output], vec![enable])
                }
            }
            _ => self.usage_fallback(key, node, socket),
        }
    }
    fn usage_generic_switch(&mut self, key: &SocketKey, node: &NodeRecord,
                            socket: &SocketRecord, kind: SwitchKind) -> bool {
        if socket.is_virtual() { return false; }
        let Some(output_i) = node.outputs.iter().position(|s| s.available)
            else { return false };
        let output_key = SocketKey { index: output_i, is_input: false, ..key.clone() };
        if !self.is_socket_used(&output_key) { return false; }
        let Some(condition_i) = node.inputs.iter().position(|s| s.available)
            else { return false };
        if key.index == condition_i { return true; }
        let condition_key = SocketKey { index: condition_i, ..key.clone() };
        let condition = self.get_socket_value(&condition_key);
        if condition.is_unknown() { return true; }
        is_socket_selected(kind, node, key.index, &socket.name,
                           &socket.identifier, &condition)
    }
    fn usage_warning(&mut self, key: &SocketKey, node: &NodeRecord) -> bool {
        let show_in = SocketKey { index: 0, ..key.clone() };
        let show_out = SocketKey { index: 0, is_input: false, ..key.clone() };
        let output_linked = node.outputs.first()
            .map(|s| s.is_directly_linked()).unwrap_or(false);
        if output_linked {
            return if key.index == 0 {
                self.with_dependents(vec![show_out], vec![])
            } else {
                self.with_dependents(vec![show_out], vec![show_in])
            };
        }
        if key.context.is_empty() {
            return if key.index == 0 { true } else {
                self.get_socket_value(&show_in).as_bool().unwrap_or(true)
            };
        }
        // In a group: used when any group output (except the last, virtual
        // one) is used. Zone contexts are encoded with node == usize::MAX.
        if key.context.last().map(|(_, n)| *n == usize::MAX).unwrap_or(false) {
            return false;
        }
        let Some(output_node_i) = self.tree(key.tree)
            .and_then(|t| t.group_output_node()) else { return false };
        let Some(output_node) = self.tree(key.tree)
            .and_then(|t| t.nodes.get(output_node_i)).cloned() else { return false };
        let count = output_node.inputs.len().saturating_sub(1);
        let dependents: Vec<SocketKey> = (0..count).map(|i| SocketKey {
            node: output_node_i, index: i, is_input: true, ..key.clone() }).collect();
        if key.index == 0 {
            self.with_dependents(dependents, vec![])
        } else {
            self.with_dependents(dependents, vec![show_in])
        }
    }
    fn usage_fallback(&mut self, key: &SocketKey, node: &NodeRecord,
                      socket: &SocketRecord) -> bool {
        if !socket.has_declaration { return true; }
        // Declaration usage callbacks are caller-supplied in this port; with
        // none registered the fallback is "any output used".
        let dependents = self.output_keys(key, node);
        self.with_dependents(dependents, vec![])
    }

    pub fn is_disabled_group_output(&mut self, output_i: usize) -> bool {
        let Some(output_node) = self.tree(self.root_tree)
            .and_then(|t| t.group_output_node()) else { return true };
        let key = SocketKey::top(self.root_tree, output_node, output_i, true);
        self.is_disabled_output(&key)
    }
    pub fn is_disabled_output(&mut self, key: &SocketKey) -> bool {
        if let Some(disabled) = self.disabled.get(key) { return *disabled; }
        if self.tree(key.tree).map(|t| t.has_link_cycle).unwrap_or(false) {
            return true;
        }
        if !self.visiting.insert(key.clone()) { return true; }
        let result = self.disabled_task(key);
        self.visiting.remove(key);
        self.disabled.insert(key.clone(), result);
        result
    }
    fn disabled_task(&mut self, key: &SocketKey) -> bool {
        let Some(socket) = self.socket(key).cloned() else { return true };
        if !socket.available { return true; }
        let Some(node) = self.node(key).cloned() else { return true };
        if node.kind == NodeKind::Undefined { return true; }
        if key.is_input {
            if socket.links.len() != 1 || !socket.links[0].is_used {
                return false;
            }
            let link = socket.links[0];
            let origin = SocketKey { node: link.from_node, index: link.from_output,
                                     is_input: false, ..key.clone() };
            return self.is_disabled_output(&origin);
        }
        if node.muted && !(self.ignore_top_level_node_muting
                           && key.context.is_empty()) {
            for (input, output) in &node.internal_links {
                if *output == key.index {
                    let origin = SocketKey { index: *input, is_input: true,
                                             ..key.clone() };
                    return self.is_disabled_output(&origin);
                }
            }
            return false;
        }
        match node.kind {
            NodeKind::Group | NodeKind::CustomGroup => {
                let Some(group_id) = node.group_tree else { return false };
                if node.group_missing { return false; }
                let Some(group) = self.tree(group_id).cloned() else { return false };
                if group.has_link_cycle { return false; }
                let Some(output_node) = group.group_output_node() else { return false };
                let mut context = key.context.clone();
                context.push((key.tree, key.node));
                let origin = SocketKey { tree: group_id, node: output_node,
                    index: key.index, is_input: true, context };
                self.is_disabled_output(&origin)
            }
            NodeKind::Reroute => {
                let origin = SocketKey { index: 0, is_input: true, ..key.clone() };
                self.is_disabled_output(&origin)
            }
            NodeKind::Switch(kind) => {
                if kind == SwitchKind::MenuSwitch && key.index >= 1 {
                    return false;
                }
                if socket.is_virtual() { return false; }
                let Some(condition_i) = node.inputs.iter().position(|s| s.available)
                    else { return false };
                let condition_key = SocketKey { index: condition_i, is_input: true,
                                                ..key.clone() };
                let condition = self.get_socket_value(&condition_key);
                if condition.is_unknown() { return false; }
                for (i, input) in node.inputs.iter().enumerate() {
                    if !input.available || input.is_virtual() || i == condition_i {
                        continue;
                    }
                    if is_socket_selected(kind, &node, i, &input.name,
                                          &input.identifier, &condition) {
                        let origin = SocketKey { index: i, is_input: true,
                                                 ..key.clone() };
                        return self.is_disabled_output(&origin);
                    }
                }
                false
            }
            NodeKind::EnableOutput => {
                let enable = SocketKey { index: 0, is_input: true, ..key.clone() };
                !self.get_socket_value(&enable).as_bool().unwrap_or(true)
            }
            _ => false,
        }
    }
}

pub fn input_may_affect_visibility_interface(socket: &InterfaceSocket) -> bool {
    socket.socket_type_name == "NodeSocketMenu"
}
pub fn input_may_affect_visibility(socket: &SocketRecord) -> bool {
    socket.socket_type == SOCK_MENU
}

/// Infer usage/visibility for every socket of the root tree. Three passes:
/// actual values, all-unknown, and only visibility controllers known. An
/// unused input is hidden only when its usage depends on a controller.
pub fn infer_all_sockets_usage(
    trees: &HashMap<u64, TreeRecord>, root_tree: u64,
    actual_values: &HashMap<SocketKey, InferenceValue>,
    all_unknown_values: &HashMap<SocketKey, InferenceValue>,
    only_controllers_values: &HashMap<SocketKey, InferenceValue>,
) -> HashMap<SocketKey, SocketUsage> {
    let mut result: HashMap<SocketKey, SocketUsage> = HashMap::new();
    let Some(tree) = trees.get(&root_tree).cloned() else { return result };
    if tree.has_link_cycle { return result; }
    let mut actual = SocketUsageInferencer::new(trees, root_tree, actual_values, true);
    actual.mark_top_level_node_outputs_as_used();
    let mut all_unknown = SocketUsageInferencer::new(
        trees, root_tree, all_unknown_values, true);
    all_unknown.mark_top_level_node_outputs_as_used();
    let mut only_controllers = SocketUsageInferencer::new(
        trees, root_tree, only_controllers_values, true);
    only_controllers.mark_top_level_node_outputs_as_used();
    for (node_i, node) in tree.nodes.iter().enumerate() {
        for (i, _) in node.inputs.iter().enumerate() {
            let key = SocketKey::top(root_tree, node_i, i, true);
            let mut usage = SocketUsage::default();
            usage.is_used = actual.is_socket_used(&key);
            if !usage.is_used
                && !only_controllers.is_socket_used(&key)
                && all_unknown.is_socket_used(&key) {
                usage.is_visible = false;
            }
            result.insert(key, usage);
        }
        if node.kind == NodeKind::GroupInput { continue; }
        for i in 0..node.outputs.len() {
            let key = SocketKey::top(root_tree, node_i, i, false);
            let mut usage = SocketUsage { is_used: true, is_visible: true };
            if only_controllers.is_disabled_output(&key) {
                usage.is_visible = false;
            }
            result.insert(key, usage);
        }
    }
    result
}

/// Group interface usage with the same visibility rule; outputs default to
/// used+visible and are cleared when disabled under controller-only values.
pub fn infer_group_interface_usage(
    trees: &HashMap<u64, TreeRecord>, group_tree: u64,
    actual_values: &HashMap<SocketKey, InferenceValue>,
    all_unknown_values: &HashMap<SocketKey, InferenceValue>,
    only_controllers_values: &HashMap<SocketKey, InferenceValue>,
    want_outputs: bool,
) -> (Vec<SocketUsage>, Option<Vec<SocketUsage>>) {
    let Some(group) = trees.get(&group_tree).cloned() else {
        return (Vec::new(), None);
    };
    let mut inputs = vec![SocketUsage { is_used: false, is_visible: true };
        group.interface_inputs.len()];
    let mut outputs = want_outputs.then(||
        vec![SocketUsage { is_used: true, is_visible: true };
             group.interface_outputs.len()]);
    let mut actual = SocketUsageInferencer::new(trees, group_tree, actual_values, false);
    for i in 0..inputs.len() {
        if actual.is_group_input_used(i) { inputs[i].is_used = true; }
    }
    let controller_exists = group.interface_inputs.iter()
        .any(input_may_affect_visibility_interface);
    if !controller_exists { return (inputs, outputs); }
    let mut all_unknown = SocketUsageInferencer::new(
        trees, group_tree, all_unknown_values, false);
    let mut only_controllers = SocketUsageInferencer::new(
        trees, group_tree, only_controllers_values, false);
    for i in 0..inputs.len() {
        if inputs[i].is_used { continue; }
        if only_controllers.is_group_input_used(i) { continue; }
        if !all_unknown.is_group_input_used(i) { continue; }
        inputs[i].is_visible = false;
    }
    if let Some(outputs) = &mut outputs {
        for i in 0..outputs.len() {
            if only_controllers.is_disabled_group_output(i) {
                outputs[i] = SocketUsage { is_used: false, is_visible: false };
            }
        }
    }
    (inputs, outputs)
}

/// Parameters handed to declaration usage-inference callbacks.
pub struct SocketUsageParams<'a> {
    pub inferencer: &'a mut SocketUsageInferencer<'a>,
    pub node_key: SocketKey,
    pub node: NodeRecord,
}
impl<'a> SocketUsageParams<'a> {
    pub fn get_input(&self, identifier: &str) -> InferenceValue {
        match self.node.inputs.iter().position(|s| s.identifier == identifier) {
            Some(i) => self.inferencer.get_socket_value(&SocketKey {
                index: i, is_input: true, ..self.node_key.clone() }),
            None => InferenceValue::Unknown,
        }
    }
    pub fn menu_input_may_be(&self, identifier: &str, enum_value: i32) -> bool {
        match self.get_input(identifier) {
            InferenceValue::Menu(v) => v == enum_value,
            InferenceValue::Int(v) => v == enum_value,
            _ => true,
        }
    }
    pub fn bool_input_may_be(&self, identifier: &str, bool_value: bool) -> bool {
        match self.get_input(identifier).as_bool() {
            Some(v) => v == bool_value,
            None => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tree_with_switch(condition: Option<bool>) -> (HashMap<u64, TreeRecord>,
            HashMap<SocketKey, InferenceValue>) {
        let mut switch = NodeRecord::new("Switch", NodeKind::Switch(SwitchKind::Switch));
        switch.inputs = vec![SocketRecord::new("Switch", SOCK_BOOLEAN),
                             SocketRecord::new("False", SOCK_FLOAT),
                             SocketRecord::new("True", SOCK_FLOAT)];
        let mut out = SocketRecord::new("Output", SOCK_FLOAT);
        out.targets = vec![(1, 0, true)];
        switch.outputs = vec![out];
        let mut output = NodeRecord::new("Group Output", NodeKind::GroupOutput);
        output.inputs = vec![SocketRecord::new("Value", SOCK_FLOAT)];
        let mut trees = HashMap::new();
        trees.insert(1, TreeRecord { nodes: vec![switch, output],
            has_link_cycle: false, interface_inputs: vec![],
            interface_outputs: vec![] });
        let mut values = HashMap::new();
        if let Some(c) = condition {
            values.insert(SocketKey::top(1, 0, 0, true), InferenceValue::Bool(c));
        }
        (trees, values)
    }
    #[test] fn switch_usage() {
        let (trees, values) = tree_with_switch(Some(true));
        let mut inferencer = SocketUsageInferencer::new(&trees, 1, &values, false);
        assert!(inferencer.is_socket_used(&SocketKey::top(1, 0, 0, true)));
        assert!(!inferencer.is_socket_used(&SocketKey::top(1, 0, 1, true)));
        assert!(inferencer.is_socket_used(&SocketKey::top(1, 0, 2, true)));
        let (trees, values) = tree_with_switch(None);
        let mut inferencer = SocketUsageInferencer::new(&trees, 1, &values, false);
        assert!(inferencer.is_socket_used(&SocketKey::top(1, 0, 1, true)));
    }
}
