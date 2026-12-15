//! Rust port of `source/blender/nodes/intern/partial_eval.cc`: upstream/downstream partial evaluation scheduling.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/partial_eval.cc";
pub const ORIGINAL_LINES: u32 = 432;
pub const STATUS: &str = "written-partial: compute contexts/node trees represented by context paths and link summaries; priority scheduling implemented";
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet};
/// Legacy node types verified against BKE_node_legacy_types.hh.
pub mod legacy {
    pub const SH_NODE_VALUE: i32 = 102;
    pub const FN_NODE_INPUT_VECTOR: i32 = 1207;
    pub const FN_NODE_INPUT_BOOL: i32 = 1219;
    pub const FN_NODE_INPUT_INT: i32 = 1220;
    pub const FN_NODE_INPUT_ROTATION: i32 = 1243;
}
pub fn is_supported_value_node(type_legacy: i32) -> bool {
    matches!(type_legacy, legacy::SH_NODE_VALUE | legacy::FN_NODE_INPUT_VECTOR |
             legacy::FN_NODE_INPUT_BOOL | legacy::FN_NODE_INPUT_INT |
             legacy::FN_NODE_INPUT_ROTATION)
}
/// Node in a compute context: context path holds caller group-node toposort
/// indices (outermost first after reversal upstream).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NodeInContext {
    pub node: i32,
    pub context_path: Vec<i32>,
    pub toposort_right_to_left: i32,
    pub toposort_left_to_right: i32,
}
impl NodeInContext {
    pub fn sort_vector_right_to_left(&self) -> Vec<i32> {
        let mut v = self.context_path.clone();
        v.push(self.toposort_right_to_left); v
    }
    pub fn sort_vector_left_to_right(&self) -> Vec<i32> {
        // context_path stores right-to-left caller indices; left-to-right
        // callers are supplied separately via context_path_ltr when needed.
        let mut v = self.context_path.clone();
        v.push(self.toposort_left_to_right); v
    }
}
/// Comparator core: compare common prefix lexicographically (reversed, as in
/// the priority-queue comparators), then shorter vector first.
pub fn compare_sort_vectors(a: &[i32], b: &[i32]) -> Ordering {
    let common = a.len().min(b.len());
    match b[..common].cmp(&a[..common]) {
        Ordering::Equal => a.len().cmp(&b.len()),
        other => other,
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Scheduled { node: NodeInContext, key: Vec<i32> }
impl Ord for Scheduled {
    fn cmp(&self, other: &Self) -> Ordering { compare_sort_vectors(&self.key, &other.key) }
}
impl PartialOrd for Scheduled {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeKind { Normal, Reroute, ImplicitConversion, Muted, Group,
    GroupInput, GroupOutput, Value }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvalNode {
    pub context_node: NodeInContext,
    pub kind: NodeKind,
    pub type_legacy: i32,
    /// (from socket, to socket) internal links for muted nodes.
    pub internal_links: Vec<(i32, i32)>,
    pub group_has_cycle: bool,
    pub group_output_exists: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SocketInContext { pub node: i32, pub socket: i32, pub is_input: bool }

/// Downstream evaluation over a simplified graph: `evaluate` returns output
/// socket ids to propagate; `propagate` decides whether a value flows.
/// Returns node ids in evaluation order (each scheduled at most once).
pub fn eval_downstream<F, P>(initial: &[EvalNode], evaluate: F, propagate: P) -> Vec<i32>
where F: Fn(&EvalNode) -> Vec<i32>, P: Fn(i32, i32) -> bool {
    let mut heap = BinaryHeap::new();
    let mut scheduled: HashSet<i32> = HashSet::new();
    for node in initial {
        if scheduled.insert(node.context_node.node) {
            heap.push(Scheduled { key: node.context_node.sort_vector_left_to_right(),
                                  node: node.context_node.clone() });
        }
    }
    let by_id: std::collections::HashMap<i32, &EvalNode> =
        initial.iter().map(|n| (n.context_node.node, n)).collect();
    let mut order = Vec::new();
    while let Some(item) = heap.pop() {
        let Some(node) = by_id.get(&item.node.node) else { continue };
        match node.kind {
            NodeKind::Reroute | NodeKind::ImplicitConversion => {
                let _ = propagate(0, 0);
            }
            NodeKind::Muted => {
                for &(from, to) in &node.internal_links { let _ = propagate(from, to); }
            }
            NodeKind::Group => {
                if node.group_has_cycle || !node.group_output_exists { continue; }
            }
            NodeKind::GroupInput => {}
            _ => { let _outputs = evaluate(node); }
        }
        order.push(node.context_node.node);
    }
    order
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpstreamEvalTargets {
    pub sockets: Vec<SocketInContext>,
    pub group_inputs: Vec<SocketInContext>,
    pub value_nodes: Vec<i32>,
}
/// Classify upstream targets: value nodes stop traversal, unlinked inputs and
/// group inputs (without caller context) become targets.
pub fn eval_upstream_targets(nodes: &[EvalNode], unlinked_inputs: &[SocketInContext],
    group_input_outputs: &[SocketInContext], has_caller_context: bool) -> UpstreamEvalTargets {
    let mut targets = UpstreamEvalTargets {
        sockets: unlinked_inputs.to_vec(), ..Default::default() };
    if !has_caller_context { targets.group_inputs = group_input_outputs.to_vec(); }
    for node in nodes {
        if is_supported_value_node(node.type_legacy) {
            targets.value_nodes.push(node.context_node.node);
        }
    }
    targets
}
/// Upstream order: right-to-left scheduling, each node once.
pub fn eval_upstream_order(nodes: &[EvalNode]) -> Vec<i32> {
    let mut heap = BinaryHeap::new();
    let mut scheduled: HashSet<i32> = HashSet::new();
    for node in nodes {
        if scheduled.insert(node.context_node.node) {
            heap.push(Scheduled { key: node.context_node.sort_vector_right_to_left(),
                                  node: node.context_node.clone() });
        }
    }
    let mut order = Vec::new();
    while let Some(item) = heap.pop() { order.push(item.node.node); }
    order
}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(id: i32, rtl: i32, ltr: i32, legacy_type: i32) -> EvalNode {
        EvalNode { context_node: NodeInContext { node: id, context_path: vec![],
            toposort_right_to_left: rtl, toposort_left_to_right: ltr },
            kind: NodeKind::Normal, type_legacy: legacy_type,
            internal_links: vec![], group_has_cycle: false, group_output_exists: true }
    }
    #[test] fn value_nodes_and_order() {
        assert!(is_supported_value_node(legacy::SH_NODE_VALUE));
        assert!(is_supported_value_node(legacy::FN_NODE_INPUT_ROTATION));
        assert!(!is_supported_value_node(999));
        let nodes = vec![node(1, 2, 0, 0), node(2, 1, 1, legacy::FN_NODE_INPUT_INT),
                         node(1, 2, 0, 0)];
        // Downstream: left-to-right, deduplicated.
        assert_eq!(eval_downstream(&nodes, |_| vec![0], |_,_| true), vec![1, 2]);
        assert_eq!(eval_upstream_order(&nodes), vec![2, 1]);
        let targets = eval_upstream_targets(&nodes,
            &[SocketInContext{node:1,socket:0,is_input:true}], &[], false);
        assert_eq!(targets.value_nodes, vec![2]);
        assert_eq!(targets.sockets.len(), 1);
        assert_eq!(compare_sort_vectors(&[1,2], &[1]), Ordering::Greater);
    }
}
