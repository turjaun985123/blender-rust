//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_registry.hh` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_registry.hh";
pub const ORIGINAL_LINES: usize = 26;
pub const STATUS: &str = "written";

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// Identifier of a main database (stands in for a `Main *`).
pub type MainId = u64;
/// Identifier of a dependency graph.
pub type GraphId = u64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepsgraphRef {
    pub graph: GraphId,
    pub bmain: MainId,
}

/// Registry mapping each main database to its live graphs, preserving
/// registration order. The upstream version keeps a boxed set per main so
/// a handed-out span stays stable while other mains come and go; here
/// lookups return an owned snapshot, which gives the same guarantee.
#[derive(Debug, Default)]
pub struct GraphRegistry {
    map: HashMap<MainId, Vec<GraphId>>,
}

impl GraphRegistry {
    pub fn new() -> Self { Self::default() }

    /// Register a graph. Registering the same graph twice is a caller bug
    /// upstream (`add_new` asserts); here it is ignored and reported.
    pub fn register_graph(&mut self, graph: &DepsgraphRef) -> bool {
        let entry = self.map.entry(graph.bmain).or_default();
        if entry.contains(&graph.graph) { return false; }
        entry.push(graph.graph);
        true
    }

    /// Remove a graph; drop the main entry when its last graph goes away.
    pub fn unregister_graph(&mut self, graph: &DepsgraphRef) -> bool {
        let Some(entry) = self.map.get_mut(&graph.bmain) else { return false };
        let before = entry.len();
        entry.retain(|g| *g != graph.graph);
        let removed = entry.len() != before;
        if entry.is_empty() { self.map.remove(&graph.bmain); }
        removed
    }

    pub fn get_all_registered_graphs(&self, bmain: MainId) -> Vec<GraphId> {
        self.map.get(&bmain).cloned().unwrap_or_default()
    }
    pub fn main_count(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
}

/// Process-wide registry, mirroring the upstream static instance.
pub fn global_registry() -> &'static Mutex<GraphRegistry> {
    static REGISTRY: OnceLock<Mutex<GraphRegistry>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(GraphRegistry::new()))
}
pub fn register_graph(graph: &DepsgraphRef) -> bool {
    global_registry().lock().unwrap().register_graph(graph)
}
pub fn unregister_graph(graph: &DepsgraphRef) -> bool {
    global_registry().lock().unwrap().unregister_graph(graph)
}
pub fn get_all_registered_graphs(bmain: MainId) -> Vec<GraphId> {
    global_registry().lock().unwrap().get_all_registered_graphs(bmain)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn register_and_unregister() {
        let mut r = GraphRegistry::new();
        let a = DepsgraphRef { graph: 1, bmain: 10 };
        let b = DepsgraphRef { graph: 2, bmain: 10 };
        assert!(r.register_graph(&a));
        assert!(!r.register_graph(&a));
        assert!(r.register_graph(&b));
        assert_eq!(r.get_all_registered_graphs(10), vec![1, 2]);
        assert!(r.get_all_registered_graphs(99).is_empty());
        assert!(r.unregister_graph(&a));
        assert_eq!(r.get_all_registered_graphs(10), vec![2]);
        assert!(r.unregister_graph(&b));
        assert!(r.is_empty());
        assert!(!r.unregister_graph(&b));
    }
}
