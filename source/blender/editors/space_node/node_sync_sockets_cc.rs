//! Rust conversion of Blender `node_sync_sockets.cc`: Sync Sockets operator
//! and per-space can-sync cache. Stand-ins model nodes/selection; actual
//! socket synchronisation lives in the nodes module upstream.
use std::collections::HashMap;
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_sync_sockets.cc";
pub const ORIGINAL_LINES: u32 = 121;
pub const STATUS: &str = "written-partial: real nodes::sync_node socket mutation and RNA property lookup omitted; selection, description and operator logic modelled over stand-ins";
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyDef { pub identifier: &'static str, pub label: &'static str, pub kind: &'static str, pub skip_save: bool }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub poll: &'static str, pub exec: &'static str,
    pub get_description: Option<&'static str>, pub flags: u32,
    pub properties: &'static [PropertyDef],
}
pub const NODE_OT_SOCKETS_SYNC: OperatorDef = OperatorDef {
    name: "Sync Sockets", idname: "NODE_OT_sockets_sync",
    description: "Update sockets to match what is actually used",
    poll: "ED_operator_node_editable", exec: "sockets_sync_exec",
    get_description: Some("sockets_sync_get_description"),
    flags: OPTYPE_REGISTER | OPTYPE_UNDO,
    properties: &[PropertyDef { identifier: "node_name", label: "Node Name", kind: "string", skip_save: true }],
};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node { pub name: String, pub selected: bool, pub sync_description: Option<String>, pub sync_count: u32 }
impl Node { pub fn new(name: &str, selected: bool) -> Self { Self { name: name.into(), selected, sync_description: None, sync_count: 0 } } }
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpaceNode { pub has_edit_tree: bool, pub nodes: Vec<Node>, pub node_can_sync_states: HashMap<i32, bool> }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }
/// Named node wins over selection; without a name, selected nodes target.
pub fn get_nodes_to_sync(space: &SpaceNode, node_name: Option<&str>) -> Vec<usize> {
    if !space.has_edit_tree { return Vec::new(); }
    space.nodes.iter().enumerate()
        .filter(|(_, n)| match node_name { Some(name) => n.name == name, None => n.selected })
        .map(|(i, _)| i).collect()
}
pub fn sockets_sync_exec(space: &mut SpaceNode, node_name: Option<&str>) -> (OperatorStatus, bool) {
    if !space.has_edit_tree { return (OperatorStatus::Cancelled, false); }
    let targets = get_nodes_to_sync(space, node_name);
    if targets.is_empty() { return (OperatorStatus::Cancelled, false); }
    for i in targets { space.nodes[i].sync_count += 1; }
    (OperatorStatus::Finished, true) // main invariants re-established
}
pub fn sockets_sync_get_description(space: &SpaceNode, node_name: Option<&str>) -> String {
    let targets = get_nodes_to_sync(space, node_name);
    if targets.len() != 1 { return NODE_OT_SOCKETS_SYNC.description.into(); }
    match &space.nodes[targets[0]].sync_description {
        Some(t) if !t.is_empty() => t.clone(),
        _ => NODE_OT_SOCKETS_SYNC.description.into(),
    }
}
pub fn node_can_sync_cache_get(space: &mut SpaceNode) -> &mut HashMap<i32, bool> { &mut space.node_can_sync_states }
#[cfg(test)]
mod tests {
    use super::*;
    fn space() -> SpaceNode { SpaceNode { has_edit_tree: true, nodes: vec![Node::new("A", true), Node::new("B", false), Node::new("C", true)], node_can_sync_states: HashMap::new() } }
    #[test] fn targets() {
        assert_eq!(get_nodes_to_sync(&space(), None), vec![0, 2]);
        assert_eq!(get_nodes_to_sync(&space(), Some("B")), vec![1]);
        assert!(get_nodes_to_sync(&space(), Some("x")).is_empty());
    }
    #[test] fn exec_rules() {
        let mut e = SpaceNode::default();
        assert_eq!(sockets_sync_exec(&mut e, None).0, OperatorStatus::Cancelled);
        let mut s = space();
        assert_eq!(sockets_sync_exec(&mut s, Some("x")).0, OperatorStatus::Cancelled);
        let (st, inv) = sockets_sync_exec(&mut s, None);
        assert_eq!(st, OperatorStatus::Finished); assert!(inv);
        assert_eq!((s.nodes[0].sync_count, s.nodes[1].sync_count), (1, 0));
    }
    #[test] fn description_rules() {
        let mut s = space();
        assert_eq!(sockets_sync_get_description(&s, None), NODE_OT_SOCKETS_SYNC.description);
        s.nodes[1].sync_description = Some("Add 2 sockets".into());
        assert_eq!(sockets_sync_get_description(&s, Some("B")), "Add 2 sockets");
        s.nodes[1].sync_description = Some(String::new());
        assert_eq!(sockets_sync_get_description(&s, Some("B")), NODE_OT_SOCKETS_SYNC.description);
    }
    #[test] fn table() {
        assert_eq!(NODE_OT_SOCKETS_SYNC.idname, "NODE_OT_sockets_sync");
        assert_eq!(NODE_OT_SOCKETS_SYNC.poll, "ED_operator_node_editable");
        assert!(NODE_OT_SOCKETS_SYNC.properties[0].skip_save);
    }
}
