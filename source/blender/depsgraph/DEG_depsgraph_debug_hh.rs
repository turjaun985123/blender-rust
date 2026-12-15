//! Debug/inspection API: flags, naming, simple stats, dot export,
//! comparison, consistency checks and recalc-flag stringification,
//! over a local index-based graph model.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/DEG_depsgraph_debug.hh";
pub const ORIGINAL_LINES: usize = 83;
pub const STATUS: &str = "written-partial: gnuplot file output and Main/Scene/ViewLayer relation validation against live DNA omitted; stats/dot/compare/consistency/stringify implemented on local graph model";

// Recalc flag bits (verified against DNA_ID.h).
pub const ID_RECALC_TRANSFORM: u32 = 1 << 0;
pub const ID_RECALC_GEOMETRY: u32 = 1 << 1;
pub const ID_RECALC_ANIMATION: u32 = 1 << 2;
pub const ID_RECALC_PSYS_REDO: u32 = 1 << 3;
pub const ID_RECALC_PSYS_RESET: u32 = 1 << 4;
pub const ID_RECALC_PSYS_CHILD: u32 = 1 << 5;
pub const ID_RECALC_PSYS_PHYS: u32 = 1 << 6;
pub const ID_RECALC_SHADING: u32 = 1 << 7;
pub const ID_RECALC_SELECT: u32 = 1 << 9;
pub const ID_RECALC_BASE_FLAGS: u32 = 1 << 10;
pub const ID_RECALC_POINT_CACHE: u32 = 1 << 11;
pub const ID_RECALC_EDITORS: u32 = 1 << 12;
pub const ID_RECALC_SYNC_TO_EVAL: u32 = 1 << 13;
pub const ID_RECALC_SEQUENCER_STRIPS: u32 = 1 << 14;
pub const ID_RECALC_FRAME_CHANGE: u32 = 1 << 15;
pub const ID_RECALC_AUDIO: u32 = 1 << 20;
pub const ID_RECALC_PARAMETERS: u32 = 1 << 21;
pub const ID_RECALC_SOURCE: u32 = 1 << 23;
pub const ID_RECALC_TAG_FOR_UNDO: u32 = 1 << 24;
pub const ID_RECALC_NTREE_OUTPUT: u32 = 1 << 25;
pub const ID_RECALC_HIERARCHY: u32 = 1 << 26;
pub const ID_RECALC_COMPOSITOR: u32 = 1 << 27;
pub const ID_RECALC_DYNAMIC_OVERRIDE: u32 = 1 << 28;

const RECALC_NAMES: &[(u32, &str)] = &[
    (ID_RECALC_TRANSFORM, "TRANSFORM"),
    (ID_RECALC_GEOMETRY, "GEOMETRY"),
    (ID_RECALC_ANIMATION, "ANIMATION"),
    (ID_RECALC_PSYS_REDO, "PSYS_REDO"),
    (ID_RECALC_PSYS_RESET, "PSYS_RESET"),
    (ID_RECALC_PSYS_CHILD, "PSYS_CHILD"),
    (ID_RECALC_PSYS_PHYS, "PSYS_PHYS"),
    (ID_RECALC_SHADING, "SHADING"),
    (ID_RECALC_SELECT, "SELECT"),
    (ID_RECALC_BASE_FLAGS, "BASE_FLAGS"),
    (ID_RECALC_POINT_CACHE, "POINT_CACHE"),
    (ID_RECALC_EDITORS, "EDITORS"),
    (ID_RECALC_SYNC_TO_EVAL, "SYNC_TO_EVAL"),
    (ID_RECALC_SEQUENCER_STRIPS, "SEQUENCER_STRIPS"),
    (ID_RECALC_FRAME_CHANGE, "FRAME_CHANGE"),
    (ID_RECALC_AUDIO, "AUDIO"),
    (ID_RECALC_PARAMETERS, "PARAMETERS"),
    (ID_RECALC_SOURCE, "SOURCE"),
    (ID_RECALC_TAG_FOR_UNDO, "TAG_FOR_UNDO"),
    (ID_RECALC_NTREE_OUTPUT, "NTREE_OUTPUT"),
    (ID_RECALC_HIERARCHY, "HIERARCHY"),
    (ID_RECALC_COMPOSITOR, "COMPOSITOR"),
    (ID_RECALC_DYNAMIC_OVERRIDE, "DYNAMIC_OVERRIDE"),
];

/// Human-readable recalc mask; zero renders as `NONE`, unknown bits
/// are reported numerically so nothing is silently dropped.
pub fn stringify_recalc_flags(flags: u32) -> String {
    if flags == 0 {
        return "NONE".to_string();
    }
    let mut parts: Vec<String> = Vec::new();
    let mut known = 0u32;
    for &(bit, name) in RECALC_NAMES {
        if flags & bit != 0 {
            parts.push(name.to_string());
            known |= bit;
        }
    }
    let unknown = flags & !known;
    if unknown != 0 {
        parts.push(format!("UNKNOWN(0x{unknown:x})"));
    }
    parts.join(", ")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Outer,
    Operation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugNode {
    pub name: String,
    pub kind: NodeKind,
    pub needs_update: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Depsgraph {
    pub debug_flags: i32,
    pub debug_name: String,
    pub nodes: Vec<DebugNode>,
    /// Directed relations as (from, to) node indices.
    pub relations: Vec<(usize, usize)>,
}

impl Depsgraph {
    pub fn add_node(&mut self, name: impl Into<String>, kind: NodeKind) -> usize {
        self.nodes.push(DebugNode { name: name.into(), kind, needs_update: false });
        self.nodes.len() - 1
    }
    pub fn add_relation(&mut self, from: usize, to: usize) {
        self.relations.push((from, to));
    }
}

pub fn debug_flags_set(graph: &mut Depsgraph, flags: i32) {
    graph.debug_flags = flags;
}
pub fn debug_flags_get(graph: &Depsgraph) -> i32 {
    graph.debug_flags
}
pub fn debug_name_set(graph: &mut Depsgraph, name: &str) {
    graph.debug_name = name.to_string();
}
pub fn debug_name_get(graph: &Depsgraph) -> &str {
    &graph.debug_name
}

/// (outer nodes, operation nodes, relations between operations).
pub fn stats_simple(graph: &Depsgraph) -> (usize, usize, usize) {
    let outer = graph.nodes.iter().filter(|n| n.kind == NodeKind::Outer).count();
    let operations = graph.nodes.iter().filter(|n| n.kind == NodeKind::Operation).count();
    let relations = graph
        .relations
        .iter()
        .filter(|&&(f, t)| {
            graph.nodes.get(f).is_some_and(|n| n.kind == NodeKind::Operation)
                && graph.nodes.get(t).is_some_and(|n| n.kind == NodeKind::Operation)
        })
        .count();
    (outer, operations, relations)
}

fn dot_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Graphviz dot rendering with the given label.
pub fn debug_graph_to_dot(graph: &Depsgraph, label: &str) -> String {
    let mut out = String::from("digraph depsgraph {\n");
    out.push_str(&format!("  label=\"{}\";\n", dot_escape(label)));
    for (i, node) in graph.nodes.iter().enumerate() {
        let shape = match node.kind {
            NodeKind::Outer => "box",
            NodeKind::Operation => "ellipse",
        };
        out.push_str(&format!(
            "  n{i} [label=\"{}\", shape={shape}];\n",
            dot_escape(&node.name)
        ));
    }
    for &(f, t) in &graph.relations {
        if f < graph.nodes.len() && t < graph.nodes.len() {
            out.push_str(&format!("  n{f} -> n{t};\n"));
        }
    }
    out.push_str("}\n");
    out
}

/// Structural equality: same node names/kinds in order and same
/// relation multiset (order-insensitive).
pub fn debug_compare(a: &Depsgraph, b: &Depsgraph) -> bool {
    if a.nodes.len() != b.nodes.len() {
        return false;
    }
    if a.nodes.iter().zip(&b.nodes).any(|(x, y)| x.name != y.name || x.kind != y.kind) {
        return false;
    }
    let mut ra = a.relations.clone();
    let mut rb = b.relations.clone();
    ra.sort_unstable();
    rb.sort_unstable();
    ra == rb
}

/// Consistency: relation endpoints in range, no self-relations on
/// outer nodes, and every operation reachable relation is acyclic
/// enough that a topological order exists over operations.
pub fn debug_consistency_check(graph: &Depsgraph) -> bool {
    let n = graph.nodes.len();
    if graph.relations.iter().any(|&(f, t)| f >= n || t >= n) {
        return false;
    }
    // Kahn topological check over all nodes.
    let mut indegree = vec![0usize; n];
    let mut outgoing: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(f, t) in &graph.relations {
        outgoing[f].push(t);
        indegree[t] += 1;
    }
    let mut stack: Vec<usize> = (0..n).filter(|&i| indegree[i] == 0).collect();
    let mut seen = 0usize;
    while let Some(v) = stack.pop() {
        seen += 1;
        for &w in &outgoing[v] {
            indegree[w] -= 1;
            if indegree[w] == 0 {
                stack.push(w);
            }
        }
    }
    seen == n
}

/// Relations are up to date when nothing is tagged for update.
pub fn debug_graph_relations_validate(graph: &Depsgraph) -> bool {
    debug_consistency_check(graph) && graph.nodes.iter().all(|n| !n.needs_update)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Depsgraph {
        let mut g = Depsgraph::default();
        let outer = g.add_node("Object", NodeKind::Outer);
        let a = g.add_node("transform", NodeKind::Operation);
        let b = g.add_node("geometry", NodeKind::Operation);
        g.add_relation(outer, a);
        g.add_relation(a, b);
        g
    }

    #[test]
    fn flags_and_name_round_trip() {
        let mut g = sample();
        debug_flags_set(&mut g, 0b101);
        debug_name_set(&mut g, "viewport");
        assert_eq!(debug_flags_get(&g), 0b101);
        assert_eq!(debug_name_get(&g), "viewport");
    }

    #[test]
    fn stats_counts_operation_relations_only() {
        assert_eq!(stats_simple(&sample()), (1, 2, 1));
    }

    #[test]
    fn dot_contains_nodes_and_edges() {
        let dot = debug_graph_to_dot(&sample(), "lbl");
        assert!(dot.contains("label=\"lbl\""));
        assert!(dot.contains("n1 -> n2"));
    }

    #[test]
    fn compare_and_consistency() {
        let g = sample();
        assert!(debug_compare(&g, &g.clone()));
        assert!(debug_consistency_check(&g));
        assert!(debug_graph_relations_validate(&g));
        let mut cyclic = sample();
        cyclic.add_relation(2, 1);
        assert!(!debug_consistency_check(&cyclic));
        let mut tagged = sample();
        tagged.nodes[1].needs_update = true;
        assert!(!debug_graph_relations_validate(&tagged));
    }

    #[test]
    fn stringify_recalc() {
        assert_eq!(stringify_recalc_flags(0), "NONE");
        assert_eq!(
            stringify_recalc_flags(ID_RECALC_GEOMETRY | ID_RECALC_SHADING),
            "GEOMETRY, SHADING"
        );
        assert!(stringify_recalc_flags(1 << 8).contains("UNKNOWN"));
    }
}
