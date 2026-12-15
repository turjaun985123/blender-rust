//! Scheduler: dependency discovery, needed buffers and evaluation order.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/intern/scheduler.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 847;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: node tree stand-ins; switch/menu/index-switch needed-input rules simplified";

use std::collections::{HashMap, HashSet};

/// A node in the scheduling graph.
#[derive(Clone, Debug, PartialEq)]
pub struct SchedNode {
    pub name: String,
    pub kind: NodeKind,
    pub inputs: Vec<SchedInput>,
    pub outputs: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind { Regular, Viewer, FileOutput, GroupOutput, Zone, Switch, MenuSwitch, IndexSwitch }

#[derive(Clone, Debug, PartialEq)]
pub struct SchedInput {
    pub identifier: String,
    pub linked_node: Option<String>,
    pub linked_output: Option<String>,
    /// For switch-like nodes: whether this input is the selected one.
    pub selected: bool,
}

/// The computed schedule: nodes in evaluation order plus buffer counts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Schedule {
    pub order: Vec<String>,
    pub needed_buffers: HashMap<String, i32>,
    pub output_reference_counts: HashMap<String, i32>,
}

pub fn has_viewer_node(nodes: &[SchedNode]) -> bool {
    nodes.iter().any(|n| n.kind == NodeKind::Viewer)
}

pub fn has_file_output_recursive(nodes: &[SchedNode]) -> bool {
    nodes.iter().any(|n| n.kind == NodeKind::FileOutput)
}

/// Whether an input of a switch-like node is needed: only the selected one.
pub fn is_input_needed(node: &SchedNode, input: &SchedInput) -> bool {
    match node.kind {
        NodeKind::Switch | NodeKind::MenuSwitch | NodeKind::IndexSwitch => input.selected,
        _ => true,
    }
}

/// Output nodes are the roots evaluation starts from: viewer, file output
/// and group output nodes; falls back to nodes nobody consumes.
pub fn get_output_nodes(nodes: &[SchedNode]) -> Vec<String> {
    let roots: Vec<String> = nodes.iter()
        .filter(|n| matches!(n.kind, NodeKind::Viewer | NodeKind::FileOutput | NodeKind::GroupOutput))
        .map(|n| n.name.clone()).collect();
    if !roots.is_empty() { return roots; }
    let consumed: HashSet<&str> = nodes.iter()
        .flat_map(|n| n.inputs.iter())
        .filter_map(|i| i.linked_node.as_deref()).collect();
    nodes.iter().filter(|n| !consumed.contains(n.name.as_str()))
        .map(|n| n.name.clone()).collect()
}

/// Direct dependency nodes of a node, honouring needed-input rules.
pub fn find_dependency_nodes(nodes: &[SchedNode], node: &SchedNode) -> Vec<String> {
    let known: HashSet<&str> = nodes.iter().map(|n| n.name.as_str()).collect();
    let mut deps: Vec<String> = Vec::new();
    for input in &node.inputs {
        if !is_input_needed(node, input) { continue; }
        if let Some(linked) = &input.linked_node {
            if known.contains(linked.as_str()) && !deps.contains(linked) {
                deps.push(linked.clone());
            }
        }
    }
    deps
}

/// Number of consumers per node output, i.e. needed reference counts.
pub fn compute_number_of_needed_buffers(nodes: &[SchedNode], scheduled: &HashSet<String>)
    -> HashMap<String, i32> {
    let mut counts: HashMap<String, i32> = HashMap::new();
    for node in nodes.iter().filter(|n| scheduled.contains(&n.name)) {
        for input in &node.inputs {
            if !is_input_needed(node, input) { continue; }
            if let Some(linked) = &input.linked_node {
                *counts.entry(linked.clone()).or_insert(0) += 1;
            }
        }
    }
    counts
}

pub fn compute_output_reference_count(nodes: &[SchedNode], node_name: &str, output: &str) -> i32 {
    nodes.iter()
        .flat_map(|n| n.inputs.iter().map(move |i| (n, i)))
        .filter(|(n, i)| is_input_needed(n, i)
            && i.linked_node.as_deref() == Some(node_name)
            && i.linked_output.as_deref() == Some(output))
        .count() as i32
}

/// Compute the schedule: depth-first from output nodes, dependencies first,
/// each node once; cycles are broken by the visited set.
pub fn compute_schedule(nodes: &[SchedNode]) -> Schedule {
    let by_name: HashMap<&str, &SchedNode> =
        nodes.iter().map(|n| (n.name.as_str(), n)).collect();
    let mut order: Vec<String> = Vec::new();
    let mut visited: HashSet<String> = HashSet::new();
    fn visit(name: &str, nodes: &[SchedNode],
             by_name: &HashMap<&str, &SchedNode>,
             visited: &mut HashSet<String>, order: &mut Vec<String>) {
        if !visited.insert(name.to_string()) { return; }
        if let Some(node) = by_name.get(name) {
            for dep in find_dependency_nodes(nodes, node) {
                visit(&dep, nodes, by_name, visited, order);
            }
        }
        order.push(name.to_string());
    }
    for root in get_output_nodes(nodes) {
        visit(&root, nodes, &by_name, &mut visited, &mut order);
    }
    let scheduled: HashSet<String> = order.iter().cloned().collect();
    let needed_buffers = compute_number_of_needed_buffers(nodes, &scheduled);
    let mut output_reference_counts = HashMap::new();
    for node in nodes {
        for output in &node.outputs {
            output_reference_counts.insert(
                format!("{}:{}", node.name, output),
                compute_output_reference_count(nodes, &node.name, output));
        }
    }
    Schedule { order, needed_buffers, output_reference_counts }
}

/// Viewer compute-context name inside a zone, used to route viewer results.
pub fn get_zone_viewer_compute_context(zone_name: &str) -> String {
    format!("Zone Viewer: {zone_name}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(name: &str, kind: NodeKind, inputs: Vec<SchedInput>) -> SchedNode {
        SchedNode { name: name.into(), kind, inputs, outputs: vec!["Out".into()] }
    }
    fn link(from: &str) -> SchedInput {
        SchedInput { identifier: "In".into(), linked_node: Some(from.into()),
                     linked_output: Some("Out".into()), selected: true }
    }

    #[test]
    fn dependencies_first_and_switch_pruning() {
        let nodes = vec![
            node("Image", NodeKind::Regular, vec![]),
            node("Unused", NodeKind::Regular, vec![]),
            node("Switch", NodeKind::Switch, vec![
                link("Image"),
                SchedInput { selected: false, ..link("Unused") },
            ]),
            node("Viewer", NodeKind::Viewer, vec![link("Switch")]),
        ];
        assert!(has_viewer_node(&nodes));
        let schedule = compute_schedule(&nodes);
        assert_eq!(schedule.order, vec!["Image", "Switch", "Viewer"]);
        assert_eq!(schedule.needed_buffers["Image"], 1);
        assert_eq!(compute_output_reference_count(&nodes, "Unused", "Out"), 0);
    }
}
