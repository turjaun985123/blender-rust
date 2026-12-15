// Rust port of `source/blender/nodes/intern/trace_values.cc`: tracing values through groups, bundles, closures and zones.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/trace_values.cc";
pub const ORIGINAL_LINES: u32 = 806;
pub const STATUS: &str = "written-partial: compute-context and zone traversal represented by context labels; closure evaluation contexts approximated";

use std::collections::{HashMap, HashSet};

pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_INT: i32 = 6;
pub const SOCK_BUNDLE: i32 = 17;
pub const SOCK_CLOSURE: i32 = 18;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SocketKey {
    pub tree: u64, pub node: usize, pub index: usize, pub is_input: bool,
    pub context: Vec<String>,
}
impl SocketKey {
    pub fn top(tree: u64, node: usize, index: usize, is_input: bool) -> Self {
        Self { tree, node, index, is_input, context: Vec::new() }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkRecord { pub from_node: usize, pub from_output: usize, pub is_used: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct SocketRecord {
    pub identifier: String,
    pub socket_type: i32,
    pub links: Vec<LinkRecord>,
    pub targets: Vec<(usize, usize, bool)>,
    /// Closure declaration: built-in signature present / creates signature.
    pub closure_builtin_signature: bool,
    pub closure_creates_signature: bool,
    pub bundle_pass_through_input: Option<usize>,
}
impl SocketRecord {
    pub fn new(identifier: &str, socket_type: i32) -> Self {
        Self { identifier: identifier.to_string(), socket_type, links: Vec::new(),
               targets: Vec::new(), closure_builtin_signature: false,
               closure_creates_signature: false, bundle_pass_through_input: None }
    }
    pub fn is_logically_linked(&self) -> bool { !self.links.is_empty() }
}
#[derive(Clone, Debug, PartialEq)]
pub struct NodeRecord {
    pub idname: String,
    pub name: String,
    pub muted: bool,
    pub inputs: Vec<SocketRecord>,
    pub outputs: Vec<SocketRecord>,
    pub group_tree: Option<u64>,
    pub internal_links: Vec<(usize, usize)>,
    /// Bundle/closure item names for combine/separate/evaluate/closure nodes.
    pub items: Vec<String>,
    pub input_items: Vec<SignatureItem>,
    pub output_items: Vec<SignatureItem>,
    pub paired_node: Option<usize>,
    pub closure_define_signature: bool,
    pub menu_data_type: i32,
}
impl NodeRecord {
    pub fn new(idname: &str) -> Self {
        Self { idname: idname.to_string(), name: idname.to_string(), muted: false,
               inputs: Vec::new(), outputs: Vec::new(), group_tree: None,
               internal_links: Vec::new(), items: Vec::new(),
               input_items: Vec::new(), output_items: Vec::new(),
               paired_node: None, closure_define_signature: false,
               menu_data_type: SOCK_FLOAT }
    }
    pub fn is_type(&self, idname: &str) -> bool { self.idname == idname }
    pub fn is_reroute(&self) -> bool { self.is_type("NodeReroute") }
    pub fn is_group(&self) -> bool {
        matches!(self.idname.as_str(), "NodeGroup" | "NodeCustomGroup")
    }
    pub fn is_group_input(&self) -> bool { self.is_type("NodeGroupInput") }
    pub fn is_group_output(&self) -> bool { self.is_type("NodeGroupOutput") }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeRecord {
    pub nodes: Vec<NodeRecord>,
    /// Link type validation (from, to) -> allowed; empty means all allowed.
    pub invalid_link_types: Vec<(i32, i32)>,
}
impl TreeRecord {
    pub fn group_input_nodes(&self) -> Vec<usize> {
        self.nodes.iter().enumerate().filter(|(_, n)| n.is_group_input())
            .map(|(i, _)| i).collect()
    }
    pub fn group_output_node(&self) -> Option<usize> {
        self.nodes.iter().position(|n| n.is_group_output())
    }
    pub fn validate_link(&self, from_type: i32, to_type: i32) -> bool {
        !self.invalid_link_types.contains(&(from_type, to_type))
    }
}
pub type Trees = HashMap<u64, TreeRecord>;
fn node_of<'a>(trees: &'a Trees, key: &SocketKey) -> Option<&'a NodeRecord> {
    trees.get(&key.tree)?.nodes.get(key.node)
}
fn socket_of<'a>(trees: &'a Trees, key: &SocketKey) -> Option<&'a SocketRecord> {
    let node = node_of(trees, key)?;
    if key.is_input { node.inputs.get(key.index) } else { node.outputs.get(key.index) }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignatureItem {
    pub key: String,
    pub socket_type: i32,
    pub structure_type: i32,
}
impl SignatureItem {
    pub fn new(key: &str, socket_type: i32) -> Self {
        Self { key: key.to_string(), socket_type, structure_type: 0 }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BundleSignature { pub items: Vec<SignatureItem> }
impl BundleSignature {
    pub fn set_auto_structure_types(&mut self) {
        for item in &mut self.items { item.structure_type = AUTO_STRUCTURE; }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClosureSignature {
    pub inputs: Vec<SignatureItem>,
    pub outputs: Vec<SignatureItem>,
}
impl ClosureSignature {
    pub fn set_auto_structure_types(&mut self) {
        for item in self.inputs.iter_mut().chain(self.outputs.iter_mut()) {
            item.structure_type = AUTO_STRUCTURE;
        }
    }
}
pub const AUTO_STRUCTURE: i32 = -1;

fn merge_items(lists: &[Vec<SignatureItem>]) -> Option<Vec<SignatureItem>> {
    let mut merged: Vec<SignatureItem> = Vec::new();
    for list in lists {
        for item in list {
            match merged.iter().find(|i| i.key == item.key) {
                Some(existing) if existing.socket_type != item.socket_type =>
                    return None,
                Some(_) => {}
                None => merged.push(item.clone()),
            }
        }
    }
    Some(merged)
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedItem<S> {
    pub signature: S,
    pub is_signature_definition: bool,
    pub socket: SocketKey,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkedBundleSignatures { pub items: Vec<LinkedItem<BundleSignature>> }
impl LinkedBundleSignatures {
    pub fn has_type_definition(&self) -> bool {
        self.items.iter().any(|i| i.is_signature_definition)
    }
    pub fn get_merged_signature(&self) -> Option<BundleSignature> {
        let lists: Vec<Vec<SignatureItem>> = self.items.iter()
            .map(|i| i.signature.items.clone()).collect();
        merge_items(&lists).map(|items| BundleSignature { items })
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkedClosureSignatures { pub items: Vec<LinkedItem<ClosureSignature>> }
impl LinkedClosureSignatures {
    pub fn has_type_definition(&self) -> bool {
        self.items.iter().any(|i| i.is_signature_definition)
    }
    pub fn get_merged_signature(&self) -> Option<ClosureSignature> {
        let inputs: Vec<Vec<SignatureItem>> = self.items.iter()
            .map(|i| i.signature.inputs.clone()).collect();
        let outputs: Vec<Vec<SignatureItem>> = self.items.iter()
            .map(|i| i.signature.outputs.clone()).collect();
        Some(ClosureSignature { inputs: merge_items(&inputs)?,
                                outputs: merge_items(&outputs)? })
    }
}

pub fn target_socket_evaluates_closure(trees: &Trees, key: &SocketKey) -> bool {
    if !key.is_input { return false; }
    let Some(node) = node_of(trees, key) else { return false };
    if key.index == 0 && node.is_type("NodeEvaluateClosure") { return true; }
    socket_of(trees, key).map(|s| s.closure_creates_signature).unwrap_or(false)
}
pub fn is_closure_zone_output_socket(trees: &Trees, key: &SocketKey) -> bool {
    !key.is_input && node_of(trees, key)
        .map(|n| n.is_type("NodeClosureOutput")).unwrap_or(false)
}
pub fn use_link_for_tracing(trees: &Trees, tree_id: u64, from_type: i32,
                            to_type: i32, is_used: bool) -> bool {
    if !is_used { return false; }
    trees.get(&tree_id).map(|t| t.validate_link(from_type, to_type))
        .unwrap_or(true)
}
fn is_closure_socket_with_builtin_signature(trees: &Trees, key: &SocketKey) -> bool {
    socket_of(trees, key).map(|s| s.closure_builtin_signature).unwrap_or(false)
}
pub fn is_closure_input_with_signature(trees: &Trees, key: &SocketKey) -> bool {
    key.is_input && is_closure_socket_with_builtin_signature(trees, key)
}
pub fn is_closure_origin_with_signature(trees: &Trees, key: &SocketKey) -> bool {
    if key.is_input {
        if let Some(socket) = socket_of(trees, key) {
            if socket.is_logically_linked() { return false; }
        }
    }
    is_closure_socket_with_builtin_signature(trees, key)
}

type Predicate<'a> = &'a dyn Fn(&Trees, &SocketKey) -> bool;

/// Forward tracing: from a socket to the target sockets its value can reach,
/// through reroutes, groups, bundles (tracking the bundle key path),
/// closures and zone input/output pairs.
pub fn find_target_sockets(trees: &Trees, start: SocketKey,
                           handle_target: Predicate, find_all: bool)
    -> Vec<SocketKey> {
    let mut stack: Vec<(SocketKey, Vec<String>)> = vec![(start, Vec::new())];
    let mut added: HashSet<SocketKey> = HashSet::new();
    let mut found: Vec<SocketKey> = Vec::new();
    while let Some((key, bundle_path)) = stack.pop() {
        if !added.insert(key.clone()) { continue; }
        let Some(node) = node_of(trees, &key).cloned() else { continue };
        if key.is_input {
            if node.muted {
                for (input, output) in &node.internal_links {
                    if *input == key.index {
                        stack.push((SocketKey { index: *output, is_input: false,
                            ..key.clone() }, bundle_path.clone()));
                    }
                }
                continue;
            }
            if bundle_path.is_empty() && handle_target(trees, &key) {
                if !found.contains(&key) { found.push(key.clone()); }
                if !find_all { break; }
                continue;
            }
            if node.is_reroute() {
                stack.push((SocketKey { index: 0, is_input: false, ..key.clone() },
                            bundle_path));
                continue;
            }
            if node.is_group() {
                if let Some(group_id) = node.group_tree {
                    if let Some(group) = trees.get(&group_id) {
                        let identifier = node.inputs[key.index].identifier.clone();
                        let mut context = key.context.clone();
                        context.push(format!("group:{}:{}", key.tree, key.node));
                        for input_node in group.group_input_nodes() {
                            if let Some(out_i) = group.nodes[input_node].outputs
                                .iter().position(|s| s.identifier == identifier) {
                                if !group.nodes[input_node].outputs[out_i]
                                    .targets.is_empty() {
                                    stack.push((SocketKey { tree: group_id,
                                        node: input_node, index: out_i,
                                        is_input: false, context: context.clone() },
                                        bundle_path.clone()));
                                }
                            }
                        }
                    }
                }
                continue;
            }
            if node.is_group_output() {
                if let Some(frame) = key.context.last() {
                    if let Some((parent_tree, group_node)) = parse_group_frame(frame) {
                        let identifier = node.inputs[key.index].identifier.clone();
                        if let Some(out_i) = trees.get(&parent_tree)
                            .and_then(|t| t.nodes.get(group_node))
                            .and_then(|n| n.outputs.iter()
                                .position(|s| s.identifier == identifier)) {
                            stack.push((SocketKey { tree: parent_tree,
                                node: group_node, index: out_i, is_input: false,
                                context: key.context[..key.context.len() - 1].to_vec() },
                                bundle_path));
                        }
                    }
                }
                continue;
            }
            if node.is_type("NodeCombineBundle") {
                let mut path = bundle_path.clone();
                if let Some(item) = node.items.get(key.index) {
                    path.push(item.clone());
                }
                stack.push((SocketKey { index: 0, is_input: false, ..key.clone() }, path));
                continue;
            }
            if node.is_type("NodeSeparateBundle") {
                if let Some(last) = bundle_path.last() {
                    for (i, item) in node.items.iter().enumerate() {
                        if item == last {
                            stack.push((SocketKey { index: i, is_input: false,
                                ..key.clone() },
                                bundle_path[..bundle_path.len() - 1].to_vec()));
                        }
                    }
                }
                continue;
            }
            if node.is_type("NodeClosureOutput") {
                let Some(item_key) = node.output_items.get(key.index)
                    .map(|i| i.key.clone()) else { continue };
                let closure_out = SocketKey { index: 0, is_input: false, ..key.clone() };
                for target in find_target_sockets(trees, closure_out,
                        &|t, k| target_socket_evaluates_closure(t, k), true) {
                    if let Some(eval_node) = node_of(trees, &target).cloned() {
                        if !eval_node.is_type("NodeEvaluateClosure") { continue; }
                        for (i, item) in eval_node.output_items.iter().enumerate() {
                            if item.key == item_key {
                                stack.push((SocketKey { node: target.node,
                                    index: i, is_input: false, ..target.clone() },
                                    bundle_path.clone()));
                            }
                        }
                    }
                }
                continue;
            }
            if node.is_type("NodeEvaluateClosure") {
                if key.index == 0 { continue; }
                let Some(item_key) = node.input_items.get(key.index - 1)
                    .map(|i| i.key.clone()) else { continue };
                let closure_in = SocketKey { index: 0, ..key.clone() };
                for origin in find_origin_sockets(trees, closure_in,
                        &|t, k| is_closure_zone_output_socket(t, k), true) {
                    if let Some(closure_node) = node_of(trees, &origin).cloned() {
                        if let Some(input_node_i) = closure_node.paired_node {
                            for (i, item) in closure_node.input_items.iter().enumerate() {
                                if item.key == item_key {
                                    let mut context = origin.context.clone();
                                    context.push(format!("closure:{}:{}",
                                        key.tree, key.node));
                                    stack.push((SocketKey { tree: origin.tree,
                                        node: input_node_i, index: i,
                                        is_input: false, context },
                                        bundle_path.clone()));
                                }
                            }
                        }
                    }
                }
                continue;
            }
            if node.is_type("GeometryNodeSimulationInput") {
                stack.push((SocketKey { index: key.index + 1, is_input: false,
                    ..key.clone() }, bundle_path));
                continue;
            }
            if node.is_type("GeometryNodeSimulationOutput") {
                if key.index >= 1 {
                    stack.push((SocketKey { index: key.index - 1, is_input: false,
                        ..key.clone() }, bundle_path));
                }
                continue;
            }
            if node.is_type("GeometryNodeRepeatInput") {
                if key.index >= 1 {
                    stack.push((SocketKey { index: key.index, is_input: false,
                        ..key.clone() }, bundle_path.clone()));
                    if let Some(paired) = node.paired_node {
                        stack.push((SocketKey { node: paired,
                            index: key.index - 1, is_input: false, ..key.clone() },
                            bundle_path));
                    }
                }
                continue;
            }
            if node.is_type("GeometryNodeRepeatOutput") {
                stack.push((SocketKey { index: key.index, is_input: false,
                    ..key.clone() }, bundle_path));
                continue;
            }
            for (i, output) in node.outputs.iter().enumerate() {
                if output.bundle_pass_through_input == Some(key.index) {
                    stack.push((SocketKey { index: i, is_input: false,
                        ..key.clone() }, bundle_path.clone()));
                }
            }
        } else {
            let Some(socket) = socket_of(trees, &key).cloned() else { continue };
            for (to_node, to_index, used) in &socket.targets {
                let to_key = SocketKey { node: *to_node, index: *to_index,
                    is_input: true, ..key.clone() };
                let to_type = socket_of(trees, &to_key)
                    .map(|s| s.socket_type).unwrap_or(0);
                if use_link_for_tracing(trees, key.tree, socket.socket_type,
                                        to_type, *used) {
                    stack.push((to_key, bundle_path.clone()));
                }
            }
        }
    }
    found
}
fn parse_group_frame(frame: &str) -> Option<(u64, usize)> {
    let rest = frame.strip_prefix("group:")?;
    let (tree, node) = rest.split_once(':')?;
    Some((tree.parse().ok()?, node.parse().ok()?))
}

/// Backward tracing: from a socket to the origin sockets its value can come
/// from. Mirror of the forward search.
pub fn find_origin_sockets(trees: &Trees, start: SocketKey,
                           handle_origin: Predicate, find_all: bool)
    -> Vec<SocketKey> {
    let mut stack: Vec<(SocketKey, Vec<String>)> = vec![(start, Vec::new())];
    let mut added: HashSet<SocketKey> = HashSet::new();
    let mut found: Vec<SocketKey> = Vec::new();
    while let Some((key, bundle_path)) = stack.pop() {
        if !added.insert(key.clone()) { continue; }
        let Some(node) = node_of(trees, &key).cloned() else { continue };
        if key.is_input {
            if bundle_path.is_empty() && handle_origin(trees, &key) {
                if !found.contains(&key) { found.push(key.clone()); }
                if !find_all { break; }
                continue;
            }
            let Some(socket) = socket_of(trees, &key).cloned() else { continue };
            for link in &socket.links {
                let from_key = SocketKey { node: link.from_node,
                    index: link.from_output, is_input: false, ..key.clone() };
                let from_type = socket_of(trees, &from_key)
                    .map(|s| s.socket_type).unwrap_or(0);
                if use_link_for_tracing(trees, key.tree, from_type,
                                        socket.socket_type, link.is_used) {
                    stack.push((from_key, bundle_path.clone()));
                }
            }
        } else {
            if node.muted {
                for (input, output) in &node.internal_links {
                    if *output == key.index {
                        stack.push((SocketKey { index: *input, is_input: true,
                            ..key.clone() }, bundle_path.clone()));
                    }
                }
                continue;
            }
            if bundle_path.is_empty() && handle_origin(trees, &key) {
                if !found.contains(&key) { found.push(key.clone()); }
                if !find_all { break; }
                continue;
            }
            if node.is_reroute() {
                stack.push((SocketKey { index: 0, is_input: true, ..key.clone() },
                            bundle_path));
                continue;
            }
            if node.is_group() {
                if let Some(group_id) = node.group_tree {
                    if let Some(group) = trees.get(&group_id) {
                        if let Some(output_node) = group.group_output_node() {
                            let identifier = node.outputs[key.index].identifier.clone();
                            if let Some(in_i) = group.nodes[output_node].inputs
                                .iter().position(|s| s.identifier == identifier) {
                                let mut context = key.context.clone();
                                context.push(format!("group:{}:{}", key.tree, key.node));
                                stack.push((SocketKey { tree: group_id,
                                    node: output_node, index: in_i, is_input: true,
                                    context }, bundle_path));
                            }
                        }
                    }
                }
                continue;
            }
            if node.is_group_input() {
                if let Some(frame) = key.context.last() {
                    if let Some((parent_tree, group_node)) = parse_group_frame(frame) {
                        let identifier = node.outputs[key.index].identifier.clone();
                        if let Some(in_i) = trees.get(&parent_tree)
                            .and_then(|t| t.nodes.get(group_node))
                            .and_then(|n| n.inputs.iter()
                                .position(|s| s.identifier == identifier)) {
                            stack.push((SocketKey { tree: parent_tree,
                                node: group_node, index: in_i, is_input: true,
                                context: key.context[..key.context.len() - 1].to_vec() },
                                bundle_path));
                        }
                    }
                }
                continue;
            }
            if node.is_type("NodeJoinBundle") {
                stack.push((SocketKey { index: 0, is_input: true, ..key.clone() },
                            bundle_path));
                continue;
            }
            if node.is_type("NodeEvaluateClosure") {
                let Some(item_key) = node.output_items.get(key.index)
                    .map(|i| i.key.clone()) else { continue };
                let closure_in = SocketKey { index: 0, is_input: true, ..key.clone() };
                for origin in find_origin_sockets(trees, closure_in,
                        &|t, k| is_closure_zone_output_socket(t, k), true) {
                    if let Some(closure_node) = node_of(trees, &origin).cloned() {
                        for (i, item) in closure_node.output_items.iter().enumerate() {
                            if item.key == item_key {
                                stack.push((SocketKey { tree: origin.tree,
                                    node: origin.node, index: i, is_input: true,
                                    context: origin.context.clone() },
                                    bundle_path.clone()));
                            }
                        }
                    }
                }
                continue;
            }
            if node.is_type("NodeClosureInput") {
                let Some(output_node_i) = node.paired_node else { continue };
                let Some(item_key) = node.input_items.get(key.index)
                    .map(|i| i.key.clone()) else { continue };
                let closure_out = SocketKey { node: output_node_i, index: 0,
                    is_input: false, ..key.clone() };
                for target in find_target_sockets(trees, closure_out,
                        &|t, k| target_socket_evaluates_closure(t, k), true) {
                    if let Some(eval_node) = node_of(trees, &target).cloned() {
                        if !eval_node.is_type("NodeEvaluateClosure") { continue; }
                        for (i, item) in eval_node.input_items.iter().enumerate() {
                            if item.key == item_key {
                                stack.push((SocketKey { node: target.node,
                                    index: i + 1, is_input: true, ..target.clone() },
                                    bundle_path.clone()));
                            }
                        }
                    }
                }
                continue;
            }
            if node.is_type("NodeCombineBundle") {
                if let Some(last) = bundle_path.last() {
                    for (i, item) in node.items.iter().enumerate() {
                        if item == last {
                            stack.push((SocketKey { index: i, is_input: true,
                                ..key.clone() },
                                bundle_path[..bundle_path.len() - 1].to_vec()));
                        }
                    }
                }
                continue;
            }
            if node.is_type("NodeSeparateBundle") {
                let mut path = bundle_path.clone();
                if let Some(item) = node.items.get(key.index) {
                    path.push(item.clone());
                }
                stack.push((SocketKey { index: 0, is_input: true, ..key.clone() }, path));
                continue;
            }
            if node.is_type("GeometryNodeSimulationInput") {
                if key.index >= 1 {
                    stack.push((SocketKey { index: key.index - 1, is_input: true,
                        ..key.clone() }, bundle_path));
                }
                continue;
            }
            if node.is_type("GeometryNodeSimulationOutput") {
                stack.push((SocketKey { index: key.index + 1, is_input: true,
                    ..key.clone() }, bundle_path));
                continue;
            }
            if node.is_type("GeometryNodeRepeatInput") {
                if key.index >= 1 {
                    stack.push((SocketKey { index: key.index, is_input: true,
                        ..key.clone() }, bundle_path));
                }
                continue;
            }
            if node.is_type("GeometryNodeRepeatOutput") {
                stack.push((SocketKey { index: key.index, is_input: true,
                    ..key.clone() }, bundle_path.clone()));
                if let Some(paired) = node.paired_node {
                    stack.push((SocketKey { node: paired, index: key.index + 1,
                        is_input: true, ..key.clone() }, bundle_path));
                }
                continue;
            }
            if let Some(socket) = socket_of(trees, &key) {
                if let Some(input_i) = socket.bundle_pass_through_input {
                    stack.push((SocketKey { index: input_i, is_input: true,
                        ..key.clone() }, bundle_path));
                }
            }
        }
    }
    found
}

/// Context label for evaluating a closure reached from a closure socket.
pub fn compute_context_for_closure_evaluation(trees: &Trees, start: SocketKey)
    -> Option<String> {
    let targets = find_target_sockets(trees, start,
        &|t, k| target_socket_evaluates_closure(t, k), false);
    let target = targets.first()?;
    let node = node_of(trees, target)?;
    if !node.is_type("NodeEvaluateClosure") { return None; }
    Some(format!("closure:{}:{}", target.tree, target.node))
}

fn bundle_signature_of(node: &NodeRecord) -> BundleSignature {
    BundleSignature { items: node.input_items.clone() }
}
fn closure_signature_of(node: &NodeRecord) -> ClosureSignature {
    ClosureSignature { inputs: node.input_items.clone(),
                       outputs: node.output_items.clone() }
}

pub fn gather_linked_target_bundle_signatures(trees: &Trees, start: SocketKey)
    -> LinkedBundleSignatures {
    let targets = find_target_sockets(trees, start, &|t, k| {
        k.is_input && node_of(t, k)
            .map(|n| n.is_type("NodeSeparateBundle")).unwrap_or(false)
    }, true);
    LinkedBundleSignatures { items: targets.into_iter().filter_map(|key| {
        node_of(trees, &key).map(|node| LinkedItem {
            signature: bundle_signature_of(node),
            is_signature_definition: false, socket: key })
    }).collect() }
}
pub fn gather_linked_origin_bundle_signatures(trees: &Trees, start: SocketKey)
    -> LinkedBundleSignatures {
    let mut result = LinkedBundleSignatures::default();
    let origins = find_origin_sockets(trees, start, &|t, k| {
        let Some(node) = node_of(t, k) else { return false };
        (!k.is_input && node.is_type("NodeCombineBundle"))
            || node.is_type("NodeJoinBundle")
    }, true);
    for key in origins {
        let Some(node) = node_of(trees, &key).cloned() else { continue };
        if node.is_type("NodeJoinBundle") {
            // Joined signature: union of all linked bundle signatures.
            let mut joined = BundleSignature::default();
            let mut is_definition = true;
            if let Some(input) = node.inputs.first() {
                for link in &input.links {
                    if !link.is_used { continue; }
                    let sub_start = SocketKey { node: link.from_node,
                        index: link.from_output, is_input: false, ..key.clone() };
                    let sub = gather_linked_origin_bundle_signatures(trees, sub_start);
                    for item in sub.items {
                        if !item.is_signature_definition { is_definition = false; }
                        for sig_item in item.signature.items {
                            if !joined.items.iter().any(|i| i.key == sig_item.key) {
                                joined.items.push(sig_item);
                            }
                        }
                    }
                }
            }
            result.items.push(LinkedItem { signature: joined,
                is_signature_definition: is_definition, socket: key });
        } else {
            result.items.push(LinkedItem { signature: bundle_signature_of(&node),
                is_signature_definition: false, socket: key });
        }
    }
    result
}
pub fn gather_linked_target_closure_signatures(trees: &Trees, start: SocketKey)
    -> LinkedClosureSignatures {
    let targets = find_target_sockets(trees, start, &|t, k| {
        socket_of(t, k).map(|s| s.closure_creates_signature).unwrap_or(false)
            || is_closure_input_with_signature(t, k)
    }, true);
    LinkedClosureSignatures { items: targets.into_iter().filter_map(|key| {
        let node = node_of(trees, &key)?;
        let define = if node.is_type("NodeEvaluateClosure") {
            node.closure_define_signature
        } else { node.is_type("GeometryNodeClosureToList") };
        Some(LinkedItem { signature: closure_signature_of(node),
                          is_signature_definition: define, socket: key })
    }).collect() }
}
pub fn gather_linked_origin_closure_signatures(trees: &Trees, start: SocketKey)
    -> LinkedClosureSignatures {
    let origins = find_origin_sockets(trees, start, &|t, k| {
        is_closure_zone_output_socket(t, k) || is_closure_origin_with_signature(t, k)
    }, true);
    LinkedClosureSignatures { items: origins.into_iter().filter_map(|key| {
        node_of(trees, &key).map(|node| LinkedItem {
            signature: closure_signature_of(node),
            is_signature_definition: false, socket: key })
    }).collect() }
}

/// Find the menu-switch node feeding an integer socket, if any.
pub fn find_origin_index_menu_switch(trees: &Trees, start: SocketKey)
    -> Option<(u64, usize)> {
    let origins = find_origin_sockets(trees, start, &|t, k| {
        if k.is_input { return false; }
        match node_of(t, k) {
            Some(node) => node.is_type("GeometryNodeMenuSwitch")
                && node.menu_data_type == SOCK_INT,
            None => false,
        }
    }, false);
    origins.first().map(|k| (k.tree, k.node))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bundle_path_tracing() {
        // Combine -> Separate -> Consumer, trace target of combine input b.
        let mut combine = NodeRecord::new("NodeCombineBundle");
        combine.items = vec!["a".into(), "b".into()];
        combine.inputs = vec![SocketRecord::new("a", SOCK_FLOAT),
                              SocketRecord::new("b", SOCK_FLOAT)];
        let mut bundle_out = SocketRecord::new("Bundle", SOCK_BUNDLE);
        bundle_out.targets = vec![(1, 0, true)];
        combine.outputs = vec![bundle_out];
        let mut separate = NodeRecord::new("NodeSeparateBundle");
        separate.items = vec!["a".into(), "b".into()];
        let mut bundle_in = SocketRecord::new("Bundle", SOCK_BUNDLE);
        bundle_in.links = vec![LinkRecord { from_node: 0, from_output: 0, is_used: true }];
        separate.inputs = vec![bundle_in];
        let mut separate_a = SocketRecord::new("a", SOCK_FLOAT);
        separate_a.targets = vec![(2, 0, true)];
        let mut separate_b = SocketRecord::new("b", SOCK_FLOAT);
        separate_b.targets = vec![(2, 1, true)];
        separate.outputs = vec![separate_a, separate_b];
        // Downstream consumer: upstream `find_target_sockets` only invokes
        // the target handler for input sockets, never for outputs, so the
        // bundle-path selection is observed at the consumer inputs that
        // the Separate Bundle outputs feed.
        let mut consumer = NodeRecord::new("Consumer");
        consumer.inputs = vec![SocketRecord::new("a", SOCK_FLOAT),
                               SocketRecord::new("b", SOCK_FLOAT)];
        let mut trees = Trees::new();
        trees.insert(1, TreeRecord { nodes: vec![combine, separate, consumer],
            invalid_link_types: vec![] });
        let targets = find_target_sockets(&trees, SocketKey::top(1, 0, 1, true),
            &|_, k| k.is_input && k.node == 2, true);
        assert!(targets.contains(&SocketKey::top(1, 2, 1, true)));
        assert!(!targets.contains(&SocketKey::top(1, 2, 0, true)));
    }
}
