//! Rust equivalent of upstream `node_relationships.cc`: link dragging,
//! autoconnect, viewer linking, cut/mute/detach, frame parenting and
//! insert-offset operators. Gesture/modal event handling and live
//! context are modelled over stand-in trees and link geometry.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_node/node_relationships.cc";
pub const ORIGINAL_LINES: u32 = 3156;
pub const STATUS: &str =
    "written-partial: modal/gesture event handling, drag tooltip drawing and live context modelled over stand-in trees";

pub mod optype {
    pub const REGISTER: u32 = 1 << 0;
    pub const UNDO: u32 = 1 << 1;
    pub const BLOCKING: u32 = 1 << 2;
    pub const DEPENDS_ON_CURSOR: u32 = 1 << 11;
}

/// Socket types (DNA_node_types.h eNodeSocketDatatype).
pub mod sock_type {
    pub const FLOAT: i32 = 0;
    pub const VECTOR: i32 = 1;
    pub const RGBA: i32 = 2;
    pub const SHADER: i32 = 3;
    pub const BOOLEAN: i32 = 4;
    pub const INT: i32 = 6;
    pub const STRING: i32 = 7;
    pub const GEOMETRY: i32 = 10;
}
/// Socket flags (DNA_node_types.h eNodeSocketFlag).
pub mod sock_flag {
    pub const SELECT: u32 = 1 << 0;
    pub const HIDDEN: u32 = 1 << 1;
    pub const IS_LINKED: u32 = 1 << 2;
    pub const UNAVAIL: u32 = 1 << 3;
    pub const MULTI_INPUT: u32 = 1 << 11;
}
/// Link flags used here.
pub mod link_flag {
    pub const VALID: u32 = 1 << 0;
    pub const MUTED: u32 = 1 << 1;
    pub const TEMP_HIGHLIGHT: u32 = 1 << 5;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub kind: &'static str,
    pub default_int: i64,
    pub hidden: bool,
    pub skip_save: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub description: &'static str,
    pub idname: &'static str,
    pub flag: u32,
    pub poll: &'static str,
    pub properties: &'static [PropertyDef],
}

const fn op(
    name: &'static str,
    description: &'static str,
    idname: &'static str,
    flag: u32,
) -> OperatorDef {
    OperatorDef {
        name,
        description,
        idname,
        flag,
        poll: "ED_operator_node_editable",
        properties: &[],
    }
}

const RU: u32 = optype::REGISTER | optype::UNDO;
const RUD: u32 = RU | optype::DEPENDS_ON_CURSOR;

/// Gesture path + cursor properties shared by cut/mute. Cursor defaults
/// are the WM_CURSOR_KNIFE / WM_CURSOR_MUTE identifiers by name in the
/// description; numeric values live in the window-manager module.
const fn gesture_props(cursor_default: i64) -> [PropertyDef; 2] {
    [
        PropertyDef {
            name: "path",
            label: "Path",
            description: "OperatorMousePath collection",
            kind: "collection",
            default_int: 0,
            hidden: true,
            skip_save: true,
        },
        PropertyDef {
            name: "cursor",
            label: "Cursor",
            description: "Cursor identifier, range 0..INT_MAX",
            kind: "int",
            default_int: cursor_default,
            hidden: false,
            skip_save: false,
        },
    ]
}

const LINK_PROPS: &[PropertyDef] = &[
    PropertyDef {
        name: "detach",
        label: "Detach",
        description: "Detach and redirect existing links",
        kind: "bool",
        default_int: 0,
        hidden: false,
        skip_save: false,
    },
    PropertyDef {
        name: "drag_start",
        label: "Drag Start",
        description: "The position of the mouse cursor at the start of the operation",
        kind: "float_array[2]",
        default_int: 0,
        hidden: false,
        skip_save: false,
    },
];

const LINK_MAKE_PROPS: &[PropertyDef] = &[PropertyDef {
    name: "replace",
    label: "Replace",
    description: "Replace socket connections with the new links",
    kind: "bool",
    default_int: 0,
    hidden: false,
    skip_save: false,
}];

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef {
        name: "Link to Viewer Node",
        description: "Link to viewer node",
        idname: "NODE_OT_link_viewer",
        flag: RU,
        poll: "node_active_link_viewer_poll",
        properties: &[],
    },
    OperatorDef {
        name: "Link Nodes",
        description: "Use the mouse to create a link between two nodes",
        idname: "NODE_OT_link",
        flag: RU | optype::BLOCKING,
        poll: "ED_operator_node_editable",
        properties: LINK_PROPS,
    },
    OperatorDef {
        name: "Make Links",
        description: "Make a link between selected output and input sockets",
        idname: "NODE_OT_link_make",
        flag: RU,
        poll: "ED_operator_node_editable",
        properties: LINK_MAKE_PROPS,
    },
    op("Cut Links", "Use the mouse to cut (remove) some links", "NODE_OT_links_cut", RUD),
    op("Mute Links", "Use the mouse to mute links", "NODE_OT_links_mute", RUD),
    op(
        "Detach Links",
        "Remove all links to selected nodes, and try to connect neighbor nodes together",
        "NODE_OT_links_detach",
        RU,
    ),
    op("Make Parent", "Attach selected nodes", "NODE_OT_parent_set", RU),
    op("Join Nodes in Frame", "Attach selected nodes to a new common frame", "NODE_OT_join", RU),
    op(
        "Join Nodes",
        "Merge selected group input nodes into one if possible",
        "NODE_OT_join_nodes",
        RU,
    ),
    op("Attach Nodes", "Attach active node to a frame", "NODE_OT_attach", RU),
    op("Detach Nodes", "Detach selected nodes from parents", "NODE_OT_detach", RU),
    op(
        "Insert Offset",
        "Automatically offset nodes on insertion",
        "NODE_OT_insert_offset",
        RU | optype::BLOCKING,
    ),
];

pub fn find_operator(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|o| o.idname == idname)
}

/// Modal link actions / keymap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum NodeLinkAction {
    Begin = 0,
    Cancel = 1,
    Swap = 2,
    Confirm = 3,
}

pub const NODE_LINK_MODAL_MAP: &str = "Node Link Modal Map";
pub const NODE_LINK_MODAL_ITEMS: &[(i32, &str, &str)] = &[
    (NodeLinkAction::Begin as i32, "BEGIN", "Drag Node-link"),
    (NodeLinkAction::Confirm as i32, "CONFIRM", "Confirm Link"),
    (NodeLinkAction::Cancel as i32, "CANCEL", "Cancel"),
    (NodeLinkAction::Swap as i32, "SWAP", "Swap Links"),
];

/// Stand-in socket.
#[derive(Clone, Debug, PartialEq)]
pub struct Socket {
    pub identifier: String,
    pub name: String,
    pub idname: String,
    pub socket_type: i32,
    pub is_input: bool,
    pub flag: u32,
    pub owner_node: i32,
    pub location: [f32; 2],
    /// Node ids this socket is directly linked to.
    pub linked_nodes: Vec<i32>,
}
impl Socket {
    pub fn is_visible(&self) -> bool {
        self.flag & (sock_flag::HIDDEN | sock_flag::UNAVAIL) == 0
    }
    pub fn is_multi_input(&self) -> bool {
        self.flag & sock_flag::MULTI_INPUT != 0
    }
}

/// Stand-in link between socket identifiers of two nodes.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub from_node: Option<i32>,
    pub from_socket: Option<String>,
    pub to_node: Option<i32>,
    pub to_socket: Option<String>,
    pub flag: u32,
    pub multi_input_sort_id: i32,
}
impl Link {
    pub fn is_muted(&self) -> bool {
        self.flag & link_flag::MUTED != 0
    }
}

/// Stand-in node.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub identifier: i32,
    pub idname: String,
    pub selected: bool,
    pub active: bool,
    pub parent: Option<i32>,
    pub location: [f32; 2],
    pub width: f32,
    pub height: f32,
    pub do_output: bool,
    pub sockets: Vec<Socket>,
}
impl Node {
    pub fn new(identifier: i32, idname: &str) -> Self {
        Self {
            identifier,
            idname: idname.to_string(),
            selected: false,
            active: false,
            parent: None,
            location: [0.0, 0.0],
            width: 140.0,
            height: 100.0,
            do_output: false,
            sockets: Vec::new(),
        }
    }
    pub fn is_reroute(&self) -> bool {
        self.idname == "NodeReroute"
    }
    pub fn is_frame(&self) -> bool {
        self.idname == "NodeFrame"
    }
    pub fn outputs(&self) -> impl Iterator<Item = &Socket> {
        self.sockets.iter().filter(|s| !s.is_input)
    }
    pub fn inputs(&self) -> impl Iterator<Item = &Socket> {
        self.sockets.iter().filter(|s| s.is_input)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeTree {
    pub tree_type: String,
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
}
impl NodeTree {
    pub fn node(&self, id: i32) -> Option<&Node> {
        self.nodes.iter().find(|n| n.identifier == id)
    }
    pub fn add_link(&mut self, from: (i32, &str), to: (i32, &str)) {
        self.links.push(Link {
            from_node: Some(from.0),
            from_socket: Some(from.1.to_string()),
            to_node: Some(to.0),
            to_socket: Some(to.1.to_string()),
            flag: link_flag::VALID,
            multi_input_sort_id: 0,
        });
    }
}

pub fn clear_picking_highlight(links: &mut [Link]) {
    for link in links {
        link.flag &= !link_flag::TEMP_HIGHLIGHT;
    }
}

/// Start a drag link anchored at the given socket's side.
pub fn create_drag_link(node_id: i32, socket: &Socket) -> Link {
    let mut link = Link {
        from_node: None,
        from_socket: None,
        to_node: None,
        to_socket: None,
        flag: link_flag::VALID,
        multi_input_sort_id: 0,
    };
    if socket.is_input {
        link.to_node = Some(node_id);
        link.to_socket = Some(socket.identifier.clone());
    } else {
        link.from_node = Some(node_id);
        link.from_socket = Some(socket.identifier.clone());
    }
    link
}

pub fn socket_is_available(socket: &Socket, allow_used: bool) -> bool {
    if !socket.is_visible() {
        return false;
    }
    if !allow_used && socket.flag & sock_flag::IS_LINKED != 0 && !socket.is_multi_input() {
        return false;
    }
    true
}

/// Best output on `node` for a target input: selected first, then
/// same type+name, then same type, then virtual-target fallback,
/// then reroute passthrough.
pub fn best_socket_output<'a>(
    node: &'a Node,
    target: &Socket,
    allow_multiple: bool,
) -> Option<&'a Socket> {
    for sock in node.outputs() {
        if socket_is_available(sock, allow_multiple) && sock.flag & sock_flag::SELECT != 0 {
            return Some(sock);
        }
    }
    for sock in node.outputs() {
        if socket_is_available(sock, allow_multiple)
            && sock.socket_type == target.socket_type
            && sock.name == target.name
        {
            return Some(sock);
        }
    }
    for sock in node.outputs() {
        if socket_is_available(sock, allow_multiple) && sock.socket_type == target.socket_type {
            return Some(sock);
        }
    }
    if target.idname == "NodeSocketVirtual" {
        for sock in node.outputs() {
            if sock.is_visible() && !sock.linked_nodes.contains(&target.owner_node) {
                return Some(sock);
            }
        }
    }
    if node.is_reroute() {
        return node.outputs().next();
    }
    None
}

/// Available inputs sorted by socket type, most important first.
pub fn get_available_sorted_inputs<'a>(node: &'a Node, only_unlinked: bool) -> Vec<&'a Socket> {
    let mut inputs: Vec<&Socket> = node
        .inputs()
        .filter(|s| socket_is_available(s, !only_unlinked))
        .collect();
    inputs.sort_by_key(|s| std::cmp::Reverse(s.socket_type));
    inputs
}

/// Renumber multi-input sort ids after link removal (stable order).
pub fn update_multi_input_indices_for_removed_links(links: &mut [Link], to_node: i32) {
    let mut next = 0;
    for link in links.iter_mut().filter(|l| l.to_node == Some(to_node)) {
        link.multi_input_sort_id = next;
        next += 1;
    }
}

pub fn all_links_muted(links: &[Link], to_node: i32, to_socket: &str) -> bool {
    let mut any = false;
    for link in links
        .iter()
        .filter(|l| l.to_node == Some(to_node) && l.to_socket.as_deref() == Some(to_socket))
    {
        any = true;
        if !link.is_muted() {
            return false;
        }
    }
    any
}

/// Autoconnect selected output/input socket pairs across selected nodes.
pub fn snode_autoconnect(tree: &mut NodeTree, replace: bool) -> usize {
    let mut made = 0;
    let selected: Vec<i32> =
        tree.nodes.iter().filter(|n| n.selected).map(|n| n.identifier).collect();
    for &to_id in &selected {
        let inputs: Vec<Socket> = match tree.node(to_id) {
            Some(n) => get_available_sorted_inputs(n, !replace)
                .into_iter()
                .cloned()
                .collect(),
            None => continue,
        };
        for input in inputs {
            for &from_id in &selected {
                if from_id == to_id {
                    continue;
                }
                let Some(from_node) = tree.node(from_id) else { continue };
                if let Some(output) = best_socket_output(from_node, &input, replace) {
                    let out_id = output.identifier.clone();
                    if replace {
                        tree.links.retain(|l| {
                            !(l.to_node == Some(to_id)
                                && l.to_socket.as_deref() == Some(input.identifier.as_str()))
                        });
                    }
                    tree.add_link((from_id, &out_id), (to_id, &input.identifier));
                    made += 1;
                    break;
                }
            }
        }
    }
    made
}

pub fn is_viewer_node(node: &Node) -> bool {
    matches!(node.idname.as_str(), "CompositorNodeViewer" | "GeometryNodeViewer")
}

pub fn is_viewer_socket(node: &Node, socket_index: usize) -> bool {
    if !is_viewer_node(node) {
        return false;
    }
    if node.idname == "GeometryNodeViewer" {
        return true;
    }
    socket_index == 0
}

pub fn get_default_viewer_type(is_compositor: bool) -> &'static str {
    if is_compositor {
        "CompositorNodeViewer"
    } else {
        "GeometryNodeViewer"
    }
}

pub fn socket_can_be_viewed(
    socket: &Socket,
    tree_is_compositor: bool,
    converts_to_color: impl Fn(i32) -> bool,
) -> bool {
    if !socket.is_visible() || socket.idname == "NodeSocketVirtual" {
        return false;
    }
    if tree_is_compositor {
        return converts_to_color(socket.socket_type);
    }
    true
}

/// Geometry viewer item list manipulation: ensure geometry socket first.
pub fn ensure_geometry_nodes_viewer_starts_with_geometry_socket(
    items: &mut Vec<(i32, String)>,
) {
    if items.first().map(|(t, _)| *t) == Some(sock_type::GEOMETRY) {
        return;
    }
    if let Some(idx) = items.iter().position(|(t, _)| *t == sock_type::GEOMETRY) {
        let item = items.remove(idx);
        items.insert(0, item);
        return;
    }
    items.insert(0, (sock_type::GEOMETRY, "Geometry".to_string()));
}

/// Ensure a non-geometry socket of `socket_type`; returns its index.
pub fn ensure_geometry_nodes_viewer_has_non_geometry_socket(
    items: &mut Vec<(i32, String)>,
    socket_type: i32,
) -> usize {
    if items.is_empty() {
        items.push((socket_type, "Value".to_string()));
        return 0;
    }
    if items.len() == 1 && items[0].0 != sock_type::GEOMETRY {
        items[0].0 = socket_type;
        return 0;
    }
    if items.len() == 1 && items[0].0 == sock_type::GEOMETRY {
        items.push((socket_type, "Value".to_string()));
        return 1;
    }
    if items.len() == 2 && items[0].0 == sock_type::GEOMETRY && items[1].0 != sock_type::GEOMETRY {
        items[1].0 = socket_type;
        return 1;
    }
    if let Some(idx) = items.iter().position(|(t, _)| *t == sock_type::GEOMETRY) {
        let item = items.remove(idx);
        items.insert(0, item);
        items[1] = (socket_type, "Value".to_string());
        return 1;
    }
    items[0] = (socket_type, "Value".to_string());
    0
}

/// Pick the output socket to view next, cycling past already-viewed
/// sockets. `viewed` holds (socket index, link muted, viewer active).
pub fn determine_socket_to_view(
    outputs: &[Socket],
    viewed: &[(usize, bool, bool)],
    tree_is_compositor: bool,
) -> Option<usize> {
    let can_view = |s: &Socket| socket_can_be_viewed(s, tree_is_compositor, |_| true);
    let mut last_data: i64 = -1;
    let mut has_geometry = false;
    for (idx, muted, viewer_active) in viewed {
        let socket = &outputs[*idx];
        if !can_view(socket) {
            continue;
        }
        if *muted || !viewer_active {
            return Some(*idx);
        }
        if socket.socket_type == sock_type::GEOMETRY {
            has_geometry = true;
        } else {
            last_data = *idx as i64;
        }
    }
    if last_data == -1 && !has_geometry {
        return outputs.iter().position(|s| can_view(s));
    }
    let total = outputs.len() as i64;
    let mut already_viewed = None;
    for offset in 1..=total {
        let index = ((last_data + offset).rem_euclid(total)) as usize;
        let socket = &outputs[index];
        if !can_view(socket) {
            continue;
        }
        if has_geometry && socket.socket_type == sock_type::GEOMETRY {
            already_viewed = Some(index);
            continue;
        }
        let currently_viewed = viewed
            .iter()
            .any(|(i, muted, active)| *i == index && !muted && *active);
        if currently_viewed {
            already_viewed = Some(index);
            continue;
        }
        return Some(index);
    }
    already_viewed
}

/// Cut links intersecting a gesture path. `intersects` tests a link
/// against the path; hidden/dimmed links are skipped by the caller flag.
pub fn cut_links_exec(
    tree: &mut NodeTree,
    path: &[[f32; 2]],
    intersects: impl Fn(&Link, &[[f32; 2]]) -> bool,
    is_hidden_or_dimmed: impl Fn(&Link) -> bool,
) -> bool {
    if path.is_empty() {
        return false;
    }
    let capped = &path[..path.len().min(256)];
    let before = tree.links.len();
    tree.links
        .retain(|l| is_hidden_or_dimmed(l) || !intersects(l, capped));
    tree.links.len() != before
}

/// Mute links intersecting a gesture path; returns affected count.
pub fn mute_links_exec(
    tree: &mut NodeTree,
    path: &[[f32; 2]],
    intersects: impl Fn(&Link, &[[f32; 2]]) -> bool,
) -> usize {
    if path.is_empty() {
        return 0;
    }
    let mut count = 0;
    for link in &mut tree.links {
        if intersects(link, path) {
            link.flag |= link_flag::MUTED;
            count += 1;
        }
    }
    count
}

/// Detach links of selected nodes (both directions).
pub fn detach_links_exec(tree: &mut NodeTree) -> usize {
    let selected: Vec<i32> =
        tree.nodes.iter().filter(|n| n.selected).map(|n| n.identifier).collect();
    let before = tree.links.len();
    tree.links.retain(|l| {
        !l.from_node.map(|n| selected.contains(&n)).unwrap_or(false)
            && !l.to_node.map(|n| selected.contains(&n)).unwrap_or(false)
    });
    before - tree.links.len()
}

/// Common frame parent of nodes, if they share one.
pub fn find_common_parent_node(nodes: &[&Node]) -> Option<i32> {
    let first = nodes.first()?.parent?;
    if nodes.iter().all(|n| n.parent == Some(first)) {
        Some(first)
    } else {
        None
    }
}

/// Attach selected nodes to a frame (parent set / join / attach).
pub fn node_parent_set_exec(tree: &mut NodeTree, frame_id: i32) -> usize {
    let mut count = 0;
    for node in &mut tree.nodes {
        if node.selected && node.identifier != frame_id && !node.is_frame() {
            node.parent = Some(frame_id);
            count += 1;
        }
    }
    count
}

/// Detach selected nodes (recursively through children) from parents.
pub fn node_detach_exec(tree: &mut NodeTree) -> usize {
    let mut detached: Vec<i32> = tree
        .nodes
        .iter()
        .filter(|n| n.selected)
        .map(|n| n.identifier)
        .collect();
    // Children of detached nodes detach too.
    loop {
        let mut added = false;
        for node in &tree.nodes {
            if let Some(parent) = node.parent {
                if detached.contains(&parent) && !detached.contains(&node.identifier) {
                    detached.push(node.identifier);
                    added = true;
                }
            }
        }
        if !added {
            break;
        }
    }
    let mut count = 0;
    for node in &mut tree.nodes {
        if detached.contains(&node.identifier) && node.parent.is_some() {
            node.parent = None;
            count += 1;
        }
    }
    count
}

/// Main-socket priority heuristic: geometry > shader > color > vector
/// > float > int > boolean > string > other.
pub fn get_main_socket_priority(socket: &Socket) -> i32 {
    match socket.socket_type {
        sock_type::GEOMETRY => 100,
        sock_type::SHADER => 90,
        sock_type::RGBA => 80,
        sock_type::VECTOR => 70,
        sock_type::FLOAT => 60,
        sock_type::INT => 50,
        sock_type::BOOLEAN => 40,
        sock_type::STRING => 30,
        _ => 0,
    }
}

pub fn get_main_socket<'a>(node: &'a Node, want_input: bool) -> Option<&'a Socket> {
    node.sockets
        .iter()
        .filter(|s| s.is_input == want_input && s.is_visible())
        .max_by_key(|s| get_main_socket_priority(s))
}

/// Shift nodes at/after a mask boundary for insert-offset.
pub fn shift_nodes(tree: &mut NodeTree, node_ids: &[i32], offset: [f32; 2]) {
    for node in &mut tree.nodes {
        if node_ids.contains(&node.identifier) {
            node.location[0] += offset[0];
            node.location[1] += offset[1];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sock(id: &str, ty: i32, is_input: bool, owner: i32) -> Socket {
        Socket {
            identifier: id.into(),
            name: id.into(),
            idname: "NodeSocketFloat".into(),
            socket_type: ty,
            is_input,
            flag: 0,
            owner_node: owner,
            location: [0.0; 2],
            linked_nodes: vec![],
        }
    }

    #[test]
    fn operator_table_and_modal() {
        assert_eq!(OPERATORS.len(), 12);
        let link = find_operator("NODE_OT_link").unwrap();
        assert_eq!(link.flag, RU | optype::BLOCKING);
        assert_eq!(link.properties[0].name, "detach");
        assert_eq!(NODE_LINK_MODAL_ITEMS.len(), 4);
        assert_eq!(gesture_props(0)[0].name, "path");
    }

    #[test]
    fn best_output_prefers_selected_then_name() {
        let mut node = Node::new(1, "X");
        let mut a = sock("Value", sock_type::FLOAT, false, 1);
        let mut b = sock("Other", sock_type::FLOAT, false, 1);
        b.flag |= sock_flag::SELECT;
        node.sockets = vec![a.clone(), b];
        let target = sock("Value", sock_type::FLOAT, true, 2);
        assert_eq!(best_socket_output(&node, &target, false).unwrap().identifier, "Other");
        node.sockets[1].flag = 0;
        assert_eq!(best_socket_output(&node, &target, false).unwrap().identifier, "Value");
        a.flag |= sock_flag::IS_LINKED;
        node.sockets[0] = a;
        assert_eq!(best_socket_output(&node, &target, false).unwrap().identifier, "Other");
    }

    #[test]
    fn autoconnect_and_detach() {
        let mut from = Node::new(1, "X");
        from.selected = true;
        from.sockets = vec![sock("Value", sock_type::FLOAT, false, 1)];
        let mut to = Node::new(2, "Y");
        to.selected = true;
        to.sockets = vec![sock("Value", sock_type::FLOAT, true, 2)];
        let mut tree = NodeTree { tree_type: String::new(), nodes: vec![from, to], links: vec![] };
        assert_eq!(snode_autoconnect(&mut tree, false), 1);
        assert_eq!(tree.links.len(), 1);
        assert_eq!(detach_links_exec(&mut tree), 1);
    }

    #[test]
    fn viewer_items_and_cycling() {
        let mut items = vec![(sock_type::FLOAT, "Value".to_string())];
        ensure_geometry_nodes_viewer_starts_with_geometry_socket(&mut items);
        assert_eq!(items[0].0, sock_type::GEOMETRY);
        let idx = ensure_geometry_nodes_viewer_has_non_geometry_socket(&mut items, sock_type::RGBA);
        assert_eq!(idx, 1);
        assert_eq!(items[1].0, sock_type::RGBA);

        let outputs = vec![
            sock("Geometry", sock_type::GEOMETRY, false, 1),
            sock("Value", sock_type::FLOAT, false, 1),
            sock("Color", sock_type::RGBA, false, 1),
        ];
        // Nothing viewed: first viewable.
        assert_eq!(determine_socket_to_view(&outputs, &[], false), Some(0));
        // Geometry+Value viewed: cycle to Color.
        assert_eq!(
            determine_socket_to_view(&outputs, &[(0, false, true), (1, false, true)], false),
            Some(2)
        );
        // Muted viewer link: reactivate that socket.
        assert_eq!(
            determine_socket_to_view(&outputs, &[(1, true, true)], false),
            Some(1)
        );
    }

    #[test]
    fn cut_mute_parent_detach() {
        let mut tree = NodeTree::default();
        tree.add_link((1, "A"), (2, "B"));
        tree.add_link((3, "A"), (4, "B"));
        let path = [[0.0, 0.0], [1.0, 1.0]];
        assert_eq!(mute_links_exec(&mut tree, &path, |l, _| l.from_node == Some(1)), 1);
        assert!(all_links_muted(&tree.links, 2, "B"));
        assert!(cut_links_exec(&mut tree, &path, |l, _| l.from_node == Some(3), |_| false));
        assert_eq!(tree.links.len(), 1);
        assert!(!cut_links_exec(&mut tree, &[], |_, _| true, |_| false));

        let mut frame = Node::new(10, "NodeFrame");
        frame.selected = false;
        let mut child = Node::new(11, "X");
        child.selected = true;
        let mut tree2 = NodeTree { tree_type: String::new(), nodes: vec![frame, child], links: vec![] };
        assert_eq!(node_parent_set_exec(&mut tree2, 10), 1);
        assert_eq!(tree2.nodes[1].parent, Some(10));
        assert_eq!(node_detach_exec(&mut tree2), 1);
        assert_eq!(tree2.nodes[1].parent, None);
    }

    #[test]
    fn main_socket_priority() {
        let mut node = Node::new(1, "X");
        node.sockets = vec![
            sock("Value", sock_type::FLOAT, false, 1),
            sock("Geometry", sock_type::GEOMETRY, false, 1),
        ];
        assert_eq!(get_main_socket(&node, false).unwrap().identifier, "Geometry");
    }
}
