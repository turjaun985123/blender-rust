//! Rust port of upstream Blender file `source/blender/blenlib/BLI_dot_export_fwd.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Forward declarations for the Graphviz DOT exporter (`blender::dot_export`).
//! Rust needs no forward declarations, so each declared class becomes an
//! opaque marker type that downstream modules can name in signatures
//! before the full definitions (in `BLI_dot_export.hh`) are ported.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_dot_export_fwd.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 20;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The `blender::dot_export` namespace, as a module.
pub mod dot_export {
    macro_rules! opaque {
        ($name:ident, $doc:literal) => {
            #[doc = $doc]
            #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
            pub struct $name {
                _private: (),
            }
            impl $name {
                /// Placeholder value until the full type is ported.
                pub const PLACEHOLDER: Self = Self { _private: () };
            }
        };
    }
    opaque!(Graph, "Base graph type (forward-declared upstream).");
    opaque!(DirectedGraph, "Directed graph (forward-declared upstream).");
    opaque!(UndirectedGraph, "Undirected graph (forward-declared upstream).");
    opaque!(Node, "Graph node (forward-declared upstream).");
    opaque!(NodePort, "Node port for edge endpoints (forward-declared upstream).");
    opaque!(DirectedEdge, "Directed edge (forward-declared upstream).");
    opaque!(UndirectedEdge, "Undirected edge (forward-declared upstream).");
    opaque!(Cluster, "Node cluster / subgraph (forward-declared upstream).");
}

pub use dot_export::{
    Cluster, DirectedEdge, DirectedGraph, Graph, Node, NodePort, UndirectedEdge,
    UndirectedGraph,
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forward_declared_types_exist() {
        let _ = Graph::PLACEHOLDER;
        let _ = DirectedGraph::PLACEHOLDER;
        let _ = UndirectedGraph::PLACEHOLDER;
        let _ = Node::PLACEHOLDER;
        let _ = NodePort::PLACEHOLDER;
        let _ = DirectedEdge::PLACEHOLDER;
        let _ = UndirectedEdge::PLACEHOLDER;
        let _ = Cluster::PLACEHOLDER;
        assert_eq!(Node::default(), Node::PLACEHOLDER);
    }
}
