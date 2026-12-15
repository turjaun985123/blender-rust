//! Dependency-cycle detection and solving. Iterative DFS over
//! operation nodes; when a back-edge is found, one relation on the
//! cycle is marked cyclic (preferring non-godmode relations),
//! matching the upstream "sacrifice a relation" strategy.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_cycle.cc";
pub const ORIGINAL_LINES: usize = 221;
pub const STATUS: &str = "written-partial: CLOG warning emission replaced by returned cycle reports; graph model is local index-based operations/relations";

pub const RELATION_FLAG_CYCLIC: u32 = 1 << 0;
pub const RELATION_FLAG_NO_FLUSH: u32 = 1 << 1;
pub const RELATION_FLAG_FLUSH_USER_EDIT_ONLY: u32 = 1 << 2;
pub const RELATION_FLAG_GODMODE: u32 = 1 << 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
enum VisitedState {
    NotVisited = 0,
    Visited = 1,
    InStack = 2,
}

/// Packed per-node traversal state, mirroring the upstream
/// custom_flags layout: low 2 bits state, rest child counter.
#[derive(Clone, Copy, Debug, Default)]
struct NodeFlags(i32);

impl NodeFlags {
    fn state(self) -> VisitedState {
        match self.0 & 0x3 {
            1 => VisitedState::Visited,
            2 => VisitedState::InStack,
            _ => VisitedState::NotVisited,
        }
    }
    fn set_state(&mut self, state: VisitedState) {
        self.0 = (self.0 & !0x3) | state as i32;
    }
    fn num_visited_children(self) -> usize {
        (self.0 >> 2).max(0) as usize
    }
    fn set_num_visited_children(&mut self, n: usize) {
        self.0 = (self.0 & 0x3) | ((n as i32) << 2);
    }
}

#[derive(Clone, Debug)]
pub struct Relation {
    pub from: usize,
    pub to: usize,
    pub name: String,
    pub flag: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Depsgraph {
    pub operations: Vec<String>,
    pub relations: Vec<Relation>,
}

impl Depsgraph {
    pub fn add_operation(&mut self, name: impl Into<String>) -> usize {
        self.operations.push(name.into());
        self.operations.len() - 1
    }
    pub fn add_relation(&mut self, from: usize, to: usize, name: impl Into<String>, flag: u32) {
        self.relations.push(Relation { from, to, name: name.into(), flag });
    }
    fn outlinks(&self, node: usize) -> Vec<usize> {
        self.relations
            .iter()
            .enumerate()
            .filter(|(_, r)| r.from == node)
            .map(|(i, _)| i)
            .collect()
    }
    fn has_inlinks(&self, node: usize) -> bool {
        self.relations.iter().any(|r| r.to == node)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CycleReport {
    /// Human-readable cycle description, upstream-style.
    pub description: String,
    /// Index of the relation marked cyclic.
    pub sacrificed_relation: usize,
}

struct StackEntry {
    node: usize,
    /// Index of the parent entry in the traversal stack.
    from: Option<usize>,
    via_relation: Option<usize>,
}

fn check_relation_can_murder(relation: &Relation) -> bool {
    relation.flag & RELATION_FLAG_GODMODE == 0
}

/// Pick a relation to sacrifice: the closing relation if allowed,
/// otherwise walk the cycle looking for a sacrificable one, and
/// fall back to the closing relation (all-godmode cycle).
fn select_relation_to_murder(
    graph: &Depsgraph,
    closing: usize,
    stack: &[StackEntry],
    cycle_start: usize,
) -> usize {
    if check_relation_can_murder(&graph.relations[closing]) {
        return closing;
    }
    let to_node = graph.relations[closing].to;
    let mut current = cycle_start;
    while stack[current].node != to_node {
        if let Some(via) = stack[current].via_relation {
            if check_relation_can_murder(&graph.relations[via]) {
                return via;
            }
        }
        match stack[current].from {
            Some(parent) => current = parent,
            None => break,
        }
    }
    closing
}

struct Solver<'a> {
    graph: &'a mut Depsgraph,
    flags: Vec<NodeFlags>,
    stack: Vec<StackEntry>,
    reports: Vec<CycleReport>,
}

impl Solver<'_> {
    fn schedule(&mut self, node: usize) {
        self.stack.push(StackEntry { node, from: None, via_relation: None });
        self.flags[node].set_state(VisitedState::InStack);
    }

    fn schedule_leaf_nodes(&mut self) {
        for node in 0..self.graph.operations.len() {
            self.flags[node] = NodeFlags::default();
            if self.graph.has_inlinks(node) {
                self.flags[node].set_state(VisitedState::NotVisited);
            } else {
                self.schedule(node);
            }
        }
    }

    fn schedule_non_checked_node(&mut self) -> bool {
        for node in 0..self.graph.operations.len() {
            if self.flags[node].state() == VisitedState::NotVisited {
                self.schedule(node);
                return true;
            }
        }
        false
    }

    fn describe_cycle(&self, entry_idx: usize, closing: usize) -> String {
        let rel = &self.graph.relations[closing];
        let node = self.stack[entry_idx].node;
        let mut text = format!(
            "  {} depends on\n  {} via '{}'\n",
            self.graph.operations[rel.to], self.graph.operations[node], rel.name
        );
        let mut current = entry_idx;
        while self.stack[current].node != rel.to {
            let Some(parent) = self.stack[current].from else { break };
            let via = self.stack[current].via_relation.expect("non-root entry has relation");
            text.push_str(&format!(
                "  {} via '{}'\n",
                self.graph.operations[self.stack[parent].node], self.graph.relations[via].name
            ));
            current = parent;
        }
        text
    }

    fn solve_cycles(&mut self) {
        while let Some(entry_idx) = self.stack.len().checked_sub(1) {
            let node = self.stack[entry_idx].node;
            let outlinks = self.graph.outlinks(node);
            let start = self.flags[node].num_visited_children();
            let mut all_traversed = true;
            for i in start..outlinks.len() {
                let rel_idx = outlinks[i];
                let to = self.graph.relations[rel_idx].to;
                if to >= self.graph.operations.len() {
                    continue;
                }
                match self.flags[to].state() {
                    VisitedState::InStack => {
                        let description = self.describe_cycle(entry_idx, rel_idx);
                        let sacrificed =
                            select_relation_to_murder(self.graph, rel_idx, &self.stack, entry_idx);
                        self.graph.relations[sacrificed].flag |= RELATION_FLAG_CYCLIC;
                        self.reports.push(CycleReport {
                            description,
                            sacrificed_relation: sacrificed,
                        });
                    }
                    VisitedState::NotVisited => {
                        self.flags[node].set_num_visited_children(i);
                        self.flags[node].set_state(VisitedState::InStack);
                        self.stack.push(StackEntry {
                            node: to,
                            from: Some(entry_idx),
                            via_relation: Some(rel_idx),
                        });
                        self.flags[to].set_state(VisitedState::InStack);
                        all_traversed = false;
                        break;
                    }
                    VisitedState::Visited => {}
                }
            }
            if all_traversed {
                self.flags[node].set_state(VisitedState::Visited);
                self.stack.pop();
            }
        }
    }
}

/// Detect cycles, mark one relation per cycle as cyclic, and
/// return a report per detected cycle.
pub fn deg_graph_detect_cycles(graph: &mut Depsgraph) -> Vec<CycleReport> {
    let mut solver = Solver {
        flags: vec![NodeFlags::default(); graph.operations.len()],
        graph,
        stack: Vec::new(),
        reports: Vec::new(),
    };
    solver.schedule_leaf_nodes();
    solver.solve_cycles();
    while solver.schedule_non_checked_node() {
        solver.solve_cycles();
    }
    solver.reports
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acyclic_graph_has_no_cycles() {
        let mut g = Depsgraph::default();
        let a = g.add_operation("a");
        let b = g.add_operation("b");
        g.add_relation(a, b, "ab", 0);
        assert!(deg_graph_detect_cycles(&mut g).is_empty());
        assert_eq!(g.relations[0].flag & RELATION_FLAG_CYCLIC, 0);
    }

    #[test]
    fn closed_loop_is_solved() {
        let mut g = Depsgraph::default();
        let a = g.add_operation("a");
        let b = g.add_operation("b");
        let c = g.add_operation("c");
        g.add_relation(a, b, "ab", 0);
        g.add_relation(b, c, "bc", 0);
        g.add_relation(c, a, "ca", 0);
        let reports = deg_graph_detect_cycles(&mut g);
        assert_eq!(reports.len(), 1);
        assert!(reports[0].description.contains("depends on"));
        assert_ne!(g.relations[reports[0].sacrificed_relation].flag & RELATION_FLAG_CYCLIC, 0);
    }

    #[test]
    fn godmode_relation_is_spared_when_possible() {
        let mut g = Depsgraph::default();
        let a = g.add_operation("a");
        let b = g.add_operation("b");
        g.add_relation(a, b, "ab", 0);
        // Closing edge is godmode; the other edge must be sacrificed.
        g.add_relation(b, a, "ba", RELATION_FLAG_GODMODE);
        let reports = deg_graph_detect_cycles(&mut g);
        assert_eq!(reports.len(), 1);
        assert_eq!(g.relations[1].flag & RELATION_FLAG_CYCLIC, 0);
        assert_ne!(g.relations[0].flag & RELATION_FLAG_CYCLIC, 0);
    }

    #[test]
    fn self_loop_detected() {
        let mut g = Depsgraph::default();
        let a = g.add_operation("a");
        g.add_relation(a, a, "aa", 0);
        assert_eq!(deg_graph_detect_cycles(&mut g).len(), 1);
    }
}
