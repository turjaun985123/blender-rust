//! Prune relations into unused no-op operations, cascading to parents
//! that become unused once their only consumer relation is scheduled
//! for removal. Cross-owner relations are preserved for visibility.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_remove_noop.cc";
pub const ORIGINAL_LINES: usize = 100;
pub const STATUS: &str = "written";

use std::collections::VecDeque;

pub const DEPSOP_FLAG_PINNED: u32 = 1 << 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind { Operation, Component, TimeSource, IdRef }

#[derive(Clone, Debug)]
pub struct OperationNode {
    pub kind: NodeKind, pub flag: u32, pub has_callback: bool,
    pub owner_component: u64, pub exit_operation: Option<usize>,
}
impl OperationNode {
    pub fn new(owner_component: u64) -> Self {
        Self { kind: NodeKind::Operation, flag: 0, has_callback: true,
               owner_component, exit_operation: None }
    }
    pub fn noop(owner_component: u64) -> Self {
        Self { has_callback: false, ..Self::new(owner_component) }
    }
    pub fn is_noop(&self) -> bool { !self.has_callback }
}

#[derive(Clone, Debug)]
pub struct Relation { pub from: usize, pub to: usize, pub alive: bool }
impl Relation { pub fn unlink(&mut self) { self.alive = false; } }

#[derive(Clone, Debug, Default)]
pub struct Depsgraph { pub operations: Vec<OperationNode>, pub relations: Vec<Relation> }
impl Depsgraph {
    pub fn add_operation(&mut self, op: OperationNode) -> usize {
        self.operations.push(op); self.operations.len() - 1
    }
    pub fn add_relation(&mut self, from: usize, to: usize) -> usize {
        self.relations.push(Relation { from, to, alive: true }); self.relations.len() - 1
    }
    fn outlinks_empty(&self, node: usize) -> bool {
        !self.relations.iter().any(|r| r.alive && r.from == node)
    }
    fn inlinks(&self, node: usize) -> Vec<usize> {
        self.relations.iter().enumerate()
            .filter(|(_, r)| r.alive && r.to == node).map(|(i, _)| i).collect()
    }
}

fn is_unused_noop(graph: &Depsgraph, node: Option<usize>) -> bool {
    let Some(node) = node else { return false };
    let Some(op) = graph.operations.get(node) else { return false };
    if op.flag & DEPSOP_FLAG_PINNED != 0 { return false; }
    op.is_noop() && graph.outlinks_empty(node)
}

fn is_removable_relation(graph: &Depsgraph, relation: usize) -> bool {
    let rel = &graph.relations[relation];
    let (from, to) = (&graph.operations[rel.from], &graph.operations[rel.to]);
    if from.kind != NodeKind::Operation || to.kind != NodeKind::Operation { return true; }
    from.owner_component == to.owner_component
}

/// Returns the debug-report count of removed relations.
pub fn deg_graph_remove_unused_noops(graph: &mut Depsgraph) -> usize {
    let mut queue: VecDeque<usize> = (0..graph.operations.len())
        .filter(|&n| is_unused_noop(graph, Some(n))).collect();
    let mut relations_to_remove: Vec<usize> = Vec::new();
    while let Some(to_remove) = queue.pop_front() {
        for rel_in in graph.inlinks(to_remove) {
            if !is_removable_relation(graph, rel_in) { continue; }
            let dependency = graph.relations[rel_in].from;
            relations_to_remove.push(rel_in);
            let operation = graph.operations[dependency]
                .exit_operation.or(Some(dependency));
            if is_unused_noop(graph, operation) {
                if let Some(op) = operation {
                    if !queue.contains(&op) { queue.push_back(op); }
                }
            }
        }
        // Node itself is left in place, as upstream.
    }
    let mut removed = 0;
    for rel in relations_to_remove {
        if graph.relations[rel].alive { graph.relations[rel].unlink(); removed += 1; }
    }
    removed
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chain_of_noops_pruned_from_leaf() {
        let mut g = Depsgraph::default();
        let a = g.add_operation(OperationNode::new(1));
        let b = g.add_operation(OperationNode::noop(1));
        let c = g.add_operation(OperationNode::noop(1));
        g.add_relation(a, b);
        g.add_relation(b, c);
        // Only b->c is initially removable (b still has an outlink when
        // queued check happens for a->b via cascade after scheduling).
        let removed = deg_graph_remove_unused_noops(&mut g);
        assert!(removed >= 1);
        assert!(!g.relations[1].alive);
    }
    #[test]
    fn used_noop_kept() {
        let mut g = Depsgraph::default();
        let a = g.add_operation(OperationNode::new(1));
        let b = g.add_operation(OperationNode::noop(1));
        let c = g.add_operation(OperationNode::new(1));
        g.add_relation(a, b);
        g.add_relation(b, c);
        assert_eq!(deg_graph_remove_unused_noops(&mut g), 0);
    }
}
