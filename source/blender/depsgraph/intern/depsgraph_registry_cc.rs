//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_registry.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_registry.cc";
pub const ORIGINAL_LINES: usize = 75;
pub const STATUS: &str = "written";

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub type MainId = u64;
pub type GraphId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Depsgraph {
    pub id: GraphId,
    pub bmain: MainId,
}

/// Per-main ordered set of graphs. Upstream boxes each set so spans handed
/// out for one main are not invalidated by edits to another main; owned
/// snapshots returned here provide the same stability.
#[derive(Debug, Default)]
struct GraphSet {
    graphs: Vec<GraphId>,
}
impl GraphSet {
    fn add_new(&mut self, graph: GraphId) -> bool {
        if self.graphs.contains(&graph) { return false; }
        self.graphs.push(graph);
        true
    }
    fn remove(&mut self, graph: GraphId) -> bool {
        let n = self.graphs.len();
        self.graphs.retain(|g| *g != graph);
        self.graphs.len() != n
    }
    fn is_empty(&self) -> bool { self.graphs.is_empty() }
}

#[derive(Debug, Default)]
pub struct GraphRegistry {
    map: HashMap<MainId, Box<GraphSet>>,
}
impl GraphRegistry {
    pub fn register(&mut self, graph: &Depsgraph) -> bool {
        self.map.entry(graph.bmain).or_default().add_new(graph.id)
    }
    pub fn unregister(&mut self, graph: &Depsgraph) -> bool {
        let Some(set) = self.map.get_mut(&graph.bmain) else { return false };
        let removed = set.remove(graph.id);
        if set.is_empty() { self.map.remove(&graph.bmain); }
        removed
    }
    pub fn graphs_for(&self, bmain: MainId) -> Vec<GraphId> {
        self.map.get(&bmain).map(|s| s.graphs.clone()).unwrap_or_default()
    }
    pub fn total_graphs(&self) -> usize {
        self.map.values().map(|s| s.graphs.len()).sum()
    }
}

fn registry() -> &'static Mutex<GraphRegistry> {
    static REG: OnceLock<Mutex<GraphRegistry>> = OnceLock::new();
    REG.get_or_init(|| Mutex::new(GraphRegistry::default()))
}
/// Threads may register graphs for different mains concurrently; the lock
/// serialises the map itself, matching the upstream mutex.
pub fn register_graph(graph: &Depsgraph) -> bool {
    registry().lock().unwrap().register(graph)
}
pub fn unregister_graph(graph: &Depsgraph) -> bool {
    registry().lock().unwrap().unregister(graph)
}
pub fn get_all_registered_graphs(bmain: MainId) -> Vec<GraphId> {
    registry().lock().unwrap().graphs_for(bmain)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mains_are_independent() {
        let mut r = GraphRegistry::default();
        r.register(&Depsgraph { id: 1, bmain: 1 });
        r.register(&Depsgraph { id: 2, bmain: 2 });
        r.register(&Depsgraph { id: 3, bmain: 1 });
        assert_eq!(r.graphs_for(1), vec![1, 3]);
        assert_eq!(r.total_graphs(), 3);
        r.unregister(&Depsgraph { id: 2, bmain: 2 });
        assert!(r.graphs_for(2).is_empty());
        assert_eq!(r.graphs_for(1), vec![1, 3]);
    }
}
