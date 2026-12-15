//! Transitive reduction: for each target, mark every ancestor reachable
//! through a path of length >= 2; direct inlinks from marked ancestors
//! are redundant and unlinked. Time-source inlinks are exempt.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_transitive.cc";
pub const ORIGINAL_LINES: usize = 97;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind { Operation, TimeSource }

#[derive(Clone, Debug)]
pub struct Node { pub kind: NodeKind, pub custom_flags: u32 }
impl Node {
    pub fn operation() -> Self { Self { kind: NodeKind::Operation, custom_flags: 0 } }
    pub fn time_source() -> Self { Self { kind: NodeKind::TimeSource, custom_flags: 0 } }
}

#[derive(Clone, Debug)]
pub struct Relation { pub from: usize, pub to: usize, pub alive: bool }
impl Relation { pub fn unlink(&mut self) { self.alive = false; } }

#[derive(Clone, Debug, Default)]
pub struct Depsgraph { pub operations: Vec<Node>, pub relations: Vec<Relation> }
impl Depsgraph {
    pub fn add_node(&mut self, n: Node) -> usize {
        self.operations.push(n); self.operations.len() - 1
    }
    pub fn add_relation(&mut self, from: usize, to: usize) -> usize {
        self.relations.push(Relation { from, to, alive: true }); self.relations.len() - 1
    }
    fn inlinks(&self, node: usize) -> Vec<usize> {
        self.relations.iter().enumerate()
            .filter(|(_, r)| r.alive && r.to == node).map(|(i, _)| i).collect()
    }
}

const OP_VISITED: u32 = 1;
const OP_REACHABLE: u32 = 2;

fn deg_graph_tag_paths_recursive(graph: &mut Depsgraph, node: usize) {
    if graph.operations[node].custom_flags & OP_VISITED != 0 { return; }
    graph.operations[node].custom_flags |= OP_VISITED;
    for rel in graph.inlinks(node) {
        let from = graph.relations[rel].from;
        deg_graph_tag_paths_recursive(graph, from);
        graph.operations[from].custom_flags |= OP_REACHABLE;
    }
}

pub fn deg_graph_transitive_reduction(graph: &mut Depsgraph) -> usize {
    let mut num_removed = 0;
    for target in 0..graph.operations.len() {
        for node in &mut graph.operations { node.custom_flags = 0; }
        graph.operations[target].custom_flags |= OP_VISITED;
        for rel in graph.inlinks(target) {
            let from = graph.relations[rel].from;
            deg_graph_tag_paths_recursive(graph, from);
        }
        let mut relations_to_remove = Vec::new();
        for rel in graph.inlinks(target) {
            let from = graph.relations[rel].from;
            if graph.operations[from].kind == NodeKind::TimeSource { continue; }
            if graph.operations[from].custom_flags & OP_REACHABLE != 0 {
                relations_to_remove.push(rel);
            }
        }
        num_removed += relations_to_remove.len();
        for rel in relations_to_remove { graph.relations[rel].unlink(); }
    }
    num_removed
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diamond_reduces_long_diagonal_only() {
        let mut g = Depsgraph::default();
        let a = g.add_node(Node::operation());
        let b = g.add_node(Node::operation());
        let c = g.add_node(Node::operation());
        let d = g.add_node(Node::operation());
        g.add_relation(a, b); g.add_relation(a, c);
        g.add_relation(b, d); g.add_relation(c, d);
        let diag = g.add_relation(a, d);
        assert_eq!(deg_graph_transitive_reduction(&mut g), 1);
        assert!(!g.relations[diag].alive);
        assert_eq!(g.relations.iter().filter(|r| r.alive).count(), 4);
    }
}
