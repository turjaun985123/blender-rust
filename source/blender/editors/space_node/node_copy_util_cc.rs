// Copying node sets between trees: interface building from sockets and
// declarations, group-interface mapping, proxy nodes for type conversion,
// external reconnection and nested node reference remapping.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_copy_util.cc";
pub const ORIGINAL_LINES: u32 = 1480;
pub const STATUS: &str =
    "written-partial: node copying/animation basepaths modelled over stand-in trees with integer ids";

pub const SOCK_IN: i16 = 1 << 0;
pub const SOCK_OUT: i16 = 1 << 1;
pub const SOCK_HIDDEN: i32 = 1 << 1;
pub const SOCK_COLLAPSED: i32 = 1 << 6;
pub const SOCK_MULTI_INPUT: i32 = 1 << 11;
pub const NODE_DO_OUTPUT: i32 = 1 << 6;

#[derive(Debug, Clone, PartialEq)]
pub struct Socket {
    pub name: String,
    pub identifier: String,
    pub idname: String,
    pub in_out: i16,
    pub flag: i32,
    pub available: bool,
    pub user_hidden: bool,
    pub panel_collapsed: bool,
    pub has_default_value: bool,
}

impl Socket {
    pub fn new(name: &str, idname: &str, in_out: i16) -> Self {
        Self {
            name: name.to_string(),
            identifier: name.to_string(),
            idname: idname.to_string(),
            in_out,
            flag: 0,
            available: true,
            user_hidden: false,
            panel_collapsed: false,
            has_default_value: true,
        }
    }
    pub fn is_input(&self) -> bool {
        self.in_out == SOCK_IN
    }
    pub fn is_visible(&self) -> bool {
        !self.user_hidden && self.flag & SOCK_HIDDEN == 0
    }
    pub fn is_multi_input(&self) -> bool {
        self.flag & SOCK_MULTI_INPUT != 0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PanelState {
    pub identifier: String,
    pub collapsed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub idname: String,
    pub identifier: i32,
    pub location: [f32; 2],
    pub width: f32,
    pub height: f32,
    pub flag: i32,
    pub parent: Option<String>,
    pub inputs: Vec<Socket>,
    pub outputs: Vec<Socket>,
    pub panel_states: Vec<PanelState>,
    /// Zone input nodes: identifier of the paired output node.
    pub zone_output_id: Option<i32>,
    pub label: String,
}

impl Node {
    pub fn new(name: &str, idname: &str, identifier: i32) -> Self {
        Self {
            name: name.to_string(),
            idname: idname.to_string(),
            identifier,
            location: [0.0, 0.0],
            width: 140.0,
            height: 100.0,
            flag: 0,
            parent: None,
            inputs: Vec::new(),
            outputs: Vec::new(),
            panel_states: Vec::new(),
            zone_output_id: None,
            label: String::new(),
        }
    }
    pub fn is_reroute(&self) -> bool {
        self.idname == "NodeReroute"
    }
    pub fn is_group(&self) -> bool {
        self.idname.ends_with("Group") && self.idname != "NodeGroupInput"
            && self.idname != "NodeGroupOutput"
    }
    pub fn is_group_input(&self) -> bool {
        self.idname == "NodeGroupInput"
    }
    pub fn is_group_output(&self) -> bool {
        self.idname == "NodeGroupOutput"
    }
    pub fn socket_by_identifier(&self, in_out: i16, identifier: &str) -> Option<&Socket> {
        let list = if in_out == SOCK_IN { &self.inputs } else { &self.outputs };
        list.iter().find(|s| s.identifier == identifier)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub from_node: String,
    pub from_socket: String,
    pub to_node: String,
    pub to_socket: String,
    pub muted: bool,
    pub available: bool,
    pub hidden: bool,
    pub multi_input_sort_id: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfaceSocket {
    pub name: String,
    pub identifier: String,
    pub socket_type: String,
    pub is_input: bool,
    pub is_output: bool,
    pub parent_panel: Option<String>,
    pub default_input: i32,
    pub structure_type: StructureType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StructureType {
    #[default]
    Auto,
    Single,
    Field,
    Grid,
    List,
    Dynamic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfacePanel {
    pub name: String,
    pub identifier: String,
    pub description: String,
    pub default_closed: bool,
    pub parent_panel: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestedNodeRef {
    pub id: i32,
    pub node_id: i32,
    pub id_in_node: i32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct NodeTree {
    pub name: String,
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
    pub interface_sockets: Vec<InterfaceSocket>,
    pub interface_panels: Vec<InterfacePanel>,
    pub nested_node_refs: Vec<NestedNodeRef>,
    pub has_link_cycle: bool,
    pub action: Option<String>,
    pub next_identifier: i32,
}

impl NodeTree {
    pub fn node(&self, name: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.name == name)
    }
    pub fn node_mut(&mut self, name: &str) -> Option<&mut Node> {
        self.nodes.iter_mut().find(|n| n.name == name)
    }
    pub fn group_input_nodes(&self) -> Vec<&Node> {
        self.nodes.iter().filter(|n| n.is_group_input()).collect()
    }
    pub fn group_output_node(&self) -> Option<&Node> {
        // The active output wins; otherwise the first one.
        self.nodes
            .iter()
            .find(|n| n.is_group_output() && n.flag & NODE_DO_OUTPUT != 0)
            .or_else(|| self.nodes.iter().find(|n| n.is_group_output()))
    }
    pub fn find_nested_node_ref(&self, id: i32) -> Option<&NestedNodeRef> {
        self.nested_node_refs.iter().find(|r| r.id == id)
    }
}

/// Reference to a socket by owner name and identifier, so it survives the
/// topology changes that invalidate raw pointers in the original.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NodeAndSocket {
    pub node: String,
    pub socket_identifier: String,
    pub in_out: i16,
    pub link_muted: bool,
    pub multi_input_sort_id: Option<i32>,
}

impl NodeAndSocket {
    pub fn find_socket_in_node<'a>(&self, other_node: &'a Node) -> Option<&'a Socket> {
        other_node.socket_by_identifier(self.in_out, &self.socket_identifier)
    }
    pub fn find_socket<'a>(&self, tree: &'a NodeTree) -> Option<&'a Socket> {
        self.find_socket_in_node(tree.node(&self.node)?)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub min: [f32; 2],
    pub max: [f32; 2],
}
impl Bounds {
    pub fn center(&self) -> [f32; 2] {
        [(self.min[0] + self.max[0]) / 2.0, (self.min[1] + self.max[1]) / 2.0]
    }
    pub fn size(&self) -> [f32; 2] {
        [self.max[0] - self.min[0], self.max[1] - self.min[1]]
    }
    fn merge(self, other: Bounds) -> Bounds {
        Bounds {
            min: [self.min[0].min(other.min[0]), self.min[1].min(other.min[1])],
            max: [self.max[0].max(other.max[0]), self.max[1].max(other.max[1])],
        }
    }
}

pub fn node_bounds(nodes: &[&Node]) -> Option<Bounds> {
    let mut result: Option<Bounds> = None;
    for node in nodes {
        let loc = node.location;
        let box_ = Bounds {
            min: [loc[0], loc[1] - node.height],
            max: [loc[0] + node.width, loc[1]],
        };
        result = Some(match result {
            None => box_,
            Some(r) => r.merge(box_),
        });
    }
    result
}

pub fn node_location_bounds(nodes: &[&Node]) -> Option<Bounds> {
    let mut result: Option<Bounds> = None;
    for node in nodes {
        let box_ = Bounds { min: node.location, max: node.location };
        result = Some(match result {
            None => box_,
            Some(r) => r.merge(box_),
        });
    }
    result
}

pub fn nearest_node_grid_coord(value: f32) -> f32 {
    (value / 20.0).round() * 20.0
}

/// Links whose both ends are in the set, skipping unavailable/hidden links
/// and nodes rejected by the filter.
pub fn find_internal_links<'a>(
    tree: &'a NodeTree,
    node_names: &HashSet<String>,
    link_filter: &dyn Fn(&str) -> bool,
) -> Vec<&'a Link> {
    tree.links
        .iter()
        .filter(|link| {
            link.available
                && !link.hidden
                && link_filter(&link.from_node)
                && link_filter(&link.to_node)
                && node_names.contains(&link.from_node)
                && node_names.contains(&link.to_node)
        })
        .collect()
}

/// The far ends of all links touching a socket.
pub fn get_socket_links(
    tree: &NodeTree,
    node_name: &str,
    socket: &Socket,
    skip_hidden: bool,
    link_filter: &dyn Fn(&str) -> bool,
) -> Vec<NodeAndSocket> {
    let mut result = Vec::new();
    for link in &tree.links {
        if !link.available || (skip_hidden && link.hidden) {
            continue;
        }
        let (other_node, other_socket, other_in_out) = if socket.is_input() {
            if link.to_node != node_name || link.to_socket != socket.identifier {
                continue;
            }
            (&link.from_node, &link.from_socket, SOCK_OUT)
        } else {
            if link.from_node != node_name || link.from_socket != socket.identifier {
                continue;
            }
            (&link.to_node, &link.to_socket, SOCK_IN)
        };
        if !link_filter(other_node) {
            continue;
        }
        let multi = tree
            .node(other_node)
            .and_then(|n| n.socket_by_identifier(other_in_out, other_socket))
            .filter(|s| s.is_multi_input())
            .map(|_| link.multi_input_sort_id);
        result.push(NodeAndSocket {
            node: other_node.clone(),
            socket_identifier: other_socket.clone(),
            in_out: other_in_out,
            link_muted: link.muted,
            multi_input_sort_id: multi,
        });
    }
    result
}

/// Internal ends connected to a group interface socket.
pub fn get_internal_group_links(
    tree: &NodeTree,
    io_socket: &InterfaceSocket,
    skip_hidden: bool,
    link_filter: &dyn Fn(&str) -> bool,
) -> Vec<NodeAndSocket> {
    let mut result = Vec::new();
    if io_socket.is_input {
        for group_input in tree.group_input_nodes() {
            let Some(socket) =
                group_input.socket_by_identifier(SOCK_OUT, &io_socket.identifier)
            else {
                continue;
            };
            for link in tree.links.iter().filter(|l| {
                l.from_node == group_input.name && l.from_socket == socket.identifier
            }) {
                if !link.available || (skip_hidden && link.hidden) {
                    continue;
                }
                if !link_filter(&link.to_node) {
                    continue;
                }
                if let Some(to) = tree.node(&link.to_node) {
                    if to.is_group_output() && to.flag & NODE_DO_OUTPUT == 0 {
                        continue;
                    }
                }
                let multi = tree
                    .node(&link.to_node)
                    .and_then(|n| n.socket_by_identifier(SOCK_IN, &link.to_socket))
                    .filter(|s| s.is_multi_input())
                    .map(|_| link.multi_input_sort_id);
                result.push(NodeAndSocket {
                    node: link.to_node.clone(),
                    socket_identifier: link.to_socket.clone(),
                    in_out: SOCK_IN,
                    link_muted: link.muted,
                    multi_input_sort_id: multi,
                });
            }
        }
    }
    if io_socket.is_output {
        if let Some(group_output) = tree.group_output_node() {
            if let Some(socket) =
                group_output.socket_by_identifier(SOCK_IN, &io_socket.identifier)
            {
                for link in tree.links.iter().filter(|l| {
                    l.to_node == group_output.name && l.to_socket == socket.identifier
                }) {
                    if !link.available || (skip_hidden && link.hidden) {
                        continue;
                    }
                    if !link_filter(&link.from_node) {
                        continue;
                    }
                    result.push(NodeAndSocket {
                        node: link.from_node.clone(),
                        socket_identifier: link.from_socket.clone(),
                        in_out: SOCK_OUT,
                        link_muted: link.muted,
                        multi_input_sort_id: None,
                    });
                }
            }
        }
    }
    result
}

/// Step through a lone reroute to the socket beyond it, when safe.
pub fn find_socket_to_use_for_interface<'a>(
    tree: &'a NodeTree,
    node: &'a Node,
    socket: &'a Socket,
) -> (&'a Node, &'a Socket) {
    if tree.has_link_cycle || !node.is_reroute() {
        return (node, socket);
    }
    let other = if socket.is_input() {
        node.outputs.first()
    } else {
        node.inputs.first()
    };
    let Some(other) = other else { return (node, socket) };
    let linked = get_socket_links(tree, &node.name, other, false, &|_| true);
    let Some(first) = linked.first() else { return (node, socket) };
    match (tree.node(&first.node), first.find_socket(tree)) {
        (Some(n), Some(s)) => (n, s),
        _ => (node, socket),
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NodeSetInterfaceParams {
    pub skip_hidden: bool,
    pub skip_unconnected: bool,
    pub add_external_links: bool,
    pub use_unique_input: bool,
    pub use_unique_output: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InterfaceSocketData {
    pub internal_sockets: Vec<NodeAndSocket>,
    pub external_sockets: Vec<NodeAndSocket>,
    pub hidden: bool,
    pub collapsed: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InterfacePanelData {
    pub collapsed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct NodeTreeInterfaceMapping {
    /// Keyed by interface socket identifier.
    pub socket_data: HashMap<String, InterfaceSocketData>,
    pub panel_data: HashMap<String, InterfacePanelData>,
}

fn add_interface_from_socket(
    src_tree: &NodeTree,
    node: &Node,
    socket: &Socket,
    is_input: bool,
    dst_tree: &mut NodeTree,
    parent_panel: Option<&str>,
) -> Option<String> {
    let prefer_node_name =
        node.is_group() || node.is_group_input() || node.is_group_output();
    let (io_node, io_socket) = find_socket_to_use_for_interface(src_tree, node, socket);
    let _ = io_node;
    let name = if prefer_node_name { &socket.name } else { &io_socket.name };
    let identifier = format!("{}_{}", name, dst_tree.interface_sockets.len());
    dst_tree.interface_sockets.push(InterfaceSocket {
        name: name.clone(),
        identifier: identifier.clone(),
        socket_type: io_socket.idname.clone(),
        is_input,
        is_output: !is_input,
        parent_panel: parent_panel.map(str::to_string),
        default_input: 0,
        structure_type: StructureType::Auto,
    });
    Some(identifier)
}

/// Sequential interface builder with deduplication by identifying socket.
pub struct NodeSetInterfaceBuilder<'a> {
    pub params: NodeSetInterfaceParams,
    pub src_nodes: HashSet<String>,
    pub src_tree: &'a NodeTree,
    data_by_socket: HashMap<(String, String), String>,
}

impl<'a> NodeSetInterfaceBuilder<'a> {
    pub fn new(
        params: NodeSetInterfaceParams,
        src_tree: &'a NodeTree,
        src_node_names: &[String],
    ) -> Self {
        Self {
            params,
            src_nodes: src_node_names.iter().cloned().collect(),
            src_tree,
            data_by_socket: HashMap::new(),
        }
    }

    fn try_add_socket_data(
        &mut self,
        mapping: &mut NodeTreeInterfaceMapping,
        dst_tree: &mut NodeTree,
        key_node: &Node,
        key_socket: &Socket,
        is_input: bool,
        parent_panel: Option<&str>,
    ) -> Option<String> {
        let key = (key_node.name.clone(), key_socket.identifier.clone());
        if let Some(existing) = self.data_by_socket.get(&key) {
            return Some(existing.clone());
        }
        let identifier = add_interface_from_socket(
            self.src_tree, key_node, key_socket, is_input, dst_tree, parent_panel,
        )?;
        let data = mapping.socket_data.entry(identifier.clone()).or_default();
        data.hidden = key_socket.user_hidden;
        data.collapsed = key_socket.flag & SOCK_COLLAPSED != 0;
        self.data_by_socket.insert(key, identifier.clone());
        Some(identifier)
    }

    pub fn expose_socket(
        &mut self,
        mapping: &mut NodeTreeInterfaceMapping,
        dst_tree: &mut NodeTree,
        src_node: &Node,
        src_socket: &Socket,
        parent_panel: Option<&str>,
    ) {
        if !src_socket.available {
            return;
        }
        if self.params.skip_hidden && !src_socket.is_visible() {
            return;
        }
        let is_input = src_socket.is_input();
        let external_links = if self.params.add_external_links {
            let src_nodes = &self.src_nodes;
            get_socket_links(self.src_tree, &src_node.name, src_socket,
                             self.params.skip_hidden,
                             &|name| !src_nodes.contains(name))
        } else {
            Vec::new()
        };
        let internal_ref = NodeAndSocket {
            node: src_node.name.clone(),
            socket_identifier: src_socket.identifier.clone(),
            in_out: src_socket.in_out,
            link_muted: false,
            multi_input_sort_id: None,
        };
        if external_links.is_empty() {
            if !self.params.skip_unconnected {
                if let Some(id) = self.try_add_socket_data(
                    mapping, dst_tree, src_node, src_socket, is_input, parent_panel,
                ) {
                    mapping.socket_data.entry(id).or_default()
                        .internal_sockets.push(internal_ref);
                }
            }
            return;
        }
        let use_external_key = if is_input {
            !self.params.use_unique_input
        } else {
            self.params.use_unique_output
        };
        if use_external_key {
            for external in &external_links {
                let Some(ext_node) = self.src_tree.node(&external.node) else { continue };
                let Some(ext_socket) = external.find_socket(self.src_tree) else { continue };
                let ext_socket = ext_socket.clone();
                if let Some(id) = self.try_add_socket_data(
                    mapping, dst_tree, ext_node, &ext_socket, is_input, parent_panel,
                ) {
                    let data = mapping.socket_data.entry(id).or_default();
                    data.internal_sockets.push(internal_ref.clone());
                    data.external_sockets.push(external.clone());
                }
            }
        } else if let Some(id) = self.try_add_socket_data(
            mapping, dst_tree, src_node, src_socket, is_input, parent_panel,
        ) {
            let data = mapping.socket_data.entry(id).or_default();
            data.internal_sockets.push(internal_ref);
            data.external_sockets.extend(external_links);
        }
    }

    pub fn expose_panel(
        &mut self,
        mapping: &mut NodeTreeInterfaceMapping,
        dst_tree: &mut NodeTree,
        src_node: &Node,
        panel: &PanelDeclaration,
        parent_panel: Option<&str>,
    ) -> String {
        let identifier = format!("{}_{}", panel.name, dst_tree.interface_panels.len());
        dst_tree.interface_panels.push(InterfacePanel {
            name: panel.name.clone(),
            identifier: identifier.clone(),
            description: panel.description.clone(),
            default_closed: panel.default_collapsed,
            parent_panel: parent_panel.map(str::to_string),
        });
        let collapsed = src_node
            .panel_states
            .iter()
            .find(|s| s.identifier == panel.identifier)
            .map(|s| s.collapsed)
            .unwrap_or(false);
        mapping.panel_data.insert(identifier.clone(), InterfacePanelData { collapsed });
        identifier
    }
}

pub fn build_node_set_interface(
    params: &NodeSetInterfaceParams,
    src_tree: &NodeTree,
    src_node_names: &[String],
    dst_tree: &mut NodeTree,
) -> NodeTreeInterfaceMapping {
    let mut mapping = NodeTreeInterfaceMapping::default();
    let mut builder = NodeSetInterfaceBuilder::new(*params, src_tree, src_node_names);
    for name in src_node_names {
        let Some(node) = src_tree.node(name).cloned() else { continue };
        for socket in node.inputs.clone() {
            builder.expose_socket(&mut mapping, dst_tree, &node, &socket, None);
        }
        for socket in node.outputs.clone() {
            builder.expose_socket(&mut mapping, dst_tree, &node, &socket, None);
        }
    }
    mapping
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemDeclaration {
    Socket { identifier: String },
    Panel(PanelDeclaration),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelDeclaration {
    pub name: String,
    pub identifier: String,
    pub description: String,
    pub default_collapsed: bool,
    pub items: Vec<ItemDeclaration>,
}

fn expose_declaration_item_recursive(
    builder: &mut NodeSetInterfaceBuilder,
    mapping: &mut NodeTreeInterfaceMapping,
    dst_tree: &mut NodeTree,
    src_node: &Node,
    item: &ItemDeclaration,
    parent_panel: Option<&str>,
) {
    match item {
        ItemDeclaration::Socket { identifier } => {
            let socket = src_node
                .inputs
                .iter()
                .chain(src_node.outputs.iter())
                .find(|s| &s.identifier == identifier)
                .cloned();
            if let Some(socket) = socket {
                builder.expose_socket(mapping, dst_tree, src_node, &socket, parent_panel);
            }
        }
        ItemDeclaration::Panel(panel) => {
            let panel_id = builder.expose_panel(mapping, dst_tree, src_node, panel, parent_panel);
            for child in &panel.items {
                expose_declaration_item_recursive(
                    builder, mapping, dst_tree, src_node, child, Some(&panel_id),
                );
            }
        }
    }
}

pub fn build_node_declaration_interface(
    params: &NodeSetInterfaceParams,
    src_tree: &NodeTree,
    src_node: &Node,
    root_items: &[ItemDeclaration],
    dst_tree: &mut NodeTree,
) -> NodeTreeInterfaceMapping {
    let mut mapping = NodeTreeInterfaceMapping::default();
    let mut builder = NodeSetInterfaceBuilder::new(
        *params, src_tree, std::slice::from_ref(&src_node.name),
    );
    for item in root_items {
        expose_declaration_item_recursive(
            &mut builder, &mut mapping, dst_tree, src_node, item, None,
        );
    }
    mapping
}

fn make_socket_visible(tree: &mut NodeTree, node_name: &str, socket_id: &str, in_out: i16) {
    if let Some(node) = tree.node_mut(node_name) {
        let list = if in_out == SOCK_IN { &mut node.inputs } else { &mut node.outputs };
        if let Some(socket) = list.iter_mut().find(|s| s.identifier == socket_id) {
            socket.flag &= !SOCK_HIDDEN;
            socket.user_hidden = false;
        }
        for state in &mut node.panel_states {
            state.collapsed = false;
        }
    }
}

/// Add a link, unhiding sockets when at least one end is visible, and
/// shifting multi-input sort ids to make room.
pub fn add_link_and_make_visible(
    tree: &mut NodeTree,
    from: &NodeAndSocket,
    to: &NodeAndSocket,
    muted: bool,
    multi_input_sort_id: Option<i32>,
) {
    let from_hidden = from.find_socket(tree).map(|s| s.user_hidden).unwrap_or(false);
    let to_hidden = to.find_socket(tree).map(|s| s.user_hidden).unwrap_or(false);
    let from_collapsed =
        from.find_socket(tree).map(|s| s.panel_collapsed).unwrap_or(false);
    let to_collapsed = to.find_socket(tree).map(|s| s.panel_collapsed).unwrap_or(false);
    if !from_hidden || !to_hidden {
        if from_hidden || from_collapsed {
            make_socket_visible(tree, &from.node.clone(), &from.socket_identifier.clone(), from.in_out);
        }
        if to_hidden || to_collapsed {
            make_socket_visible(tree, &to.node.clone(), &to.socket_identifier.clone(), to.in_out);
        }
    }
    if let Some(sort_id) = multi_input_sort_id {
        let to_is_multi = to.find_socket(tree).map(|s| s.is_multi_input()).unwrap_or(false);
        if to_is_multi {
            for link in tree.links.iter_mut().filter(|l| {
                l.to_node == to.node && l.to_socket == to.socket_identifier
            }) {
                if link.multi_input_sort_id >= sort_id {
                    link.multi_input_sort_id += 1;
                }
            }
        }
    }
    tree.links.push(Link {
        from_node: from.node.clone(),
        from_socket: from.socket_identifier.clone(),
        to_node: to.node.clone(),
        to_socket: to.socket_identifier.clone(),
        muted,
        available: true,
        hidden: false,
        multi_input_sort_id: multi_input_sort_id.unwrap_or(0),
    });
}

/// Mapping for an existing group node: internal ends from the group tree,
/// external ends from the group node's own sockets.
pub fn map_group_node_interface(
    params: &NodeSetInterfaceParams,
    owner_tree: &NodeTree,
    group_node: &Node,
    group_tree: &NodeTree,
) -> NodeTreeInterfaceMapping {
    let mut mapping = NodeTreeInterfaceMapping::default();
    for panel in &group_tree.interface_panels {
        let collapsed = group_node
            .panel_states
            .iter()
            .find(|s| s.identifier == panel.identifier)
            .map(|s| s.collapsed)
            .unwrap_or(false);
        mapping.panel_data.insert(panel.identifier.clone(), InterfacePanelData { collapsed });
    }
    for io_socket in &group_tree.interface_sockets {
        let in_out = if io_socket.is_input { SOCK_IN } else { SOCK_OUT };
        let Some(group_socket) = group_node.socket_by_identifier(in_out, &io_socket.identifier)
        else {
            continue;
        };
        if !group_socket.available {
            continue;
        }
        if params.skip_hidden && !group_socket.is_visible() {
            continue;
        }
        let data = InterfaceSocketData {
            internal_sockets: get_internal_group_links(
                group_tree, io_socket, params.skip_hidden, &|_| true,
            ),
            external_sockets: get_socket_links(
                owner_tree, &group_node.name, group_socket, false, &|_| true,
            ),
            hidden: group_socket.user_hidden,
            collapsed: group_socket.flag & SOCK_COLLAPSED != 0,
        };
        mapping.socket_data.insert(io_socket.identifier.clone(), data);
    }
    mapping
}

/// When source and destination share an action, the destination's is
/// cleared so copied animation gets its own.
pub fn ensure_separate_actions(src: &NodeTree, dst: &mut NodeTree) -> bool {
    match (&src.action, &dst.action) {
        (Some(a), Some(b)) if a == b => {
            dst.action = None;
            true
        }
        _ => false,
    }
}

pub fn node_basepath(node_name: &str) -> String {
    format!("nodes[\"{node_name}\"]")
}

pub fn remap_pairing(
    dst_tree: &mut NodeTree,
    node_names: &[String],
    identifier_map: &HashMap<i32, i32>,
) {
    for name in node_names {
        if let Some(node) = dst_tree.node_mut(name) {
            if let Some(output_id) = node.zone_output_id {
                if output_id != 0 {
                    node.zone_output_id =
                        Some(identifier_map.get(&output_id).copied().unwrap_or(0));
                }
            }
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct NodeSetCopy {
    pub node_map: HashMap<String, String>,
    pub node_identifier_map: HashMap<i32, i32>,
    pub anim_basepaths: Vec<(String, String)>,
}

/// Copy the named nodes into the destination tree, recreating parents,
/// internal links and zone pairing, then centre the set on the origin
/// (grid-snapped).
pub fn copy_nodes(
    src_tree: &NodeTree,
    src_node_names: &[String],
    dst_tree: &mut NodeTree,
) -> NodeSetCopy {
    let mut result = NodeSetCopy::default();
    let mut new_names: Vec<String> = Vec::new();
    for name in src_node_names {
        let Some(src_node) = src_tree.node(name) else { continue };
        let mut dst_node = src_node.clone();
        dst_tree.next_identifier += 1;
        dst_node.identifier = dst_tree.next_identifier;
        if dst_tree.node(&dst_node.name).is_some() {
            dst_node.name = format!("{}.001", dst_node.name);
        }
        result.node_map.insert(name.clone(), dst_node.name.clone());
        result.node_identifier_map.insert(src_node.identifier, dst_node.identifier);
        result.anim_basepaths.push((
            node_basepath(&src_node.name),
            node_basepath(&dst_node.name),
        ));
        new_names.push(dst_node.name.clone());
        dst_tree.nodes.push(dst_node);
    }

    // Parent relationships.
    for (src_name, dst_name) in result.node_map.clone() {
        let parent = src_tree.node(&src_name).and_then(|n| n.parent.clone());
        let new_parent = parent.and_then(|p| result.node_map.get(&p).cloned());
        if let Some(node) = dst_tree.node_mut(&dst_name) {
            node.parent = new_parent;
        }
    }

    // Internal links.
    let src_set: HashSet<String> = src_node_names.iter().cloned().collect();
    let internal: Vec<Link> = find_internal_links(src_tree, &src_set, &|_| true)
        .into_iter()
        .cloned()
        .collect();
    for link in internal {
        let (Some(from_name), Some(to_name)) = (
            result.node_map.get(&link.from_node),
            result.node_map.get(&link.to_node),
        ) else {
            continue;
        };
        let from = NodeAndSocket {
            node: from_name.clone(),
            socket_identifier: link.from_socket.clone(),
            in_out: SOCK_OUT,
            link_muted: link.muted,
            multi_input_sort_id: None,
        };
        let to = NodeAndSocket {
            node: to_name.clone(),
            socket_identifier: link.to_socket.clone(),
            in_out: SOCK_IN,
            link_muted: link.muted,
            multi_input_sort_id: Some(link.multi_input_sort_id),
        };
        add_link_and_make_visible(dst_tree, &from, &to, link.muted,
                                  Some(link.multi_input_sort_id));
    }

    remap_pairing(dst_tree, &new_names, &result.node_identifier_map);

    if src_tree.name != dst_tree.name {
        ensure_separate_actions(src_tree, dst_tree);
    }

    let src_nodes: Vec<&Node> =
        src_node_names.iter().filter_map(|n| src_tree.node(n)).collect();
    if let Some(bounds) = node_location_bounds(&src_nodes) {
        let center = [
            nearest_node_grid_coord(bounds.center()[0]),
            nearest_node_grid_coord(bounds.center()[1]),
        ];
        for name in &new_names {
            if let Some(node) = dst_tree.node_mut(name) {
                node.location[0] -= center[0];
                node.location[1] -= center[1];
            }
        }
    }
    result
}

pub fn copy_by_predicate(
    src_tree: &NodeTree,
    predicate: &dyn Fn(&Node) -> bool,
    dst_tree: &mut NodeTree,
) -> NodeSetCopy {
    let names: Vec<String> = src_tree
        .nodes
        .iter()
        .filter(|n| predicate(n))
        .map(|n| n.name.clone())
        .collect();
    copy_nodes(src_tree, &names, dst_tree)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupInputOutputNodes {
    pub input_node: String,
    pub output_node: String,
}

/// Connect copied nodes to fresh Group Input/Output nodes per the mapping
/// and place those nodes at the bounding-box edges.
pub fn connect_copied_nodes_to_interface(
    dst_tree: &mut NodeTree,
    copied: &NodeSetCopy,
    io_mapping: &NodeTreeInterfaceMapping,
) -> GroupInputOutputNodes {
    let output_name = match dst_tree.group_output_node() {
        Some(node) => node.name.clone(),
        None => {
            let mut node = Node::new("Group Output", "NodeGroupOutput", 0);
            node.inputs = dst_tree
                .interface_sockets
                .iter()
                .filter(|s| s.is_output)
                .map(|s| Socket::new(&s.name, &s.socket_type, SOCK_IN))
                .collect();
            for (socket, iface) in node.inputs.iter_mut().zip(
                dst_tree.interface_sockets.iter().filter(|s| s.is_output),
            ) {
                socket.identifier = iface.identifier.clone();
            }
            dst_tree.nodes.push(node);
            "Group Output".to_string()
        }
    };
    let mut input_node = Node::new("Group Input", "NodeGroupInput", 0);
    input_node.outputs = dst_tree
        .interface_sockets
        .iter()
        .filter(|s| s.is_input)
        .map(|s| {
            let mut socket = Socket::new(&s.name, &s.socket_type, SOCK_OUT);
            socket.identifier = s.identifier.clone();
            socket
        })
        .collect();
    dst_tree.nodes.push(input_node);
    let input_name = "Group Input".to_string();

    for (identifier, data) in &io_mapping.socket_data {
        for origin in &data.internal_sockets {
            let Some(new_name) = copied.node_map.get(&origin.node) else { continue };
            let Some(new_node) = dst_tree.node(new_name) else { continue };
            if origin.find_socket_in_node(new_node).is_none() {
                continue;
            }
            let target = NodeAndSocket {
                node: new_name.clone(),
                socket_identifier: origin.socket_identifier.clone(),
                in_out: origin.in_out,
                link_muted: origin.link_muted,
                multi_input_sort_id: origin.multi_input_sort_id,
            };
            if origin.in_out == SOCK_IN {
                let from = NodeAndSocket {
                    node: input_name.clone(),
                    socket_identifier: identifier.clone(),
                    in_out: SOCK_OUT,
                    link_muted: origin.link_muted,
                    multi_input_sort_id: None,
                };
                add_link_and_make_visible(dst_tree, &from, &target, origin.link_muted,
                                          origin.multi_input_sort_id);
            } else {
                let to = NodeAndSocket {
                    node: output_name.clone(),
                    socket_identifier: identifier.clone(),
                    in_out: SOCK_IN,
                    link_muted: origin.link_muted,
                    multi_input_sort_id: None,
                };
                add_link_and_make_visible(dst_tree, &target, &to, origin.link_muted, None);
            }
        }
    }

    let (bounds, location_bounds) = {
        let copied_nodes: Vec<&Node> = copied
            .node_map
            .values()
            .filter_map(|n| dst_tree.node(n))
            .collect();
        (node_bounds(&copied_nodes), node_location_bounds(&copied_nodes))
    };
    if let Some(bounds) = bounds {
        if let Some(node) = dst_tree.node_mut(&input_name) {
            node.location[0] = bounds.min[0] - 200.0;
        }
        if let Some(node) = dst_tree.node_mut(&output_name) {
            node.location[0] = bounds.max[0] + 60.0;
        }
    }
    if let Some(bounds) = location_bounds {
        let center_y = nearest_node_grid_coord(bounds.center()[1]);
        if let Some(node) = dst_tree.node_mut(&input_name) {
            node.location[1] = center_y;
        }
        if let Some(node) = dst_tree.node_mut(&output_name) {
            node.location[1] = center_y;
        }
    }
    GroupInputOutputNodes { input_node: input_name, output_node: output_name }
}

/// Socket type info needed for conversion checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SocketTypeInfo {
    pub base_type: i16,
    pub is_static: bool,
}

pub fn socket_types_need_conversion(
    from_type: &str,
    to_type: &str,
    lookup: &dyn Fn(&str) -> Option<SocketTypeInfo>,
) -> bool {
    let (Some(from), Some(to)) = (lookup(from_type), lookup(to_type)) else {
        return true;
    };
    if from.is_static != to.is_static {
        return true;
    }
    if !from.is_static {
        return from_type != to_type;
    }
    from.base_type != to.base_type
}

pub fn any_link_need_conversion(
    links: &[NodeAndSocket],
    tree: &NodeTree,
    io_socket: &InterfaceSocket,
    lookup: &dyn Fn(&str) -> Option<SocketTypeInfo>,
) -> bool {
    links.iter().any(|link| {
        link.find_socket(tree)
            .map(|s| socket_types_need_conversion(&s.idname, &io_socket.socket_type, lookup))
            .unwrap_or(false)
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProxyKind {
    None,
    ImplicitInput,
    ConstInput,
    Converter,
    Reroute,
}

/// Whether an interface socket needs a proxy node, and of what kind.
pub fn proxy_kind_needed(
    io_socket: &InterfaceSocket,
    incoming_empty: bool,
    outgoing_empty: bool,
    incoming_needs_conversion: bool,
    outgoing_needs_conversion: bool,
    src_socket_has_default: bool,
    is_closure_type: bool,
    has_implicit_input_node: bool,
    has_const_input_node: bool,
    has_converter_node: bool,
) -> ProxyKind {
    if outgoing_empty {
        return ProxyKind::None;
    }
    if incoming_empty {
        if io_socket.structure_type == StructureType::Grid
            || io_socket.structure_type == StructureType::List
        {
            return ProxyKind::None;
        }
        if has_implicit_input_node {
            return ProxyKind::ImplicitInput;
        }
        if !src_socket_has_default || is_closure_type {
            return ProxyKind::None;
        }
        if has_const_input_node {
            return ProxyKind::ConstInput;
        }
        return ProxyKind::Reroute;
    }
    if incoming_needs_conversion && outgoing_needs_conversion {
        if has_converter_node {
            ProxyKind::Converter
        } else {
            ProxyKind::Reroute
        }
    } else {
        ProxyKind::None
    }
}

pub fn find_proxy_node_sockets(node: &Node) -> (Option<String>, Option<String>) {
    let input = node
        .inputs
        .iter()
        .find(|s| s.available && !s.user_hidden)
        .map(|s| s.identifier.clone());
    let output = node
        .outputs
        .iter()
        .find(|s| s.available && !s.user_hidden)
        .map(|s| s.identifier.clone());
    (input, output)
}

/// Reconnect a group node to the external sockets recorded in the mapping,
/// restoring socket visibility and panel collapse state.
pub fn connect_group_node_to_external_sockets(
    owner_tree: &mut NodeTree,
    group_node_name: &str,
    group_tree: &NodeTree,
    io_mapping: &NodeTreeInterfaceMapping,
) {
    let Some(group_node) = owner_tree.node(group_node_name).cloned() else { return };
    for socket in &group_node.inputs {
        let Some(iface) = group_tree
            .interface_sockets
            .iter()
            .find(|s| s.is_input && s.identifier == socket.identifier)
        else {
            continue;
        };
        let Some(data) = io_mapping.socket_data.get(&iface.identifier) else { continue };
        for link in &data.external_sockets {
            let to = NodeAndSocket {
                node: group_node_name.to_string(),
                socket_identifier: socket.identifier.clone(),
                in_out: SOCK_IN,
                link_muted: link.link_muted,
                multi_input_sort_id: None,
            };
            add_link_and_make_visible(owner_tree, link, &to, link.link_muted, None);
        }
        if let Some(node) = owner_tree.node_mut(group_node_name) {
            if let Some(s) = node.inputs.iter_mut().find(|s| s.identifier == socket.identifier) {
                s.user_hidden = data.hidden;
                if data.collapsed {
                    s.flag |= SOCK_COLLAPSED;
                } else {
                    s.flag &= !SOCK_COLLAPSED;
                }
            }
        }
    }
    for socket in &group_node.outputs {
        let Some(iface) = group_tree
            .interface_sockets
            .iter()
            .find(|s| s.is_output && s.identifier == socket.identifier)
        else {
            continue;
        };
        let Some(data) = io_mapping.socket_data.get(&iface.identifier) else { continue };
        for link in &data.external_sockets {
            let from = NodeAndSocket {
                node: group_node_name.to_string(),
                socket_identifier: socket.identifier.clone(),
                in_out: SOCK_OUT,
                link_muted: link.link_muted,
                multi_input_sort_id: None,
            };
            add_link_and_make_visible(owner_tree, &from, link, link.link_muted,
                                      link.multi_input_sort_id);
        }
        if let Some(node) = owner_tree.node_mut(group_node_name) {
            if let Some(s) = node.outputs.iter_mut().find(|s| s.identifier == socket.identifier) {
                s.user_hidden = data.hidden;
                if data.collapsed {
                    s.flag |= SOCK_COLLAPSED;
                } else {
                    s.flag &= !SOCK_COLLAPSED;
                }
            }
        }
    }
    if let Some(node) = owner_tree.node_mut(group_node_name) {
        for state in &mut node.panel_states {
            if let Some(data) = io_mapping.panel_data.get(&state.identifier) {
                state.collapsed = data.collapsed;
            }
        }
    }
}

/// Generates fresh nested-ref ids not colliding with existing ones, using
/// a simple deterministic generator seeded by the caller.
pub struct NestedNodeRefIdGenerator {
    used: HashSet<i32>,
    state: u64,
}

impl NestedNodeRefIdGenerator {
    pub fn new(used_refs: &[NestedNodeRef], seed: u64) -> Self {
        Self {
            used: used_refs.iter().map(|r| r.id).collect(),
            state: if seed == 0 { 0x9e37_79b9_7f4a_7c15 } else { seed },
        }
    }
    pub fn next_id(&mut self) -> i32 {
        loop {
            // xorshift64*
            self.state ^= self.state >> 12;
            self.state ^= self.state << 25;
            self.state ^= self.state >> 27;
            let value = (self.state.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 33) as i32;
            let candidate = value & i32::MAX;
            if self.used.insert(candidate) {
                return candidate;
            }
        }
    }
}

pub fn append_nested_node_refs(tree: &mut NodeTree, refs: Vec<NestedNodeRef>) {
    tree.nested_node_refs.extend(refs);
}

/// After moving nodes into a group, refs that pointed at moved nodes get a
/// new ref inside the group and the parent ref points at the group node.
pub fn update_nested_node_refs_after_moving_nodes_into_group(
    src_tree: &mut NodeTree,
    group_node_identifier: i32,
    dst_tree: &mut NodeTree,
    copied: &NodeSetCopy,
    seed: u64,
) {
    let mut generator = NestedNodeRefIdGenerator::new(&dst_tree.nested_node_refs, seed);
    let mut new_group_refs = Vec::new();
    for reference in &mut src_tree.nested_node_refs {
        let Some(new_node_id) = copied.node_identifier_map.get(&reference.node_id) else {
            continue;
        };
        let new_ref_id = generator.next_id();
        let mut new_ref = reference.clone();
        new_ref.id = new_ref_id;
        new_ref.node_id = *new_node_id;
        new_group_refs.push(new_ref);
        reference.node_id = group_node_identifier;
        reference.id_in_node = new_ref_id;
    }
    append_nested_node_refs(dst_tree, new_group_refs);
}

/// After ungrouping, refs through the group node point directly at the
/// copied node again.
pub fn update_nested_node_refs_after_ungroup(
    dst_tree: &mut NodeTree,
    group_node_identifier: i32,
    src_tree: &NodeTree,
    copied: &NodeSetCopy,
) {
    for reference in &mut dst_tree.nested_node_refs {
        if reference.node_id != group_node_identifier {
            continue;
        }
        let Some(src_ref) = src_tree.find_nested_node_ref(reference.id_in_node) else {
            continue;
        };
        let Some(dst_node_id) = copied.node_identifier_map.get(&src_ref.node_id) else {
            continue;
        };
        reference.node_id = *dst_node_id;
        reference.id_in_node = src_ref.id_in_node;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> NodeTree {
        let mut a = Node::new("A", "NodeA", 1);
        a.location = [0.0, 0.0];
        a.outputs = vec![Socket::new("Out", "NodeSocketFloat", SOCK_OUT)];
        let mut b = Node::new("B", "NodeB", 2);
        b.location = [300.0, 100.0];
        b.inputs = vec![Socket::new("In", "NodeSocketFloat", SOCK_IN)];
        NodeTree {
            name: "Src".into(),
            nodes: vec![a, b],
            links: vec![Link {
                from_node: "A".into(), from_socket: "Out".into(),
                to_node: "B".into(), to_socket: "In".into(),
                muted: false, available: true, hidden: false,
                multi_input_sort_id: 0,
            }],
            next_identifier: 2,
            ..Default::default()
        }
    }

    #[test]
    fn bounds_and_copy() {
        let src = fixture();
        let nodes: Vec<&Node> = src.nodes.iter().collect();
        assert_eq!(node_location_bounds(&nodes).unwrap().center(), [150.0, 50.0]);
        let mut dst = NodeTree { name: "Dst".into(), next_identifier: 10, ..Default::default() };
        let copied = copy_nodes(&src, &["A".into(), "B".into()], &mut dst);
        assert_eq!(copied.node_map.len(), 2);
        assert_eq!(dst.links.len(), 1);
        // Centred: locations shifted by the grid-snapped centre (160, 60).
        assert_eq!(dst.node("A").unwrap().location, [-160.0, -60.0]);
    }

    #[test]
    fn interface_build() {
        let src = fixture();
        let mut dst = NodeTree::default();
        let params = NodeSetInterfaceParams {
            add_external_links: true,
            ..Default::default()
        };
        let mapping = build_node_set_interface(&params, &src, &["B".into()], &mut dst);
        assert_eq!(dst.interface_sockets.len(), 1);
        assert!(dst.interface_sockets[0].is_input);
        let data = mapping.socket_data.values().next().unwrap();
        assert_eq!(data.external_sockets.len(), 1);
        assert_eq!(data.external_sockets[0].node, "A");
    }

    #[test]
    fn conversion_and_proxy() {
        let lookup = |name: &str| match name {
            "NodeSocketFloat" => Some(SocketTypeInfo { base_type: 0, is_static: true }),
            "NodeSocketInt" => Some(SocketTypeInfo { base_type: 6, is_static: true }),
            _ => None,
        };
        assert!(socket_types_need_conversion("NodeSocketFloat", "NodeSocketInt", &lookup));
        assert!(!socket_types_need_conversion("NodeSocketFloat", "NodeSocketFloat", &lookup));
        assert!(socket_types_need_conversion("Unknown", "NodeSocketFloat", &lookup));
        let io = InterfaceSocket {
            name: "X".into(), identifier: "X".into(),
            socket_type: "NodeSocketFloat".into(),
            is_input: true, is_output: false, parent_panel: None,
            default_input: 0, structure_type: StructureType::Single,
        };
        assert_eq!(
            proxy_kind_needed(&io, true, false, false, false, true, false, false, true, false),
            ProxyKind::ConstInput
        );
        assert_eq!(
            proxy_kind_needed(&io, false, true, true, true, true, false, false, false, true),
            ProxyKind::None
        );
    }

    #[test]
    fn nested_refs_roundtrip() {
        let mut src = NodeTree {
            nested_node_refs: vec![NestedNodeRef { id: 5, node_id: 1, id_in_node: 0 }],
            ..Default::default()
        };
        let mut group_tree = NodeTree::default();
        let copied = NodeSetCopy {
            node_identifier_map: [(1, 42)].into_iter().collect(),
            ..Default::default()
        };
        update_nested_node_refs_after_moving_nodes_into_group(
            &mut src, 99, &mut group_tree, &copied, 12345);
        assert_eq!(src.nested_node_refs[0].node_id, 99);
        assert_eq!(group_tree.nested_node_refs.len(), 1);
        assert_eq!(group_tree.nested_node_refs[0].node_id, 42);

        let mut dst = src.clone();
        let copied_back = NodeSetCopy {
            node_identifier_map: [(42, 7)].into_iter().collect(),
            ..Default::default()
        };
        update_nested_node_refs_after_ungroup(&mut dst, 99, &group_tree, &copied_back);
        assert_eq!(dst.nested_node_refs[0].node_id, 7);
    }
}
