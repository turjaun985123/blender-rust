//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_node_runtime.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Runtime (non-DNA) data for node trees, nodes, sockets and panels:
//! topology caches, toposort, link indices, interface caches.
//! Omissions: lazy-function/SRNA/gizmo/eval-dependency payloads (held as
//! opaque presence flags), structure-type inferencing internals, and
//! pointer identity (ids are indices into the tree's node/socket lists).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_node_runtime.hh";
pub const ORIGINAL_LINES: u32 = 1191;
pub const STATUS: &str = "written-partial";


use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};

pub type NodeId = i32;
pub type SocketId = i32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum FieldSocketState { RequiresSingle = 0, CanBeField = 1, IsField = 2 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BNodeInternalLink { pub input_socket: SocketId, pub output_socket: SocketId }

/// Extracts a node's id (upstream `NodeIDGetter`).
pub struct NodeIDGetter;
impl NodeIDGetter { pub fn get(&self, node_id: NodeId) -> NodeId { node_id } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeLinkError { pub tooltip: String }

/// Stable key identifying a link by target node/socket/link index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeLinkKey { pub to_node_id: NodeId, pub input_socket_index: i32, pub input_link_index: i32 }
impl NodeLinkKey {
    pub fn new(to_node_id: NodeId, input_socket_index: i32, input_link_index: i32) -> Self {
        Self { to_node_id, input_socket_index, input_link_index }
    }
    pub fn hash(&self) -> u64 {
        let mut h = (self.to_node_id as u64).wrapping_mul(0x9e3779b97f4a7c15);
        h ^= (self.input_socket_index as u64).rotate_left(21);
        h ^= (self.input_link_index as u64).rotate_left(42);
        h
    }
    /// Find the link index in `links` matching this key, if present.
    pub fn try_find(&self, links: &[LinkRecord]) -> Option<usize> {
        links.iter().position(|l| l.to_node == self.to_node_id
            && l.to_socket_index == self.input_socket_index
            && l.index_in_input == self.input_link_index)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct LinkRecord {
    pub from_node: NodeId, pub to_node: NodeId,
    pub from_socket_index: i32, pub to_socket_index: i32,
    pub index_in_input: i32, pub muted: bool, pub available: bool,
}

#[derive(Clone, Debug, Default)]
pub struct LoggedZoneGraphs { pub graph_by_zone_id: HashMap<i32, String> }

#[derive(Default)]
pub struct BNodeTreeRuntime {
    pub changed_flag: u32,
    pub output_topology_hash: u32,
    pub runtime_flag: u8,
    pub is_updating: bool,
    pub previews_refresh_state: u32,
    pub logged_zone_graphs: Option<LoggedZoneGraphs>,
    pub has_execdata: bool,
    pub has_geometry_nodes_srna_data: bool,
    pub has_compositor_nodes_srna_data: bool,
    pub has_reference_lifetimes_info: bool,
    pub has_gizmo_propagation: bool,
    pub has_structure_type_interface: bool,
    pub inferenced_socket_usage: Vec<i32>,
    pub shader_node_errors: HashMap<NodeId, Vec<String>>,
    pub topology_cache_exists: bool,
    pub has_tree_zones: bool,
    pub invalid_zone_output_node_ids: HashSet<NodeId>,
    pub sockets_on_active_gizmo_paths: HashSet<SocketId>,
    pub has_eval_dependencies: bool,
    // Topology cache.
    pub nodes: Vec<NodeId>,
    pub nodes_by_id: HashMap<NodeId, usize>,
    pub nodes_by_type: HashMap<String, Vec<NodeId>>,
    pub links: Vec<LinkRecord>,
    pub sockets: Vec<SocketId>,
    pub input_sockets: Vec<SocketId>,
    pub output_sockets: Vec<SocketId>,
    pub toposort_left_to_right: Vec<NodeId>,
    pub toposort_right_to_left: Vec<NodeId>,
    pub group_nodes: Vec<NodeId>,
    pub has_available_link_cycle: bool,
    pub has_undefined_nodes_or_sockets: bool,
    pub group_output_node: Option<NodeId>,
    pub group_input_nodes: Vec<NodeId>,
    pub root_frames: Vec<NodeId>,
    // Interface cache.
    pub interface_inputs: Vec<String>,
    pub interface_outputs: Vec<String>,
    pub interface_items: Vec<String>,
}
impl BNodeTreeRuntime {
    pub fn topology_cache_is_available(&self) -> bool { self.topology_cache_exists }
    pub fn all_nodes(&self) -> &[NodeId] { &self.nodes }
    pub fn node_by_id(&self, id: NodeId) -> Option<usize> { self.nodes_by_id.get(&id).copied() }
    pub fn nodes_by_type(&self, type_name: &str) -> &[NodeId] {
        self.nodes_by_type.get(type_name).map(|v| v.as_slice()).unwrap_or(&[])
    }
    pub fn all_input_sockets(&self) -> &[SocketId] { &self.input_sockets }
    pub fn all_output_sockets(&self) -> &[SocketId] { &self.output_sockets }
    pub fn all_sockets(&self) -> &[SocketId] { &self.sockets }
    pub fn all_links(&self) -> &[LinkRecord] { &self.links }
    pub fn interface_input_index(&self, identifier: &str) -> Option<usize> {
        self.interface_inputs.iter().position(|s| s == identifier)
    }
    pub fn interface_output_index(&self, identifier: &str) -> Option<usize> {
        self.interface_outputs.iter().position(|s| s == identifier)
    }
    pub fn interface_item_index(&self, identifier: &str) -> Option<usize> {
        self.interface_items.iter().position(|s| s == identifier)
    }
    /// Rebuild id/type indices and toposort (Kahn) from node/link records.
    /// Sets `has_available_link_cycle` when the graph cannot be ordered.
    pub fn rebuild_topology(&mut self, node_types: &[(NodeId, &str)]) {
        self.nodes = node_types.iter().map(|(id, _)| *id).collect();
        self.nodes_by_id = self.nodes.iter().enumerate().map(|(i, id)| (*id, i)).collect();
        self.nodes_by_type.clear();
        for (id, t) in node_types { self.nodes_by_type.entry(t.to_string()).or_default().push(*id); }
        self.group_nodes = node_types.iter().filter(|(_, t)| t.contains("Group"))
            .map(|(id, _)| *id).collect();
        let mut indeg: HashMap<NodeId, usize> = self.nodes.iter().map(|id| (*id, 0)).collect();
        let mut adj: HashMap<NodeId, Vec<NodeId>> = HashMap::new();
        for l in self.links.iter().filter(|l| l.available && !l.muted) {
            adj.entry(l.from_node).or_default().push(l.to_node);
            *indeg.entry(l.to_node).or_insert(0) += 1;
        }
        let mut queue: Vec<NodeId> = self.nodes.iter().copied()
            .filter(|id| indeg.get(id).copied().unwrap_or(0) == 0).collect();
        let mut order = Vec::new();
        while let Some(n) = queue.pop() {
            order.push(n);
            for m in adj.get(&n).cloned().unwrap_or_default() {
                let d = indeg.entry(m).or_insert(0); *d = d.saturating_sub(1);
                if *d == 0 { queue.push(m); }
            }
        }
        self.has_available_link_cycle = order.len() != self.nodes.len();
        self.toposort_right_to_left = order.iter().rev().copied().collect();
        self.toposort_left_to_right = order;
        self.topology_cache_exists = true;
    }
    pub fn ensure_interface_cache(&mut self, inputs: Vec<String>, outputs: Vec<String>) {
        self.interface_items = inputs.iter().chain(outputs.iter()).cloned().collect();
        self.interface_inputs = inputs; self.interface_outputs = outputs;
    }
}

#[derive(Default)]
pub struct BNodeSocketRuntime {
    pub has_declaration: bool,
    pub changed_flag: u32,
    pub location: [f32; 2],
    pub directly_linked_links: Vec<usize>,
    pub directly_linked_sockets: Vec<SocketId>,
    pub logically_linked_sockets: Vec<SocketId>,
    pub logically_linked_skipped_sockets: Vec<SocketId>,
    pub owner_node: Option<NodeId>,
    pub internal_link_input: Option<SocketId>,
    pub index_in_node: i32,
    pub index_in_all_sockets: i32,
    pub index_in_inout_sockets: i32,
    pub field_state: Option<FieldSocketState>,
}
impl BNodeSocketRuntime {
    pub fn is_directly_linked(&self) -> bool { !self.directly_linked_links.is_empty() }
    pub fn is_logically_linked(&self) -> bool { !self.logically_linked_sockets.is_empty() }
    pub fn may_be_field(&self) -> bool {
        matches!(self.field_state, Some(FieldSocketState::CanBeField | FieldSocketState::IsField))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BNodePanelExtent { pub min_y: f32, pub max_y: f32 }
impl BNodePanelExtent { pub fn height(&self) -> f32 { self.max_y - self.min_y } }

#[derive(Default)]
pub struct BNodePanelRuntime {
    pub fill_node_end: bool,
    pub header_center_y: Option<f32>,
    pub content_extent: Option<BNodePanelExtent>,
    pub input_socket: Option<SocketId>,
    pub collapsed: bool,
}
impl BNodePanelRuntime {
    pub fn is_collapsed(&self) -> bool { self.collapsed }
    pub fn has_visible_content(&self) -> bool { !self.collapsed && self.content_extent.is_some() }
}

#[derive(Default)]
pub struct BNodeRuntime {
    pub changed_flag: u32,
    pub need_exec: u8,
    pub original: Option<NodeId>,
    pub iter_flag: i8,
    pub update: i32,
    pub anim_ofsx: f32,
    pub internal_links: Vec<BNodeInternalLink>,
    pub index_in_tree: i32,
    pub forward_compatible_versioning_done: bool,
    pub is_dangling_reroute: bool,
    pub inputs: Vec<SocketId>,
    pub outputs: Vec<SocketId>,
    pub inputs_by_identifier: HashMap<String, SocketId>,
    pub outputs_by_identifier: HashMap<String, SocketId>,
    pub has_available_linked_inputs: bool,
    pub has_available_linked_outputs: bool,
    pub direct_children_in_frame: Vec<NodeId>,
    pub owner_tree_present: bool,
    pub toposort_left_to_right_index: i32,
    pub toposort_right_to_left_index: i32,
    pub panels: Vec<BNodePanelRuntime>,
    pub type_name: String,
    pub name: String,
    pub label: String,
    pub muted: bool,
    pub selected: bool,
}
impl BNodeRuntime {
    pub fn label_or_name(&self) -> &str { if self.label.is_empty() { &self.name } else { &self.label } }
    pub fn is_muted(&self) -> bool { self.muted }
    pub fn is_selected(&self) -> bool { self.selected }
    pub fn is_reroute(&self) -> bool { self.type_name == "NodeReroute" }
    pub fn is_frame(&self) -> bool { self.type_name == "NodeFrame" }
    pub fn is_group(&self) -> bool { self.type_name.contains("Group") }
    pub fn is_group_input(&self) -> bool { self.type_name.ends_with("GroupInput") }
    pub fn is_group_output(&self) -> bool { self.type_name.ends_with("GroupOutput") }
    pub fn is_undefined(&self) -> bool { self.type_name.is_empty() }
    pub fn is_type(&self, t: &str) -> bool { self.type_name == t }
    pub fn input_by_identifier(&self, id: &str) -> Option<SocketId> {
        self.inputs_by_identifier.get(id).copied()
    }
    pub fn output_by_identifier(&self, id: &str) -> Option<SocketId> {
        self.outputs_by_identifier.get(id).copied()
    }
    pub fn input_socket(&self, index: usize) -> Option<SocketId> { self.inputs.get(index).copied() }
    pub fn output_socket(&self, index: usize) -> Option<SocketId> { self.outputs.get(index).copied() }
}

/// RAII guard allowing use of outdated runtime info (ref-counted upstream).
pub struct AllowUsingOutdatedInfo { counter: std::sync::Arc<AtomicUsize> }
impl AllowUsingOutdatedInfo {
    pub fn new(counter: std::sync::Arc<AtomicUsize>) -> Self {
        counter.fetch_add(1, Ordering::SeqCst); Self { counter }
    }
    pub fn is_allowed(counter: &AtomicUsize) -> bool { counter.load(Ordering::SeqCst) > 0 }
}
impl Drop for AllowUsingOutdatedInfo {
    fn drop(&mut self) { self.counter.fetch_sub(1, Ordering::SeqCst); }
}

/// Preprocess a geometry node tree before evaluation: rebuild topology.
pub fn preprocess_geometry_node_tree_for_evaluation(
    runtime: &mut BNodeTreeRuntime, node_types: &[(NodeId, &str)]) {
    runtime.rebuild_topology(node_types);
}
#[cfg(test)]
mod tests { use super::*; #[test] fn toposort_and_cycle() {
    let mut rt = BNodeTreeRuntime::default();
    rt.links = vec![LinkRecord { from_node: 1, to_node: 2, available: true, ..Default::default() }];
    rt.rebuild_topology(&[(1, "A"), (2, "B")]);
    assert!(!rt.has_available_link_cycle);
    assert_eq!(rt.toposort_left_to_right.len(), 2);
    rt.links.push(LinkRecord { from_node: 2, to_node: 1, available: true, ..Default::default() });
    rt.rebuild_topology(&[(1, "A"), (2, "B")]);
    assert!(rt.has_available_link_cycle);
} }
