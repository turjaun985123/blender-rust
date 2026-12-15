//! Declaration for pruning unused no-op operation nodes.
//! Index-based graph: operations and relations refer by position.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_remove_noop.h";
pub const ORIGINAL_LINES: usize = 18;
pub const STATUS: &str = "written";

/// Node must survive even without callback/outlinks (`1 << 3`, deg_node_operation.hh).
pub const DEPSOP_FLAG_PINNED: u32 = 1 << 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind { Operation, Component, TimeSource, IdRef }

#[derive(Clone, Debug)]
pub struct Operation {
    pub kind: NodeKind,
    pub flags: u32,
    pub is_noop: bool,
    /// Owning component identity; only same-owner operation relations may drop.
    pub owner: u64,
    pub exit_operation: Option<usize>,
}
impl Operation {
    pub fn new(owner: u64) -> Self {
        Self { kind: NodeKind::Operation, flags: 0, is_noop: false, owner, exit_operation: None }
    }
    pub fn noop(owner: u64) -> Self { Self { is_noop: true, ..Self::new(owner) } }
}

#[derive(Clone, Debug)]
pub struct Relation { pub from: usize, pub to: usize, pub alive: bool }

#[derive(Clone, Debug, Default)]
pub struct Depsgraph { pub operations: Vec<Operation>, pub relations: Vec<Relation> }
impl Depsgraph {
    pub fn add_operation(&mut self, op: Operation) -> usize {
        self.operations.push(op); self.operations.len() - 1
    }
    pub fn add_relation(&mut self, from: usize, to: usize) -> usize {
        self.relations.push(Relation { from, to, alive: true }); self.relations.len() - 1
    }
    pub fn outlink_count(&self, node: usize) -> usize {
        self.relations.iter().filter(|r| r.alive && r.from == node).count()
    }
    pub fn inlinks(&self, node: usize) -> Vec<usize> {
        self.relations.iter().enumerate()
            .filter(|(_, r)| r.alive && r.to == node).map(|(i, _)| i).collect()
    }
}

pub fn is_unused_noop(graph: &Depsgraph, node: usize) -> bool {
    let Some(op) = graph.operations.get(node) else { return false };
    if op.flags & DEPSOP_FLAG_PINNED != 0 { return false; }
    op.is_noop && graph.outlink_count(node) == 0
}

pub fn is_removable_relation(graph: &Depsgraph, relation: usize) -> bool {
    let rel = &graph.relations[relation];
    let (from, to) = (&graph.operations[rel.from], &graph.operations[rel.to]);
    if from.kind != NodeKind::Operation || to.kind != NodeKind::Operation { return true; }
    // Cross-owner relations carry visibility flushing; keep them.
    from.owner == to.owner
}

/// Remove relations feeding no-ops nothing depends on; returns count removed.
/// Nodes themselves stay (upstream leaves node removal as a TODO too).
pub fn deg_graph_remove_unused_noops(graph: &mut Depsgraph) -> usize {
    use std::collections::VecDeque;
    let mut queue: VecDeque<usize> =
        (0..graph.operations.len()).filter(|&n| is_unused_noop(graph, n)).collect();
    let mut to_remove = Vec::new();
    while let Some(node) = queue.pop_front() {
        for rel in graph.inlinks(node) {
            if !is_removable_relation(graph, rel) { continue; }
            let dependency = graph.relations[rel].from;
            to_remove.push(rel);
            let exit = graph.operations[dependency].exit_operation.unwrap_or(dependency);
            if is_unused_noop(graph, exit) && !queue.contains(&exit) { queue.push_back(exit); }
        }
    }
    let mut removed = 0;
    for rel in to_remove {
        if graph.relations[rel].alive { graph.relations[rel].alive = false; removed += 1; }
    }
    removed
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pinned_noop_survives() {
        let mut g = Depsgraph::default();
        let a = g.add_operation(Operation::new(1));
        let mut pinned = Operation::noop(1);
        pinned.flags |= DEPSOP_FLAG_PINNED;
        let b = g.add_operation(pinned);
        g.add_relation(a, b);
        assert_eq!(deg_graph_remove_unused_noops(&mut g), 0);
    }
    #[test]
    fn unused_noop_relation_removed_and_chain_pruned() {
        let mut g = Depsgraph::default();
        let a = g.add_operation(Operation::noop(1));
        let b = g.add_operation(Operation::noop(1));
        g.add_relation(a, b);
        // b unused; removing a->b makes a unused too, but a has no inlinks.
        assert_eq!(deg_graph_remove_unused_noops(&mut g), 1);
        assert!(!g.relations[0].alive);
    }
    #[test]
    fn cross_owner_relation_kept() {
        let mut g = Depsgraph::default();
        let a = g.add_operation(Operation::new(1));
        let b = g.add_operation(Operation::noop(2));
        g.add_relation(a, b);
        assert_eq!(deg_graph_remove_unused_noops(&mut g), 0);
    }
}
