//! Node-tree update: change tagging (`BKE_ntree_update_tag_*`), tree
//! relations (group users, modifier/strip/compositor users), update
//! ordering so used trees update before their users, and the per-tree
//! update pass — socket link/use tags, individual node updates,
//! internal (mute) links by type priority, socket values, runtime
//! flag propagation, menu enum propagation, socket shapes, link
//! validation, output-change detection, nested node references and
//! panel toggle names. Interface/output changes propagate to
//! dependent trees and modifier interfaces.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/node_tree_update.cc";
pub const ORIGINAL_LINES: usize = 2502;
pub const STATUS: &str = "written-partial: Main database traversal, RNA/SRNA regeneration, depsgraph relations tagging, node declaration/socket sync, compositor/sequencer/modifier interface updates, gizmo and reference-lifetime/structure inference passes, and full shader link validation are modelled as data/callbacks instead of subsystem calls";

// Changed flags (internal eNodeTreeChangedFlag).
pub const NTREE_CHANGED_NOTHING: i32 = 0;
pub const NTREE_CHANGED_ANY: i32 = 1 << 1;
pub const NTREE_CHANGED_NODE_PROPERTY: i32 = 1 << 2;
pub const NTREE_CHANGED_NODE_OUTPUT: i32 = 1 << 3;
pub const NTREE_CHANGED_LINK: i32 = 1 << 4;
pub const NTREE_CHANGED_REMOVED_NODE: i32 = 1 << 5;
pub const NTREE_CHANGED_REMOVED_SOCKET: i32 = 1 << 6;
pub const NTREE_CHANGED_SOCKET_PROPERTY: i32 = 1 << 7;
pub const NTREE_CHANGED_INTERNAL_LINK: i32 = 1 << 8;
pub const NTREE_CHANGED_PARENT: i32 = 1 << 9;
pub const NTREE_CHANGED_ALL: i32 = -1;

// Socket datatypes (DNA eNodeSocketDatatype subset).
pub const SOCK_CUSTOM: i16 = -1;
pub const SOCK_FLOAT: i16 = 0;
pub const SOCK_VECTOR: i16 = 1;
pub const SOCK_RGBA: i16 = 2;
pub const SOCK_SHADER: i16 = 3;
pub const SOCK_BOOLEAN: i16 = 4;
pub const SOCK_INT: i16 = 6;
pub const SOCK_STRING: i16 = 7;
pub const SOCK_GEOMETRY: i16 = 10;
pub const SOCK_ROTATION: i16 = 14;
pub const SOCK_MENU: i16 = 15;
pub const SOCK_CLOSURE: i16 = 18;

pub const SOCK_IS_LINKED: i32 = 1 << 9;

// Display shapes (DNA eNodeSocketDisplayShape).
pub const SOCK_DISPLAY_SHAPE_CIRCLE: i8 = 0;
pub const SOCK_DISPLAY_SHAPE_SQUARE: i8 = 1;
pub const SOCK_DISPLAY_SHAPE_DIAMOND: i8 = 2;
pub const SOCK_DISPLAY_SHAPE_CIRCLE_DOT: i8 = 3;
pub const SOCK_DISPLAY_SHAPE_SQUARE_DOT: i8 = 4;
pub const SOCK_DISPLAY_SHAPE_DIAMOND_DOT: i8 = 5;
pub const SOCK_DISPLAY_SHAPE_LINE: i8 = 6;
pub const SOCK_DISPLAY_SHAPE_VOLUME_GRID: i8 = 7;
pub const SOCK_DISPLAY_SHAPE_LIST: i8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StructureType {
    Single,
    Dynamic,
    Field,
    Grid,
    List,
}

pub fn structure_type_display_shape(structure_type: StructureType) -> i8 {
    match structure_type {
        StructureType::Single => SOCK_DISPLAY_SHAPE_LINE,
        StructureType::Dynamic => SOCK_DISPLAY_SHAPE_CIRCLE,
        StructureType::Field => SOCK_DISPLAY_SHAPE_DIAMOND,
        StructureType::Grid => SOCK_DISPLAY_SHAPE_VOLUME_GRID,
        StructureType::List => SOCK_DISPLAY_SHAPE_LIST,
    }
}

/// Priority for connecting an input of type `from` internally to an
/// output of type `to` when a node is muted. Negative: never connect.
pub fn internal_link_type_priority(from: i16, from_idname: &str, to: i16, to_idname: &str) -> i32 {
    let priority = match to {
        SOCK_RGBA | SOCK_VECTOR => match from {
            SOCK_RGBA if to == SOCK_RGBA => 4,
            SOCK_VECTOR if to == SOCK_VECTOR => 4,
            SOCK_FLOAT => 3,
            SOCK_INT => 2,
            SOCK_BOOLEAN => 1,
            _ => -1,
        },
        SOCK_FLOAT | SOCK_INT | SOCK_BOOLEAN => {
            if from == to {
                5
            } else {
                match from {
                    SOCK_FLOAT | SOCK_INT | SOCK_BOOLEAN => 4,
                    SOCK_RGBA => 2,
                    SOCK_VECTOR => 1,
                    _ => -1,
                }
                // Exact upstream ordering for the cross cases:
                // float<-int 4, float<-bool 3; int<-float 4,
                // int<-bool 3; bool<-int 4, bool<-float 3.
                .min(match (to, from) {
                    (SOCK_FLOAT, SOCK_BOOLEAN) => 3,
                    (SOCK_INT, SOCK_BOOLEAN) => 3,
                    (SOCK_BOOLEAN, SOCK_FLOAT) => 3,
                    _ => 4,
                })
            }
        }
        SOCK_ROTATION => match from {
            SOCK_ROTATION => 3,
            SOCK_VECTOR => 2,
            SOCK_FLOAT => 1,
            _ => -1,
        },
        _ => {
            if to == from && (to != SOCK_CUSTOM || from_idname == to_idname) {
                1
            } else {
                -1
            }
        }
    };
    priority
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeKind {
    Shader,
    Geometry,
    Composit,
    Texture,
    Undefined,
}

#[derive(Clone, Debug, Default)]
pub struct MenuValue {
    pub items: Vec<String>,
    pub has_conflict: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClosureValueKind {
    None,
    FloatCurve,
    VectorCurves,
    RgbCurves,
    ColorRamp,
}

#[derive(Clone, Debug)]
pub struct Socket {
    pub name: String,
    pub identifier: String,
    pub node: usize,
    pub is_input: bool,
    pub datatype: i16,
    pub idname: String,
    pub available: bool,
    pub flag: i32,
    pub changed_flag: i32,
    pub linked: Vec<usize>,
    /// First directly linked link index, for inputs.
    pub link: Option<usize>,
    pub display_shape: i8,
    pub structure_type: StructureType,
    pub no_mute_links: bool,
    pub menu: Option<MenuValue>,
    pub closure_kind: Option<ClosureValueKind>,
    pub has_curve_mapping: bool,
    pub has_color_ramp: bool,
    /// Panel-toggle interface name to sync, if any.
    pub panel_toggle_name: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ViewerItem {
    pub identifier: String,
    pub auto_remove: bool,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub identifier: i32,
    pub idname: String,
    pub muted: bool,
    pub undefined: bool,
    pub changed_flag: i32,
    pub inputs: Vec<usize>,
    pub outputs: Vec<usize>,
    /// Referenced group tree index, if this is a group node.
    pub group_tree: Option<usize>,
    /// Referenced ID (for id-changed tagging).
    pub referenced_id: Option<u64>,
    pub internal_links: Vec<(usize, usize)>, // (input, output) socket indices
    pub preview_dirty: bool,
    pub is_zone_input: bool,
    pub zone_output_node: Option<usize>,
    pub viewer_items: Vec<ViewerItem>,
    pub has_image_animation: bool,
    pub is_material_output: bool,
    pub is_simulation_zone: bool,
    pub update_count: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub from_node: usize,
    pub from_socket: usize,
    pub to_node: usize,
    pub to_socket: usize,
    pub available: bool,
    pub muted: bool,
    pub valid: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NestedNodePath {
    pub node_id: i32,
    pub id_in_node: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NestedNodeRef {
    pub id: i32,
    pub path: NestedNodePath,
}

#[derive(Clone, Debug)]
pub struct NodeTree {
    pub name: String,
    pub kind: TreeKind,
    pub nodes: Vec<Node>,
    pub sockets: Vec<Socket>,
    pub links: Vec<Link>,
    pub changed_flag: i32,
    pub interface_changed: bool,
    pub topology_cache_dirty: bool,
    pub zones_cache_dirty: bool,
    pub inference_cache_dirty: bool,
    pub lazy_function_graph_dirty: bool,
    pub runtime_flag: u32,
    pub link_errors: Vec<(usize, String)>,
    pub invalid_zone_output_node_ids: Vec<i32>,
    pub nested_node_refs: Vec<NestedNodeRef>,
    pub next_nested_id: i32,
    pub is_updating: bool,
    /// Interface menu items by identifier, for enum propagation.
    pub interface_menu_items: HashMap<String, MenuValue>,
    pub eval_dependencies: Vec<u64>,
    pub eval_dependencies_changed: bool,
}

pub const NTREE_RUNTIME_FLAG_HAS_IMAGE_ANIMATION: u32 = 1 << 0;
pub const NTREE_RUNTIME_FLAG_HAS_MATERIAL_OUTPUT: u32 = 1 << 1;
pub const NTREE_RUNTIME_FLAG_HAS_SIMULATION_ZONE: u32 = 1 << 2;

impl NodeTree {
    pub fn new(name: &str, kind: TreeKind) -> Self {
        Self {
            name: name.to_owned(),
            kind,
            nodes: Vec::new(),
            sockets: Vec::new(),
            links: Vec::new(),
            changed_flag: NTREE_CHANGED_NOTHING,
            interface_changed: false,
            topology_cache_dirty: true,
            zones_cache_dirty: true,
            inference_cache_dirty: true,
            lazy_function_graph_dirty: false,
            runtime_flag: 0,
            link_errors: Vec::new(),
            invalid_zone_output_node_ids: Vec::new(),
            nested_node_refs: Vec::new(),
            next_nested_id: 1,
            is_updating: false,
            interface_menu_items: HashMap::new(),
            eval_dependencies: Vec::new(),
            eval_dependencies_changed: false,
        }
    }

    pub fn add_node(
        &mut self,
        identifier: i32,
        idname: &str,
        inputs: Vec<(&str, i16)>,
        outputs: Vec<(&str, i16)>,
    ) -> usize {
        let node_index = self.nodes.len();
        let mut input_indices = Vec::new();
        for (name, datatype) in inputs {
            input_indices.push(self.sockets.len());
            self.sockets.push(Socket {
                name: name.to_owned(),
                identifier: name.to_owned(),
                node: node_index,
                is_input: true,
                datatype,
                idname: String::new(),
                available: true,
                flag: 0,
                changed_flag: 0,
                linked: Vec::new(),
                link: None,
                display_shape: SOCK_DISPLAY_SHAPE_CIRCLE,
                structure_type: StructureType::Dynamic,
                no_mute_links: false,
                menu: (datatype == SOCK_MENU).then(MenuValue::default),
                closure_kind: (datatype == SOCK_CLOSURE).then_some(ClosureValueKind::None),
                has_curve_mapping: false,
                has_color_ramp: false,
                panel_toggle_name: None,
            });
        }
        let mut output_indices = Vec::new();
        for (name, datatype) in outputs {
            output_indices.push(self.sockets.len());
            self.sockets.push(Socket {
                name: name.to_owned(),
                identifier: name.to_owned(),
                node: node_index,
                is_input: false,
                datatype,
                idname: String::new(),
                available: true,
                flag: 0,
                changed_flag: 0,
                linked: Vec::new(),
                link: None,
                display_shape: SOCK_DISPLAY_SHAPE_CIRCLE,
                structure_type: StructureType::Dynamic,
                no_mute_links: false,
                menu: (datatype == SOCK_MENU).then(MenuValue::default),
                closure_kind: (datatype == SOCK_CLOSURE).then_some(ClosureValueKind::None),
                has_curve_mapping: false,
                has_color_ramp: false,
                panel_toggle_name: None,
            });
        }
        self.nodes.push(Node {
            identifier,
            idname: idname.to_owned(),
            muted: false,
            undefined: false,
            changed_flag: 0,
            inputs: input_indices,
            outputs: output_indices,
            group_tree: None,
            referenced_id: None,
            internal_links: Vec::new(),
            preview_dirty: false,
            is_zone_input: false,
            zone_output_node: None,
            viewer_items: Vec::new(),
            has_image_animation: false,
            is_material_output: false,
            is_simulation_zone: false,
            update_count: 0,
        });
        node_index
    }

    pub fn add_link(&mut self, from_socket: usize, to_socket: usize) -> usize {
        let link = Link {
            from_node: self.sockets[from_socket].node,
            from_socket,
            to_node: self.sockets[to_socket].node,
            to_socket,
            available: true,
            muted: false,
            valid: true,
        };
        self.links.push(link);
        let index = self.links.len() - 1;
        self.sockets[from_socket].linked.push(to_socket);
        self.sockets[to_socket].linked.push(from_socket);
        index
    }

    pub fn is_changed(&self) -> bool {
        self.changed_flag != NTREE_CHANGED_NOTHING || self.interface_changed
    }
    pub fn node_by_id(&self, identifier: i32) -> Option<usize> {
        self.nodes.iter().position(|n| n.identifier == identifier)
    }
}

// ---- Tagging API -------------------------------------------------

fn add_tree_tag(tree: &mut NodeTree, flag: i32) {
    tree.changed_flag |= flag;
    tree.topology_cache_dirty = true;
    tree.zones_cache_dirty = true;
    tree.inference_cache_dirty = true;
}
fn add_node_tag(tree: &mut NodeTree, node: usize, flag: i32) {
    add_tree_tag(tree, flag);
    if let Some(node) = tree.nodes.get_mut(node) {
        node.changed_flag |= flag;
    }
}
fn add_socket_tag(tree: &mut NodeTree, socket: usize, flag: i32) {
    add_tree_tag(tree, flag);
    if let Some(socket) = tree.sockets.get_mut(socket) {
        socket.changed_flag |= flag;
    }
}

pub fn ntree_update_tag_all(tree: &mut NodeTree) {
    add_tree_tag(tree, NTREE_CHANGED_ANY);
}
pub fn ntree_update_tag_node_property(tree: &mut NodeTree, node: usize) {
    add_node_tag(tree, node, NTREE_CHANGED_NODE_PROPERTY);
}
pub fn ntree_update_tag_node_new(tree: &mut NodeTree, node: usize) {
    add_node_tag(tree, node, NTREE_CHANGED_NODE_PROPERTY);
}
pub fn ntree_update_tag_node_type(tree: &mut NodeTree, node: usize) {
    add_node_tag(tree, node, NTREE_CHANGED_NODE_PROPERTY);
}
pub fn ntree_update_tag_socket_property(tree: &mut NodeTree, socket: usize) {
    add_socket_tag(tree, socket, NTREE_CHANGED_SOCKET_PROPERTY);
}
pub fn ntree_update_tag_socket_new(tree: &mut NodeTree, socket: usize) {
    add_socket_tag(tree, socket, NTREE_CHANGED_SOCKET_PROPERTY);
}
pub fn ntree_update_tag_socket_removed(tree: &mut NodeTree) {
    add_tree_tag(tree, NTREE_CHANGED_REMOVED_SOCKET);
}
pub fn ntree_update_tag_socket_type(tree: &mut NodeTree, socket: usize) {
    add_socket_tag(tree, socket, NTREE_CHANGED_SOCKET_PROPERTY);
}
pub fn ntree_update_tag_socket_availability(tree: &mut NodeTree, socket: usize) {
    add_socket_tag(tree, socket, NTREE_CHANGED_SOCKET_PROPERTY);
}
pub fn ntree_update_tag_node_removed(tree: &mut NodeTree) {
    add_tree_tag(tree, NTREE_CHANGED_REMOVED_NODE);
}
pub fn ntree_update_tag_node_mute(tree: &mut NodeTree, node: usize) {
    add_node_tag(tree, node, NTREE_CHANGED_NODE_PROPERTY);
}
pub fn ntree_update_tag_node_internal_link(tree: &mut NodeTree, node: usize) {
    add_node_tag(tree, node, NTREE_CHANGED_INTERNAL_LINK);
}
pub fn ntree_update_tag_link_changed(tree: &mut NodeTree) {
    add_tree_tag(tree, NTREE_CHANGED_LINK);
}
pub fn ntree_update_tag_link_removed(tree: &mut NodeTree) {
    add_tree_tag(tree, NTREE_CHANGED_LINK);
}
pub fn ntree_update_tag_link_added(tree: &mut NodeTree, _link: usize) {
    add_tree_tag(tree, NTREE_CHANGED_LINK);
}
pub fn ntree_update_tag_link_mute(tree: &mut NodeTree, _link: usize) {
    add_tree_tag(tree, NTREE_CHANGED_LINK);
}
pub fn ntree_update_tag_active_output_changed(tree: &mut NodeTree) {
    add_tree_tag(tree, NTREE_CHANGED_ANY);
}
pub fn ntree_update_tag_missing_runtime_data(tree: &mut NodeTree) {
    add_tree_tag(tree, NTREE_CHANGED_ALL);
}
pub fn ntree_update_tag_parent_change(tree: &mut NodeTree, node: usize) {
    add_node_tag(tree, node, NTREE_CHANGED_PARENT);
}
pub fn ntree_update_tag_image_user_changed(tree: &mut NodeTree) {
    add_tree_tag(tree, NTREE_CHANGED_ANY);
}

/// Tag every node referencing `id` across all trees.
pub fn ntree_update_tag_id_changed(trees: &mut [NodeTree], id: u64) {
    for tree in trees {
        let nodes: Vec<usize> = tree
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.referenced_id == Some(id))
            .map(|(i, _)| i)
            .collect();
        for node in nodes {
            add_node_tag(tree, node, NTREE_CHANGED_NODE_PROPERTY);
        }
    }
}

// ---- Relations ---------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Main {
    pub trees: Vec<NodeTree>,
    /// (object name, tree index) geometry-nodes modifier users.
    pub modifier_users: Vec<(String, usize)>,
    /// (scene/strip label, tree index) compositor strip users.
    pub strip_users: Vec<(String, usize)>,
    pub scene_compositor_users: Vec<(String, usize)>,
    pub is_updating_node_trees: bool,
}

#[derive(Clone, Debug, Default)]
pub struct NodeTreeRelations {
    pub group_node_users: HashMap<usize, Vec<(usize, usize)>>, // tree -> (user tree, node)
    pub modifier_users: HashMap<usize, Vec<String>>,
    pub strip_users: HashMap<usize, Vec<String>>,
    pub scene_compositor_users: HashMap<usize, Vec<String>>,
}

impl NodeTreeRelations {
    pub fn build(main: &Main) -> Self {
        let mut relations = Self::default();
        for (tree_index, tree) in main.trees.iter().enumerate() {
            for (node_index, node) in tree.nodes.iter().enumerate() {
                if let Some(group) = node.group_tree {
                    relations
                        .group_node_users
                        .entry(group)
                        .or_default()
                        .push((tree_index, node_index));
                }
            }
        }
        for (label, tree) in &main.modifier_users {
            relations.modifier_users.entry(*tree).or_default().push(label.clone());
        }
        for (label, tree) in &main.strip_users {
            relations.strip_users.entry(*tree).or_default().push(label.clone());
        }
        for (label, tree) in &main.scene_compositor_users {
            relations
                .scene_compositor_users
                .entry(*tree)
                .or_default()
                .push(label.clone());
        }
        relations
    }
    pub fn group_users(&self, tree: usize) -> &[(usize, usize)] {
        self.group_node_users.get(&tree).map_or(&[], Vec::as_slice)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TreeUpdateResult {
    pub interface_changed: bool,
    pub output_changed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ToposortMark {
    None,
    Temporary,
    Permanent,
}

/// Trees reachable from roots through group users, ordered so used
/// trees come before their users. Returns (order, cycle_detected).
pub fn tree_update_order(
    relations: &NodeTreeRelations,
    roots: &[usize],
) -> (Vec<usize>, bool) {
    let mut reachable: HashSet<usize> = HashSet::new();
    let mut stack: Vec<usize> = roots.to_vec();
    while let Some(tree) = stack.pop() {
        if reachable.insert(tree) {
            for &(user_tree, _) in relations.group_users(tree) {
                stack.push(user_tree);
            }
        }
    }
    fn visit(
        tree: usize,
        relations: &NodeTreeRelations,
        marks: &mut HashMap<usize, ToposortMark>,
        sorted: &mut Vec<usize>,
    ) -> bool {
        match marks.get(&tree) {
            Some(ToposortMark::Permanent) => return true,
            Some(ToposortMark::Temporary) => return false,
            _ => {}
        }
        marks.insert(tree, ToposortMark::Temporary);
        let mut ok = true;
        for &(user_tree, _) in relations.group_users(tree) {
            if !visit(user_tree, relations, marks, sorted) {
                ok = false;
            }
        }
        sorted.push(tree);
        marks.insert(tree, ToposortMark::Permanent);
        ok
    }
    let mut marks = HashMap::new();
    let mut sorted = Vec::new();
    let mut cycle = false;
    let mut ordered_roots: Vec<usize> = reachable.into_iter().collect();
    ordered_roots.sort_unstable();
    for tree in ordered_roots {
        if marks.get(&tree).is_none() && !visit(tree, relations, &mut marks, &mut sorted) {
            cycle = true;
        }
    }
    sorted.reverse();
    (sorted, cycle)
}

// ---- Per-tree update pieces --------------------------------------

fn update_socket_link_and_use(tree: &mut NodeTree) {
    for socket_index in 0..tree.sockets.len() {
        if tree.sockets[socket_index].is_input {
            tree.sockets[socket_index].link = tree
                .links
                .iter()
                .position(|l| l.to_socket == socket_index);
        }
        let linked = !tree.sockets[socket_index].linked.is_empty();
        if linked {
            tree.sockets[socket_index].flag |= SOCK_IS_LINKED;
        } else {
            tree.sockets[socket_index].flag &= !SOCK_IS_LINKED;
        }
    }
}

fn should_update_individual_node(tree: &NodeTree, node_index: usize) -> bool {
    if tree.changed_flag & NTREE_CHANGED_ANY != 0 {
        return true;
    }
    let node = &tree.nodes[node_index];
    if node.changed_flag & NTREE_CHANGED_NODE_PROPERTY != 0 {
        return true;
    }
    if tree.changed_flag & NTREE_CHANGED_LINK != 0 {
        return true;
    }
    if tree.interface_changed
        && matches!(node.idname.as_str(), "NodeGroupInput" | "NodeGroupOutput")
    {
        return true;
    }
    if node.is_zone_input {
        if let Some(output) = node.zone_output_node {
            if tree.nodes[output].changed_flag & NTREE_CHANGED_NODE_PROPERTY != 0 {
                return true;
            }
        }
    }
    false
}

fn remove_unused_viewer_sockets(tree: &mut NodeTree, node_index: usize) {
    let mut remove: Vec<usize> = Vec::new();
    for (i, item) in tree.nodes[node_index].viewer_items.iter().enumerate() {
        if !item.auto_remove {
            continue;
        }
        let socket = tree.nodes[node_index]
            .inputs
            .iter()
            .copied()
            .find(|&s| tree.sockets[s].identifier == item.identifier);
        if let Some(socket) = socket {
            if tree.sockets[socket].linked.is_empty() {
                remove.push(i);
            }
        }
    }
    for i in remove.into_iter().rev() {
        tree.nodes[node_index].viewer_items.remove(i);
    }
}

fn find_internally_linked_input(tree: &NodeTree, node_index: usize, output: usize) -> Option<usize> {
    let output_socket = &tree.sockets[output];
    let mut selected: Option<usize> = None;
    let mut selected_priority = -1;
    let mut selected_is_linked = false;
    for &input in &tree.nodes[node_index].inputs {
        let input_socket = &tree.sockets[input];
        if !input_socket.available {
            continue;
        }
        let priority = internal_link_type_priority(
            input_socket.datatype,
            &input_socket.idname,
            output_socket.datatype,
            &output_socket.idname,
        );
        if priority < 0 {
            continue;
        }
        let is_linked = !input_socket.linked.is_empty();
        let is_preferred =
            priority > selected_priority || (is_linked && !selected_is_linked);
        if is_preferred {
            selected = Some(input);
            selected_priority = priority;
            selected_is_linked = is_linked;
        }
    }
    selected
}

fn update_internal_links(tree: &mut NodeTree) {
    for node_index in 0..tree.nodes.len() {
        if !should_update_individual_node(tree, node_index) {
            continue;
        }
        let mut expected: Vec<(usize, usize)> = Vec::new();
        for &output in &tree.nodes[node_index].outputs.clone() {
            if !tree.sockets[output].available || tree.sockets[output].no_mute_links {
                continue;
            }
            if let Some(input) = find_internally_linked_input(tree, node_index, output) {
                expected.push((input, output));
            }
        }
        if tree.nodes[node_index].internal_links != expected {
            tree.nodes[node_index].internal_links = expected;
            ntree_update_tag_node_internal_link(tree, node_index);
        }
    }
}

fn ensure_socket_values(tree: &mut NodeTree) {
    for socket in &mut tree.sockets {
        if socket.datatype == SOCK_CLOSURE {
            match socket.closure_kind {
                Some(ClosureValueKind::None) | None => {
                    socket.has_curve_mapping = false;
                    socket.has_color_ramp = false;
                }
                Some(
                    ClosureValueKind::FloatCurve
                    | ClosureValueKind::VectorCurves
                    | ClosureValueKind::RgbCurves,
                ) => {
                    socket.has_curve_mapping = true;
                    socket.has_color_ramp = false;
                }
                Some(ClosureValueKind::ColorRamp) => {
                    socket.has_curve_mapping = false;
                    socket.has_color_ramp = true;
                }
            }
        }
    }
}

fn propagate_runtime_flags(main: &Main, tree_index: usize) -> u32 {
    let tree = &main.trees[tree_index];
    let mut flag = 0;
    for node in &tree.nodes {
        if let Some(group) = node.group_tree {
            if group < main.trees.len() && group != tree_index {
                flag |= main.trees[group].runtime_flag;
            }
        }
        if node.has_image_animation {
            flag |= NTREE_RUNTIME_FLAG_HAS_IMAGE_ANIMATION;
        }
        if node.is_material_output {
            flag |= NTREE_RUNTIME_FLAG_HAS_MATERIAL_OUTPUT;
        }
        if node.is_simulation_zone {
            flag |= NTREE_RUNTIME_FLAG_HAS_SIMULATION_ZONE;
        }
    }
    flag
}

fn update_socket_shapes(tree: &mut NodeTree) {
    for node in &tree.nodes {
        let reroute = node.idname == "NodeReroute";
        for &socket_index in node.inputs.iter().chain(&node.outputs) {
            let socket = &mut tree.sockets[socket_index];
            socket.display_shape = if reroute {
                SOCK_DISPLAY_SHAPE_CIRCLE
            } else {
                structure_type_display_shape(socket.structure_type)
            };
        }
    }
}

/// Propagate menu enum items along links and into the interface;
/// conflicting item sets are flagged. Returns whether the interface
/// changed.
fn propagate_enum_definitions(tree: &mut NodeTree) -> bool {
    // Fixpoint over links between menu sockets.
    loop {
        let mut changed = false;
        for link in tree.links.clone() {
            let (from, to) = (link.from_socket, link.to_socket);
            if tree.sockets[from].datatype != SOCK_MENU
                || tree.sockets[to].datatype != SOCK_MENU
                || !tree.sockets[from].available
                || !tree.sockets[to].available
            {
                continue;
            }
            let source_items = tree.sockets[from]
                .menu
                .as_ref()
                .map(|m| m.items.clone())
                .unwrap_or_default();
            if source_items.is_empty() {
                continue;
            }
            let target = tree.sockets[to].menu.get_or_insert_with(MenuValue::default);
            if target.items.is_empty() {
                target.items = source_items;
                changed = true;
            } else if target.items != source_items && !target.has_conflict {
                target.has_conflict = true;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // Group input/output menu sockets sync with the interface.
    let mut interface_changed = false;
    for node in &tree.nodes {
        if !matches!(node.idname.as_str(), "NodeGroupInput" | "NodeGroupOutput") {
            continue;
        }
        let sockets: Vec<usize> = if node.idname == "NodeGroupInput" {
            node.outputs.clone()
        } else {
            node.inputs.clone()
        };
        for socket_index in sockets {
            let socket = &tree.sockets[socket_index];
            if socket.datatype != SOCK_MENU || !socket.available {
                continue;
            }
            if let Some(menu) = &socket.menu {
                let entry = tree
                    .interface_menu_items
                    .entry(socket.identifier.clone())
                    .or_default();
                if entry.items != menu.items || entry.has_conflict != menu.has_conflict {
                    *entry = menu.clone();
                    interface_changed = true;
                }
            }
        }
    }
    interface_changed
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShaderNodeAncestorFlags(pub u32);
impl ShaderNodeAncestorFlags {
    pub const NONE: u32 = 0;
    pub const SHADER_MATERIAL_OUTPUT: u32 = 1 << 0;
    pub const AOV_OUTPUT: u32 = 1 << 1;
    pub const OTHER_OUTPUT: u32 = 1 << 2;
    pub const SHADER_TO_RGB: u32 = 1 << 3;
    pub const LIGHT_ACCUMULATION_COLOR: u32 = 1 << 4;
}

fn is_lighting_node(idname: &str) -> bool {
    matches!(
        idname,
        "ShaderNodeLightAccumulation"
            | "ShaderNodeLightInfo"
            | "ShaderNodeLightEvaluation"
            | "ShaderNodeShadowRaycast"
    )
}

/// Validate links: structure-shape compatibility and, for shader
/// trees, lighting nodes feeding material output through ShaderToRGB
/// style paths (modelled ancestor flags).
fn update_link_validation(tree: &mut NodeTree) {
    tree.link_errors.clear();
    for (link_index, link) in tree.links.iter().enumerate() {
        let from = &tree.sockets[link.from_socket];
        let to = &tree.sockets[link.to_socket];
        if let Some(error) = structure_type_link_error(from.display_shape, to.display_shape) {
            tree.link_errors.push((link_index, error.to_owned()));
            continue;
        }
        if tree.kind == TreeKind::Shader {
            let from_node = &tree.nodes[link.from_node];
            let to_node = &tree.nodes[link.to_node];
            if is_lighting_node(&from_node.idname)
                && to_node.idname == "ShaderNodeOutputMaterial"
            {
                tree.link_errors.push((
                    link_index,
                    "Lighting node cannot connect directly to material output".to_owned(),
                ));
            }
        }
    }
}

pub fn structure_type_link_error(from_shape: i8, to_shape: i8) -> Option<&'static str> {
    // Circle (dynamic) accepts/provides anything; line (single) can
    // feed field/grid/list; otherwise shapes must match.
    if from_shape == SOCK_DISPLAY_SHAPE_CIRCLE || to_shape == SOCK_DISPLAY_SHAPE_CIRCLE {
        return None;
    }
    if from_shape == to_shape {
        return None;
    }
    if from_shape == SOCK_DISPLAY_SHAPE_LINE {
        return None;
    }
    Some(match to_shape {
        SOCK_DISPLAY_SHAPE_LINE => "Cannot connect to a single value socket",
        SOCK_DISPLAY_SHAPE_DIAMOND => "Cannot connect to a field socket",
        SOCK_DISPLAY_SHAPE_VOLUME_GRID => "Cannot connect to a grid socket",
        SOCK_DISPLAY_SHAPE_LIST => "Cannot connect to a list socket",
        _ => "Incompatible socket structure types",
    })
}

fn is_output_node(tree: &NodeTree, node: &Node) -> bool {
    match tree.kind {
        TreeKind::Geometry => node.idname == "NodeGroupOutput",
        TreeKind::Shader => node.idname.starts_with("ShaderNodeOutput"),
        TreeKind::Composit => {
            node.idname.starts_with("CompositorNodeOutput")
                || node.idname == "NodeGroupOutput"
        }
        _ => node.idname == "NodeGroupOutput",
    }
}

fn check_if_output_changed(tree: &NodeTree) -> bool {
    if tree.changed_flag & NTREE_CHANGED_ANY != 0 {
        return true;
    }
    if tree.changed_flag & (NTREE_CHANGED_LINK | NTREE_CHANGED_REMOVED_NODE) != 0 {
        // Link changes may or may not affect outputs; upstream checks
        // socket topology hashes, modelled here by flag inspection of
        // output-feeding sockets below.
    }
    for node in &tree.nodes {
        if is_output_node(tree, node) {
            if node.changed_flag != NTREE_CHANGED_NOTHING {
                return true;
            }
            for &input in &node.inputs {
                if tree.sockets[input].changed_flag != NTREE_CHANGED_NOTHING {
                    return true;
                }
                for &linked in &tree.sockets[input].linked {
                    let source_node = &tree.nodes[tree.sockets[linked].node];
                    if source_node.changed_flag == NTREE_CHANGED_NOTHING {
                        continue;
                    }
                    // Internal-link-only and parent-only changes of an
                    // unmuted node do not change its output.
                    if !source_node.muted
                        && source_node.changed_flag == NTREE_CHANGED_INTERNAL_LINK
                    {
                        continue;
                    }
                    if source_node.changed_flag == NTREE_CHANGED_PARENT {
                        continue;
                    }
                    if source_node.muted
                        && source_node.changed_flag == NTREE_CHANGED_NODE_PROPERTY
                    {
                        continue;
                    }
                    return true;
                }
            }
        }
    }
    tree.changed_flag & NTREE_CHANGED_NODE_OUTPUT != 0
}

/// Rebuild nested node references from group nodes (recursively
/// through referenced trees), keeping ids stable for known paths.
/// Returns whether the set of references changed.
fn update_nested_node_refs(main: &mut Main, tree_index: usize) -> bool {
    fn collect(
        main: &Main,
        tree_index: usize,
        prefix: Option<NestedNodePath>,
        out: &mut Vec<NestedNodePath>,
        depth: usize,
    ) {
        if depth > 32 {
            return;
        }
        for node in &main.trees[tree_index].nodes {
            let path = match prefix {
                None => NestedNodePath { node_id: node.identifier, id_in_node: 0 },
                Some(parent) => NestedNodePath {
                    node_id: parent.node_id,
                    id_in_node: node.identifier,
                },
            };
            if let Some(group) = node.group_tree {
                if group < main.trees.len() {
                    out.push(path);
                    collect(main, group, Some(path), out, depth + 1);
                }
            }
        }
    }
    let mut paths = Vec::new();
    collect(main, tree_index, None, &mut paths, 0);
    let tree = &mut main.trees[tree_index];
    let old_paths: HashSet<NestedNodePath> =
        tree.nested_node_refs.iter().map(|r| r.path).collect();
    let new_paths: HashSet<NestedNodePath> = paths.iter().copied().collect();
    if old_paths == new_paths {
        return false;
    }
    let mut refs = Vec::new();
    for path in paths {
        let id = tree
            .nested_node_refs
            .iter()
            .find(|r| r.path == path)
            .map(|r| r.id)
            .unwrap_or_else(|| {
                let id = tree.next_nested_id;
                tree.next_nested_id += 1;
                id
            });
        refs.push(NestedNodeRef { id, path });
    }
    tree.nested_node_refs = refs;
    true
}

fn update_panel_toggle_names(tree: &mut NodeTree) -> bool {
    let mut changed = false;
    for socket in &mut tree.sockets {
        if let Some(toggle_name) = &socket.panel_toggle_name {
            if socket.name != *toggle_name {
                socket.name = toggle_name.clone();
                changed = true;
            }
        }
    }
    changed
}

fn reset_changed_flags(tree: &mut NodeTree) {
    tree.changed_flag = NTREE_CHANGED_NOTHING;
    tree.interface_changed = false;
    for node in &mut tree.nodes {
        node.changed_flag = NTREE_CHANGED_NOTHING;
    }
    for socket in &mut tree.sockets {
        socket.changed_flag = NTREE_CHANGED_NOTHING;
    }
}

fn update_tree(main: &mut Main, tree_index: usize) -> TreeUpdateResult {
    let mut result = TreeUpdateResult::default();
    {
        let tree = &mut main.trees[tree_index];
        tree.link_errors.clear();
        tree.invalid_zone_output_node_ids.clear();
        if tree.changed_flag & NTREE_CHANGED_ANY != 0 {
            result.interface_changed = true;
            result.output_changed = true;
        }
        if update_panel_toggle_names(tree) {
            result.interface_changed = true;
        }
        update_socket_link_and_use(tree);
        // Individual nodes.
        for node_index in 0..tree.nodes.len() {
            if should_update_individual_node(tree, node_index) {
                if tree.nodes[node_index].idname == "GeometryNodeViewer" {
                    remove_unused_viewer_sockets(tree, node_index);
                }
                tree.nodes[node_index].update_count += 1;
            }
        }
        update_internal_links(tree);
        // Generic update callback: previews dirty when tree changed.
        if tree.changed_flag != NTREE_CHANGED_NOTHING {
            for node in &mut tree.nodes {
                node.preview_dirty = true;
            }
        }
        ensure_socket_values(tree);
    }
    let runtime_flag = propagate_runtime_flags(main, tree_index);
    main.trees[tree_index].runtime_flag = runtime_flag;
    {
        let tree = &mut main.trees[tree_index];
        if matches!(tree.kind, TreeKind::Geometry | TreeKind::Composit | TreeKind::Shader)
            && propagate_enum_definitions(tree)
        {
            result.interface_changed = true;
        }
        if matches!(tree.kind, TreeKind::Geometry | TreeKind::Composit) {
            update_socket_shapes(tree);
            if tree.eval_dependencies_changed {
                tree.eval_dependencies_changed = false;
            }
        }
        result.output_changed = check_if_output_changed(tree);
        update_socket_link_and_use(tree);
        update_link_validation(tree);
        if tree.interface_changed {
            result.interface_changed = true;
        }
    }
    if update_nested_node_refs(main, tree_index) {
        result.interface_changed = true;
    }
    result
}

#[derive(Clone, Debug, Default)]
pub struct UpdateReport {
    pub updated_trees: Vec<usize>,
    pub results: HashMap<usize, TreeUpdateResult>,
    /// Modifier/strip/compositor users whose interface must sync.
    pub interface_users_to_sync: Vec<String>,
    pub relations_need_update: bool,
}

/// Update all changed trees (or only `roots` and their dependents).
pub fn ntree_update(main: &mut Main, roots: Option<&[usize]>) -> UpdateReport {
    let mut report = UpdateReport::default();
    if main.is_updating_node_trees {
        return report;
    }
    main.is_updating_node_trees = true;
    let root_trees: Vec<usize> = match roots {
        Some(roots) => roots.to_vec(),
        None => main
            .trees
            .iter()
            .enumerate()
            .filter(|(_, tree)| tree.is_changed())
            .map(|(i, _)| i)
            .collect(),
    };
    if root_trees.is_empty() {
        main.is_updating_node_trees = false;
        return report;
    }
    // Single-tree fast path when nothing propagates.
    let mut is_single_tree_update = false;
    if root_trees.len() == 1 {
        let tree_index = root_trees[0];
        if !main.trees[tree_index].is_changed() {
            main.is_updating_node_trees = false;
            return report;
        }
        let result = update_tree(main, tree_index);
        report.results.insert(tree_index, result);
        report.updated_trees.push(tree_index);
        if !result.interface_changed && !result.output_changed {
            is_single_tree_update = true;
        }
    }
    let relations = NodeTreeRelations::build(main);
    if !is_single_tree_update {
        let (order, _cycle) = tree_update_order(&relations, &root_trees);
        for tree_index in order {
            if !main.trees[tree_index].is_changed()
                && !report.results.contains_key(&tree_index)
            {
                continue;
            }
            if !report.results.contains_key(&tree_index) {
                let result = update_tree(main, tree_index);
                report.results.insert(tree_index, result);
                report.updated_trees.push(tree_index);
            }
            let result = report.results[&tree_index];
            for &(user_tree, user_node) in relations.group_users(tree_index) {
                if result.output_changed {
                    let tree = &mut main.trees[user_tree];
                    add_node_tag(tree, user_node, NTREE_CHANGED_NODE_OUTPUT);
                }
                if result.interface_changed {
                    let tree = &mut main.trees[user_tree];
                    add_node_tag(tree, user_node, NTREE_CHANGED_NODE_PROPERTY);
                }
            }
        }
    }
    // Finalise: reset flags, sync dependent interfaces, callbacks.
    let updated: Vec<usize> = report.results.keys().copied().collect();
    for tree_index in updated {
        let result = report.results[&tree_index];
        if result.interface_changed {
            match main.trees[tree_index].kind {
                TreeKind::Geometry => {
                    if let Some(users) = relations.modifier_users.get(&tree_index) {
                        report.interface_users_to_sync.extend(users.iter().cloned());
                    }
                }
                TreeKind::Composit => {
                    if let Some(users) = relations.strip_users.get(&tree_index) {
                        report.interface_users_to_sync.extend(users.iter().cloned());
                    }
                    if let Some(users) = relations.scene_compositor_users.get(&tree_index) {
                        report.interface_users_to_sync.extend(users.iter().cloned());
                    }
                }
                _ => {}
            }
            report.relations_need_update = true;
        }
        if result.output_changed {
            main.trees[tree_index].lazy_function_graph_dirty = true;
        }
        reset_changed_flags(&mut main.trees[tree_index]);
    }
    main.is_updating_node_trees = false;
    report
}

pub fn ntree_update_after_single_tree_change(main: &mut Main, tree_index: usize) -> UpdateReport {
    ntree_update(main, Some(&[tree_index]))
}

pub fn ntree_update_without_main(tree: &mut NodeTree) -> TreeUpdateResult {
    if tree.is_updating {
        return TreeUpdateResult::default();
    }
    tree.is_updating = true;
    let mut main = Main { trees: vec![std::mem::replace(tree, NodeTree::new("", TreeKind::Undefined))], ..Default::default() };
    let report = ntree_update(&mut main, Some(&[0]));
    let result = report.results.get(&0).copied().unwrap_or_default();
    *tree = main.trees.into_iter().next().unwrap();
    tree.is_updating = false;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal_link_priorities() {
        assert_eq!(internal_link_type_priority(SOCK_RGBA, "", SOCK_RGBA, ""), 4);
        assert_eq!(internal_link_type_priority(SOCK_FLOAT, "", SOCK_RGBA, ""), 3);
        assert_eq!(internal_link_type_priority(SOCK_BOOLEAN, "", SOCK_FLOAT, ""), 3);
        assert_eq!(internal_link_type_priority(SOCK_INT, "", SOCK_BOOLEAN, ""), 4);
        assert_eq!(internal_link_type_priority(SOCK_VECTOR, "", SOCK_ROTATION, ""), 2);
        assert_eq!(internal_link_type_priority(SOCK_GEOMETRY, "", SOCK_FLOAT, ""), -1);
        assert_eq!(internal_link_type_priority(SOCK_GEOMETRY, "", SOCK_GEOMETRY, ""), 1);
        assert_eq!(internal_link_type_priority(SOCK_CUSTOM, "A", SOCK_CUSTOM, "B"), -1);
        assert_eq!(internal_link_type_priority(SOCK_CUSTOM, "A", SOCK_CUSTOM, "A"), 1);
    }

    fn group_main() -> Main {
        // Tree 0: group with output. Tree 1: uses group, feeds output.
        let mut group = NodeTree::new("Group", TreeKind::Geometry);
        let value = group.add_node(1, "FunctionNodeInputFloat", vec![], vec![("Value", SOCK_FLOAT)]);
        let out = group.add_node(
            2,
            "NodeGroupOutput",
            vec![("Value", SOCK_FLOAT), ("", SOCK_FLOAT)],
            vec![],
        );
        let from = group.nodes[value].outputs[0];
        let to = group.nodes[out].inputs[0];
        group.add_link(from, to);

        let mut user = NodeTree::new("User", TreeKind::Geometry);
        let group_node = user.add_node(1, "GeometryNodeGroup", vec![], vec![("Value", SOCK_FLOAT)]);
        user.nodes[group_node].group_tree = Some(0);
        let out = user.add_node(
            2,
            "NodeGroupOutput",
            vec![("Value", SOCK_FLOAT), ("", SOCK_FLOAT)],
            vec![],
        );
        let from = user.nodes[group_node].outputs[0];
        let to = user.nodes[out].inputs[0];
        user.add_link(from, to);

        Main {
            trees: vec![group, user],
            modifier_users: vec![("Object.Modifier".to_owned(), 1)],
            ..Default::default()
        }
    }

    #[test]
    fn update_order_used_before_user_and_propagation() {
        let mut main = group_main();
        ntree_update_tag_all(&mut main.trees[0]);
        let report = ntree_update(&mut main, None);
        assert_eq!(report.updated_trees.first(), Some(&0));
        assert!(report.results[&0].interface_changed);
        assert!(report.results[&0].output_changed);
        // User tree got tagged and updated after the group.
        assert!(report.updated_trees.contains(&1));
        assert!(main.trees[0].lazy_function_graph_dirty);
        assert_eq!(main.trees[0].changed_flag, NTREE_CHANGED_NOTHING);
    }

    #[test]
    fn tagging_sets_cache_dirty() {
        let mut tree = NodeTree::new("T", TreeKind::Shader);
        let node = tree.add_node(1, "ShaderNodeValue", vec![], vec![("Value", SOCK_FLOAT)]);
        tree.topology_cache_dirty = false;
        ntree_update_tag_node_property(&mut tree, node);
        assert!(tree.topology_cache_dirty);
        assert!(tree.is_changed());
        assert_eq!(
            tree.nodes[node].changed_flag & NTREE_CHANGED_NODE_PROPERTY,
            NTREE_CHANGED_NODE_PROPERTY
        );
    }

    #[test]
    fn internal_links_choose_best_input() {
        let mut tree = NodeTree::new("T", TreeKind::Shader);
        let node = tree.add_node(
            1,
            "ShaderNodeMath",
            vec![("Bool", SOCK_BOOLEAN), ("Float", SOCK_FLOAT)],
            vec![("Color", SOCK_RGBA)],
        );
        ntree_update_tag_all(&mut tree);
        let mut main = Main { trees: vec![tree], ..Default::default() };
        ntree_update(&mut main, None);
        let internal = &main.trees[0].nodes[node].internal_links;
        assert_eq!(internal.len(), 1);
        // Float input (priority 3) beats bool (priority 1) for color.
        assert_eq!(internal[0].0, main.trees[0].nodes[node].inputs[1]);
    }

    #[test]
    fn menu_enum_propagation_and_conflict() {
        let mut tree = NodeTree::new("T", TreeKind::Geometry);
        let a = tree.add_node(1, "NodeMenuSwitch", vec![], vec![("Menu", SOCK_MENU)]);
        let b = tree.add_node(2, "NodeMenuSwitch", vec![("Menu", SOCK_MENU)], vec![]);
        let from = tree.nodes[a].outputs[0];
        let to = tree.nodes[b].inputs[0];
        tree.add_link(from, to);
        tree.sockets[from].menu = Some(MenuValue {
            items: vec!["A".into(), "B".into()],
            has_conflict: false,
        });
        assert!(!propagate_enum_definitions(&mut tree));
        assert_eq!(
            tree.sockets[to].menu.as_ref().unwrap().items,
            vec!["A".to_owned(), "B".to_owned()]
        );
        tree.sockets[from].menu = Some(MenuValue {
            items: vec!["C".into()],
            has_conflict: false,
        });
        propagate_enum_definitions(&mut tree);
        assert!(tree.sockets[to].menu.as_ref().unwrap().has_conflict);
    }

    #[test]
    fn structure_shape_link_errors() {
        assert!(structure_type_link_error(
            SOCK_DISPLAY_SHAPE_DIAMOND,
            SOCK_DISPLAY_SHAPE_LINE
        )
        .is_some());
        assert!(structure_type_link_error(
            SOCK_DISPLAY_SHAPE_LINE,
            SOCK_DISPLAY_SHAPE_DIAMOND
        )
        .is_none());
        assert!(structure_type_link_error(
            SOCK_DISPLAY_SHAPE_CIRCLE,
            SOCK_DISPLAY_SHAPE_LIST
        )
        .is_none());
    }
}
