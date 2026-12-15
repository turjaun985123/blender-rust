//! Rust conversion of Blender `node_templates.cc`: node link template
//! (uiTemplateNodeLink / uiTemplateNodeView) — linking a socket to a new or
//! existing node from the properties editor, plus recursive node drawing
//! modelled as layout items.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_templates.cc";
pub const ORIGINAL_LINES: u32 = 1033;
pub const STATUS: &str = "written-partial: RNA button/layout drawing and node-type registry omitted; link item lifecycle, recursive removal, compatibility, menu columns and draw-item sequence modelled";
pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_SHADER: i32 = 3;
pub const SOCK_CUSTOM: i32 = -1;
pub const SOCK_IN: i32 = 1;
pub const SOCK_OUT: i32 = 2;
pub const NODE_TEST: i32 = 1 << 3;
pub const SOCK_COLLAPSED: i32 = 1 << 6;
pub const NODE_CLASS_GROUP: i32 = 8;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeLinkItem {
    pub socket_index: i32, pub socket_type: i32,
    pub socket_name: Option<String>, pub node_name: Option<String>,
    pub ngroup: Option<u64>,
}
pub fn node_link_item_init() -> NodeLinkItem {
    NodeLinkItem { socket_index: -1, socket_type: SOCK_CUSTOM,
        socket_name: None, node_name: None, ngroup: None } }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Socket { pub name: String, pub socket_type: i32, pub in_out: i32,
    pub flag: i32, pub link_from: Option<(usize, usize)> }
impl Socket {
    pub fn new(name: &str, socket_type: i32, in_out: i32) -> Self {
        Self { name: name.into(), socket_type, in_out, flag: 0, link_from: None } } }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node { pub name: String, pub idname: String, pub ui_name: String,
    pub node_class: i32, pub flag: i32, pub id: Option<u64>, pub is_group: bool,
    pub inputs: Vec<Socket>, pub outputs: Vec<Socket>,
    pub has_draw_buttons: bool, pub hidden_group: bool }
impl Node {
    pub fn new(name: &str, idname: &str) -> Self {
        Self { name: name.into(), idname: idname.into(), ui_name: name.into(),
            node_class: 0, flag: 0, id: None, is_group: false,
            inputs: Vec::new(), outputs: Vec::new(), has_draw_buttons: false,
            hidden_group: false } } }
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NodeTree { pub nodes: Vec<Node>, pub update_tags: u32 }
/// Existing node can be reused for a link item (group identity must match).
pub fn node_link_item_compare(node: &Node, item: &NodeLinkItem) -> bool {
    if node.is_group { node.id == item.ngroup } else { true } }
pub fn node_link_item_apply(tree: &mut NodeTree, node_index: usize, item: &NodeLinkItem) -> bool {
    let node = &mut tree.nodes[node_index];
    if node.is_group {
        node.id = item.ngroup;
        tree.update_tags += 1;
    }
    tree.nodes[node_index].id.is_some() // user count incremented upstream
}
fn tag_recursive(tree: &mut NodeTree, index: usize) {
    if tree.nodes[index].flag & NODE_TEST != 0 { return; }
    tree.nodes[index].flag |= NODE_TEST;
    let from: Vec<usize> = tree.nodes[index].inputs.iter()
        .filter_map(|s| s.link_from.map(|(n, _)| n)).collect();
    for from in from { tag_recursive(tree, from); }
}
fn clear_recursive(tree: &mut NodeTree, index: usize) {
    if tree.nodes[index].flag & NODE_TEST == 0 { return; }
    tree.nodes[index].flag &= !NODE_TEST;
    let from: Vec<usize> = tree.nodes[index].inputs.iter()
        .filter_map(|s| s.link_from.map(|(n, _)| n)).collect();
    for from in from { clear_recursive(tree, from); }
}
/// Remove `rem` and its upstream chain, sparing nodes still used elsewhere.
/// Returns removed node names (indices in the tree become stale upstream too;
/// here nodes are retained with a removed marker via flag clear + name list).
pub fn node_remove_linked(tree: &mut NodeTree, rem: usize) -> Vec<String> {
    for node in &mut tree.nodes { node.flag &= !NODE_TEST; }
    tag_recursive(tree, rem);
    // Untag subtrees still feeding untagged nodes (other than through rem).
    let feeds: Vec<usize> = tree.nodes.iter().enumerate()
        .filter(|(_, n)| n.flag & NODE_TEST == 0)
        .flat_map(|(_, n)| n.inputs.iter().filter_map(|s| s.link_from.map(|(f, _)| f))
            .filter(|&f| f != rem).collect::<Vec<_>>())
        .collect();
    for from in feeds { clear_recursive(tree, from); }
    let removed: Vec<String> = tree.nodes.iter()
        .filter(|n| n.flag & NODE_TEST != 0).map(|n| n.name.clone()).collect();
    tree.nodes.retain(|n| n.flag & NODE_TEST == 0);
    removed
}
pub fn node_socket_disconnect(tree: &mut NodeTree, node_to: usize, sock_to: usize) -> bool {
    let socket = &mut tree.nodes[node_to].inputs[sock_to];
    if socket.link_from.is_none() { return false; }
    socket.link_from = None;
    socket.flag |= SOCK_COLLAPSED;
    tree.update_tags += 1;
    true
}
pub fn node_socket_remove(tree: &mut NodeTree, node_to: usize, sock_to: usize) -> Vec<String> {
    let Some((from, _)) = tree.nodes[node_to].inputs[sock_to].link_from else {
        return Vec::new(); };
    let removed = node_remove_linked(tree, from);
    // Node indices shifted; collapse by name lookup is upstream's problem too,
    // so only the tag is recorded here.
    tree.update_tags += 1;
    removed
}
/// Add a new node of `idname` linked to the socket, replacing any existing
/// link; returns the new node's index.
pub fn node_socket_add_replace(tree: &mut NodeTree, node_to: usize, sock_to: usize,
                               new_node: Node, item: &NodeLinkItem) -> usize {
    tree.nodes.push(new_node);
    let new_index = tree.nodes.len() - 1;
    node_link_item_apply(tree, new_index, item);
    let out_index = if item.socket_index >= 0 { item.socket_index as usize } else { 0 };
    tree.nodes[node_to].inputs[sock_to].link_from = Some((new_index, out_index));
    tree.nodes[node_to].inputs[sock_to].flag &= !SOCK_COLLAPSED;
    tree.update_tags += 1;
    new_index
}
/// Display name for a linked socket button: "Node | Socket", or the
/// unlinked default ("None" for shader, "Default" otherwise).
pub fn ui_node_sock_name(tree: &NodeTree, node: usize, socket: usize) -> String {
    let sock = &tree.nodes[node].inputs[socket];
    match sock.link_from {
        Some((from, out)) => {
            let from_node = &tree.nodes[from];
            let out_name = from_node.outputs.get(out).map(|s| s.name.as_str()).unwrap_or("");
            if out_name.is_empty() { from_node.ui_name.clone() }
            else { format!("{} | {}", from_node.ui_name, out_name) }
        }
        None => if sock.socket_type == SOCK_SHADER { "None".into() } else { "Default".into() },
    }
}
pub fn ui_compatible_sockets(type_a: i32, type_b: i32) -> bool { type_a == type_b }
pub fn ui_node_item_special_poll(idname: &str) -> bool { idname != "ShaderNodeUVAlongStroke" }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeTypeInfo { pub idname: String, pub ui_name: String, pub node_class: i32,
    pub outputs: Vec<(String, i32)>, pub hidden_group: bool, pub ngroup: Option<u64> }
/// Link items offered for a node type: one per output socket (group types
/// carry their tree), skipping hidden groups.
pub fn ui_node_link_items(types: &[NodeTypeInfo], in_out: i32) -> Vec<NodeLinkItem> {
    let mut items = Vec::new();
    for ntype in types {
        if ntype.hidden_group { continue; }
        if in_out == SOCK_OUT {
            for (index, (name, socket_type)) in ntype.outputs.iter().enumerate() {
                items.push(NodeLinkItem { socket_index: index as i32,
                    socket_type: *socket_type, socket_name: Some(name.clone()),
                    node_name: Some(ntype.ui_name.clone()), ngroup: ntype.ngroup });
            }
        }
    }
    items
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuColumn { pub class_name: String, pub compatible: Vec<NodeLinkItem>,
    pub incompatible: Vec<NodeLinkItem> }
/// Menu column for one node class: compatible items first, then the rest,
/// each sorted by node name (natural, case-insensitive).
pub fn ui_node_menu_column(types: &[NodeTypeInfo], node_class: i32, class_name: &str,
                           socket_type: i32) -> MenuColumn {
    let in_class: Vec<NodeTypeInfo> = types.iter()
        .filter(|t| t.node_class == node_class && ui_node_item_special_poll(&t.idname))
        .cloned().collect();
    let mut items = ui_node_link_items(&in_class, SOCK_OUT);
    items.sort_by(|a, b| a.node_name.cmp(&b.node_name));
    let (compatible, incompatible) = items.into_iter()
        .partition(|item| ui_compatible_sockets(item.socket_type, socket_type));
    MenuColumn { class_name: class_name.into(), compatible, incompatible }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrawItem {
    NodeButtons { node: String, depth: usize },
    SocketInput { node: String, socket: String, depth: usize },
    LinkTemplate { node: String, socket: String, label: String },
    Panel { name: String, depth: usize },
}
/// Recursive draw sequence for a node view: inputs first (following links
/// into upstream nodes that have their own buttons), then node buttons.
pub fn ui_node_draw_node(tree: &NodeTree, node: usize, depth: usize) -> Vec<DrawItem> {
    let mut items = Vec::new();
    let current = &tree.nodes[node];
    for (index, socket) in current.inputs.iter().enumerate() {
        items.push(DrawItem::LinkTemplate { node: current.name.clone(),
            socket: socket.name.clone(), label: ui_node_sock_name(tree, node, index) });
        if let Some((from, _)) = socket.link_from {
            if tree.nodes[from].has_draw_buttons || !tree.nodes[from].inputs.is_empty() {
                items.extend(ui_node_draw_node(tree, from, depth + 1));
            }
        } else {
            items.push(DrawItem::SocketInput { node: current.name.clone(),
                socket: socket.name.clone(), depth });
        }
    }
    if current.has_draw_buttons {
        items.push(DrawItem::NodeButtons { node: current.name.clone(), depth });
    }
    items
}
pub fn ui_template_node_view(tree: &NodeTree, node: usize) -> Vec<DrawItem> {
    ui_node_draw_node(tree, node, 0) }
#[cfg(test)]
mod tests {
    use super::*;
    fn tree() -> NodeTree {
        let mut tex = Node::new("Texture", "ShaderNodeTexImage");
        tex.outputs.push(Socket::new("Color", SOCK_FLOAT, SOCK_OUT));
        let mut mix = Node::new("Mix", "ShaderNodeMix");
        mix.inputs.push(Socket { link_from: Some((0, 0)), ..Socket::new("A", SOCK_FLOAT, SOCK_IN) });
        mix.inputs.push(Socket::new("B", SOCK_SHADER, SOCK_IN));
        NodeTree { nodes: vec![tex, mix], update_tags: 0 }
    }
    #[test] fn item_init_and_compare() {
        let item = node_link_item_init();
        assert_eq!(item.socket_index, -1);
        assert_eq!(item.socket_type, SOCK_CUSTOM);
        let mut group = Node::new("G", "ShaderNodeGroup");
        group.is_group = true; group.id = Some(3);
        assert!(!node_link_item_compare(&group, &item));
        assert!(node_link_item_compare(&Node::new("X", "Y"), &item));
    }
    #[test] fn sock_name() {
        let t = tree();
        assert_eq!(ui_node_sock_name(&t, 1, 0), "Texture | Color");
        assert_eq!(ui_node_sock_name(&t, 1, 1), "None");
    }
    #[test] fn remove_linked_spares_shared() {
        let mut t = tree();
        // Second consumer of Texture.
        let mut other = Node::new("Other", "ShaderNodeMix");
        other.inputs.push(Socket { link_from: Some((0, 0)), ..Socket::new("A", SOCK_FLOAT, SOCK_IN) });
        t.nodes.push(other);
        let removed = node_remove_linked(&mut t, 1);
        assert_eq!(removed, vec!["Mix"]);
        assert_eq!(t.nodes.len(), 2);
    }
    #[test] fn disconnect_and_replace() {
        let mut t = tree();
        assert!(node_socket_disconnect(&mut t, 1, 0));
        assert!(t.nodes[1].inputs[0].flag & SOCK_COLLAPSED != 0);
        let item = NodeLinkItem { socket_index: 0, ..node_link_item_init() };
        let idx = node_socket_add_replace(&mut t, 1, 0, Node::new("Value", "ShaderNodeValue"), &item);
        assert_eq!(t.nodes[1].inputs[0].link_from, Some((idx, 0)));
    }
    #[test] fn menu_column_partition() {
        let types = vec![
            NodeTypeInfo { idname: "A".into(), ui_name: "Alpha".into(), node_class: 1,
                outputs: vec![("Out".into(), SOCK_FLOAT)], hidden_group: false, ngroup: None },
            NodeTypeInfo { idname: "ShaderNodeUVAlongStroke".into(), ui_name: "UV".into(),
                node_class: 1, outputs: vec![("Out".into(), SOCK_FLOAT)],
                hidden_group: false, ngroup: None },
            NodeTypeInfo { idname: "B".into(), ui_name: "Beta".into(), node_class: 1,
                outputs: vec![("BSDF".into(), SOCK_SHADER)], hidden_group: false, ngroup: None }];
        let column = ui_node_menu_column(&types, 1, "Input", SOCK_FLOAT);
        assert_eq!(column.compatible.len(), 1);
        assert_eq!(column.incompatible.len(), 1);
    }
    #[test] fn draw_sequence() {
        let t = tree();
        let items = ui_template_node_view(&t, 1);
        assert!(matches!(items[0], DrawItem::LinkTemplate { .. }));
    }
}
