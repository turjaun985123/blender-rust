//! Declaration for transitive reduction of the relation graph.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_transitive.h";
pub const ORIGINAL_LINES: usize = 18;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind { Operation, TimeSource, Other }

#[derive(Clone, Debug)]
pub struct Node { pub kind: NodeKind, pub custom_flags: u32 }
impl Node {
    pub fn operation() -> Self { Self { kind: NodeKind::Operation, custom_flags: 0 } }
    pub fn time_source() -> Self { Self { kind: NodeKind::TimeSource, custom_flags: 0 } }
}

#[derive(Clone, Debug)]
pub struct Relation { pub from: usize, pub to: usize, pub alive: bool }

#[derive(Clone, Debug, Default)]
pub struct Depsgraph { pub operations: Vec<Node>, pub relations: Vec<Relation> }
impl Depsgraph {
    pub fn add_node(&mut self, node: Node) -> usize {
        self.operations.push(node); self.operations.len() - 1
    }
    pub fn add_relation(&mut self, from: usize, to: usize) -> usize {
        self.relations.push(Relation { from, to, alive: true }); self.relations.len() - 1
    }
    pub fn inlinks(&self, node: usize) -> Vec<usize> {
        self.relations.iter().enumerate()
            .filter(|(_, r)| r.alive && r.to == node).map(|(i, _)| i).collect()
    }
}

pub const OP_VISITED: u32 = 1;
pub const OP_REACHABLE: u32 = 2;

fn tag_paths_recursive(graph: &mut Depsgraph, node: usize) {
    if graph.operations[node].custom_flags & OP_VISITED != 0 { return; }
    graph.operations[node].custom_flags |= OP_VISITED;
    for rel in graph.inlinks(node) {
        let from = graph.relations[rel].from;
        tag_paths_recursive(graph, from);
        // Flagged inside the inlink loop so the target itself stays unflagged.
        graph.operations[from].custom_flags |= OP_REACHABLE;
    }
}

/// Drop relations already implied by a longer path; returns count removed.
/// Naive O(V*E) walk, matching upstream, and cycle-safe via visited tags.
pub fn deg_graph_transitive_reduction(graph: &mut Depsgraph) -> usize {
    let mut removed = 0;
    for target in 0..graph.operations.len() {
        for node in &mut graph.operations { node.custom_flags = 0; }
        graph.operations[target].custom_flags |= OP_VISITED;
        for rel in graph.inlinks(target) {
            let from = graph.relations[rel].from;
            tag_paths_recursive(graph, from);
        }
        let redundant: Vec<usize> = graph.inlinks(target).into_iter().filter(|&rel| {
            let from = graph.relations[rel].from;
            graph.operations[from].kind != NodeKind::TimeSource
                && graph.operations[from].custom_flags & OP_REACHABLE != 0
        }).collect();
        for rel in redundant { graph.relations[rel].alive = false; removed += 1; }
    }
    removed
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shadowed_direct_edge_removed() {
        let mut g = Depsgraph::default();
        let (a, b, c) = (g.add_node(Node::operation()), g.add_node(Node::operation()),
                         g.add_node(Node::operation()));
        g.add_relation(a, b); g.add_relation(b, c);
        let direct = g.add_relation(a, c);
        assert_eq!(deg_graph_transitive_reduction(&mut g), 1);
        assert!(!g.relations[direct].alive);
    }
    #[test]
    fn time_source_edge_kept_and_cycle_safe() {
        let mut g = Depsgraph::default();
        let (t, b, c) = (g.add_node(Node::time_source()), g.add_node(Node::operation()),
                         g.add_node(Node::operation()));
        g.add_relation(t, b); g.add_relation(b, c); g.add_relation(c, b);
        let direct = g.add_relation(t, c);
        deg_graph_transitive_reduction(&mut g);
        assert!(g.relations[direct].alive);
    }
}
