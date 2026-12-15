//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_query_foreach.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_query_foreach.cc";
pub const ORIGINAL_LINES: usize = 447;
pub const STATUS: &str = "written";

use std::collections::{HashSet, VecDeque};

pub type IdIndex = usize;
pub type ComponentIndex = usize;
pub type OperationIndex = usize;

pub const FOREACH_IGNORE_TRANSFORM_SOLVERS: i32 = 1 << 0;
/// Node type index of the visibility component.
pub const NODE_TYPE_VISIBILITY: i32 = 18;
/// Opcode index of the rigid-body simulation operation.
pub const OPCODE_RIGIDBODY_SIM: i32 = 28;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectComponent {
    Any,
    Parameters,
    Animation,
    Transform,
    Geometry,
    EvalPose,
    Bone,
    Shading,
    Cache,
}
pub fn node_type_to_object_component(node_type: i32) -> ObjectComponent {
    match node_type {
        4 => ObjectComponent::Parameters,
        5 => ObjectComponent::Animation,
        6 => ObjectComponent::Transform,
        7 => ObjectComponent::Geometry,
        19 => ObjectComponent::EvalPose,
        20 => ObjectComponent::Bone,
        23 => ObjectComponent::Shading,
        26 => ObjectComponent::Cache,
        _ => ObjectComponent::Parameters,
    }
}
pub fn node_type_from_object_component(component: ObjectComponent) -> Option<i32> {
    match component {
        ObjectComponent::Any => None,
        ObjectComponent::Parameters => Some(4),
        ObjectComponent::Animation => Some(5),
        ObjectComponent::Transform => Some(6),
        ObjectComponent::Geometry => Some(7),
        ObjectComponent::EvalPose => Some(19),
        ObjectComponent::Bone => Some(20),
        ObjectComponent::Shading => Some(23),
        ObjectComponent::Cache => Some(26),
    }
}

#[derive(Debug, Clone, Default)]
pub struct Operation {
    pub owner: ComponentIndex,
    pub opcode: i32,
    pub inlinks: Vec<OperationIndex>,
    pub outlinks: Vec<OperationIndex>,
    /// Non-operation inlink sources (e.g. the time source node id).
    pub other_inlink_sources: Vec<u64>,
}
#[derive(Debug, Clone, Default)]
pub struct Component {
    pub owner: IdIndex,
    pub node_type: i32,
    pub name: String,
    pub operations: Vec<OperationIndex>,
    pub inlink_sources: Vec<u64>,
}
#[derive(Debug, Clone, Default)]
pub struct IdNode {
    pub id_orig: IdIndex,
    pub components: Vec<ComponentIndex>,
}

/// Index-based graph the traversals run over.
#[derive(Debug, Clone, Default)]
pub struct Graph {
    pub id_nodes: Vec<IdNode>,
    pub components: Vec<Component>,
    pub operations: Vec<Operation>,
    pub time_source: Option<u64>,
}
impl Graph {
    pub fn find_id_node(&self, id: IdIndex) -> Option<usize> {
        self.id_nodes.iter().position(|n| n.id_orig == id)
    }
    fn find_component(&self, id_node: usize, node_type: i32, name: &str) -> Option<ComponentIndex> {
        self.id_nodes[id_node].components.iter().copied().find(|&c| {
            self.components[c].node_type == node_type && self.components[c].name == name
        })
    }
}

pub fn foreach_needs_visit(opcode: i32, flags: i32) -> bool {
    if flags & FOREACH_IGNORE_TRANSFORM_SOLVERS != 0 && opcode == OPCODE_RIGIDBODY_SIM {
        return false;
    }
    true
}

/// Walk operations dependent on a source ID/component. Single-outlink
/// chains are followed inline; branches are queued at the front, which
/// keeps the traversal depth-first like upstream. The callback return
/// value is ignored in this variant.
pub fn foreach_dependent_operation<F>(
    graph: &Graph,
    target_id_node: Option<usize>,
    source_component: ObjectComponent,
    flags: i32,
    mut callback: F,
) where F: FnMut(OperationIndex) {
    let Some(target) = target_id_node else { return };
    let mut queue: VecDeque<OperationIndex> = VecDeque::new();
    let mut scheduled: HashSet<OperationIndex> = HashSet::new();
    for &comp_index in &graph.id_nodes[target].components {
        let comp = &graph.components[comp_index];
        if comp.node_type == NODE_TYPE_VISIBILITY {
            continue;
        }
        if source_component != ObjectComponent::Any
            && node_type_to_object_component(comp.node_type) != source_component
        {
            continue;
        }
        for &op in &comp.operations {
            if !foreach_needs_visit(graph.operations[op].opcode, flags) {
                continue;
            }
            queue.push_back(op);
            scheduled.insert(op);
        }
    }
    while let Some(mut op) = queue.pop_front() {
        loop {
            callback(op);
            let outlinks = &graph.operations[op].outlinks;
            if outlinks.len() == 1 {
                let to = outlinks[0];
                if !scheduled.contains(&to)
                    && foreach_needs_visit(graph.operations[to].opcode, flags)
                {
                    scheduled.insert(to);
                    op = to;
                    continue;
                }
                break;
            }
            for &to in outlinks {
                if !scheduled.contains(&to)
                    && foreach_needs_visit(graph.operations[to].opcode, flags)
                {
                    queue.push_front(to);
                    scheduled.insert(to);
                }
            }
            break;
        }
    }
}

/// Variant starting at one component; callback returning false prunes
/// that branch. Breadth-first queueing.
pub fn foreach_dependent_operation_from_component<F>(
    graph: &Graph,
    start_component: ComponentIndex,
    mut callback: F,
) where F: FnMut(OperationIndex) -> bool {
    let mut queue: VecDeque<OperationIndex> = VecDeque::new();
    let mut was_queued: HashSet<OperationIndex> = HashSet::new();
    for &op in &graph.components[start_component].operations {
        queue.push_back(op);
        was_queued.insert(op);
    }
    while let Some(op) = queue.pop_front() {
        if !callback(op) {
            continue;
        }
        for &to in &graph.operations[op].outlinks {
            if was_queued.insert(to) {
                queue.push_back(to);
            }
        }
    }
}

pub fn foreach_dependent_id_component<F>(
    graph: &Graph,
    id: IdIndex,
    source_component: ObjectComponent,
    flags: i32,
    mut callback: F,
) where F: FnMut(IdIndex, ObjectComponent) {
    let target = graph.find_id_node(id);
    let mut visited: HashSet<ComponentIndex> = HashSet::new();
    foreach_dependent_operation(graph, target, source_component, flags, |op| {
        let comp_index = graph.operations[op].owner;
        let comp = &graph.components[comp_index];
        if Some(comp.owner) != target.map(|t| graph.id_nodes[t].id_orig)
            && visited.insert(comp_index)
        {
            callback(comp.owner, node_type_to_object_component(comp.node_type));
        }
    });
}

pub fn foreach_dependent_component<F>(
    graph: &Graph,
    start_id: IdIndex,
    start_component_type: ObjectComponent,
    component_name: &str,
    mut callback: F,
) where F: FnMut(IdIndex, ObjectComponent, &str) -> bool {
    let Some(id_node) = graph.find_id_node(start_id) else { return };
    let Some(node_type) = node_type_from_object_component(start_component_type) else { return };
    let Some(start) = graph.find_component(id_node, node_type, component_name) else { return };
    foreach_dependent_operation_from_component(graph, start, |op| {
        let comp = &graph.components[graph.operations[op].owner];
        if comp.node_type == NODE_TYPE_VISIBILITY {
            return true;
        }
        callback(comp.owner, node_type_to_object_component(comp.node_type), &comp.name)
    });
}

pub fn foreach_dependent_id<F>(graph: &Graph, id: IdIndex, mut callback: F)
where F: FnMut(IdIndex) {
    let target = graph.find_id_node(id);
    let mut visited: HashSet<IdIndex> = HashSet::new();
    foreach_dependent_operation(graph, target, ObjectComponent::Any, 0, |op| {
        let owner = graph.components[graph.operations[op].owner].owner;
        if Some(owner) != target.map(|t| graph.id_nodes[t].id_orig) && visited.insert(owner) {
            callback(owner);
        }
    });
}

/// Walk ancestors (inlink direction), reporting each ID once, excluding
/// the target itself.
pub fn foreach_ancestor_id<F>(graph: &Graph, id: IdIndex, mut callback: F)
where F: FnMut(IdIndex) {
    let Some(target) = graph.find_id_node(id) else { return };
    let mut queue: VecDeque<OperationIndex> = VecDeque::new();
    let mut scheduled: HashSet<OperationIndex> = HashSet::new();
    for &comp_index in &graph.id_nodes[target].components {
        for &op in &graph.components[comp_index].operations {
            queue.push_back(op);
            scheduled.insert(op);
        }
    }
    let mut visited: HashSet<IdIndex> = HashSet::new();
    visited.insert(graph.id_nodes[target].id_orig);
    while let Some(mut op) = queue.pop_front() {
        loop {
            let owner = graph.components[graph.operations[op].owner].owner;
            if visited.insert(owner) {
                callback(owner);
            }
            let inlinks = &graph.operations[op].inlinks;
            if inlinks.len() == 1 {
                let from = inlinks[0];
                if scheduled.insert(from) {
                    op = from;
                    continue;
                }
                break;
            }
            for &from in inlinks {
                if scheduled.insert(from) {
                    queue.push_front(from);
                }
            }
            break;
        }
    }
}

pub fn foreach_id<F>(graph: &Graph, mut callback: F)
where F: FnMut(IdIndex) {
    for node in &graph.id_nodes {
        callback(node.id_orig);
    }
}

/// Whether a scene component transitively depends on the time source,
/// walking inlinks from the component and its operations.
pub fn scene_component_depends_on_time(
    graph: &Graph,
    scene_id: IdIndex,
    scene_component: i32,
) -> bool {
    let Some(time_source) = graph.time_source else { return false };
    let Some(scene_node) = graph.find_id_node(scene_id) else { return false };
    let node_type = match scene_component {
        0 => 4,
        1 => 5,
        2 => 8,
        3 => 9,
        _ => return false,
    };
    let Some(comp_index) = graph.id_nodes[scene_node].components.iter().copied()
        .find(|&c| graph.components[c].node_type == node_type)
    else { return false };

    // Node identity: component = (0, index), operation = (1, index).
    let mut queue: VecDeque<(u8, usize)> = VecDeque::new();
    let mut scheduled: HashSet<(u8, usize)> = HashSet::new();
    queue.push_back((0, comp_index));
    scheduled.insert((0, comp_index));
    for &op in &graph.components[comp_index].operations {
        queue.push_back((1, op));
        scheduled.insert((1, op));
    }
    while let Some((kind, index)) = queue.pop_front() {
        let (other_sources, op_inlinks): (&[u64], &[OperationIndex]) = if kind == 0 {
            (&graph.components[index].inlink_sources, &[])
        } else {
            (&graph.operations[index].other_inlink_sources, &graph.operations[index].inlinks)
        };
        if other_sources.contains(&time_source) {
            return true;
        }
        for &from in op_inlinks {
            if scheduled.insert((1, from)) {
                queue.push_back((1, from));
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample_graph() -> Graph {
        // ID 1 (geometry op 0) -> ID 2 (transform op 1) -> ID 3 (op 2);
        // ID 1 also -> rigidbody sim op 3 on ID 2.
        Graph {
            id_nodes: vec![
                IdNode { id_orig: 1, components: vec![0] },
                IdNode { id_orig: 2, components: vec![1] },
                IdNode { id_orig: 3, components: vec![2] },
            ],
            components: vec![
                Component { owner: 1, node_type: 7, name: String::new(),
                            operations: vec![0], inlink_sources: vec![] },
                Component { owner: 2, node_type: 6, name: String::new(),
                            operations: vec![1, 3], inlink_sources: vec![] },
                Component { owner: 3, node_type: 6, name: String::new(),
                            operations: vec![2], inlink_sources: vec![] },
            ],
            operations: vec![
                Operation { owner: 0, opcode: 32, inlinks: vec![], outlinks: vec![1, 3],
                            other_inlink_sources: vec![99] },
                Operation { owner: 1, opcode: 26, inlinks: vec![0], outlinks: vec![2],
                            other_inlink_sources: vec![] },
                Operation { owner: 2, opcode: 26, inlinks: vec![1], outlinks: vec![],
                            other_inlink_sources: vec![] },
                Operation { owner: 1, opcode: OPCODE_RIGIDBODY_SIM, inlinks: vec![0],
                            outlinks: vec![2], other_inlink_sources: vec![] },
            ],
            time_source: Some(99),
        }
    }
    #[test]
    fn dependents_and_ancestors() {
        let graph = sample_graph();
        let mut deps = Vec::new();
        foreach_dependent_id(&graph, 1, |id| deps.push(id));
        assert_eq!(deps, vec![2, 3]);
        let mut ancestors = Vec::new();
        foreach_ancestor_id(&graph, 3, |id| ancestors.push(id));
        assert!(ancestors.contains(&1) && ancestors.contains(&2));
        assert!(!ancestors.contains(&3));
        let mut all = Vec::new();
        foreach_id(&graph, |id| all.push(id));
        assert_eq!(all, vec![1, 2, 3]);
    }
    #[test]
    fn ignore_transform_solvers_and_time() {
        let graph = sample_graph();
        let mut comps = Vec::new();
        foreach_dependent_id_component(
            &graph, 1, ObjectComponent::Geometry,
            FOREACH_IGNORE_TRANSFORM_SOLVERS,
            |id, comp| comps.push((id, comp)),
        );
        assert_eq!(comps, vec![(2, ObjectComponent::Transform),
                                (3, ObjectComponent::Transform)]);
        assert!(!foreach_needs_visit(OPCODE_RIGIDBODY_SIM, FOREACH_IGNORE_TRANSFORM_SOLVERS));
        assert!(foreach_needs_visit(OPCODE_RIGIDBODY_SIM, 0));
    }
    #[test]
    fn named_component_pruning() {
        let graph = sample_graph();
        let mut seen = Vec::new();
        foreach_dependent_component(&graph, 1, ObjectComponent::Geometry, "", |id, _, _| {
            seen.push(id);
            id != 2
        });
        assert!(seen.contains(&1) && seen.contains(&2));
    }
}
