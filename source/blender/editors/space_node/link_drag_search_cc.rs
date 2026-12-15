//! Link-drag search: gathering compatible node/group/asset operations for
//! a dragged socket, filtering them, and placing the created node.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/link_drag_search.cc";
pub const ORIGINAL_LINES: u32 = 599;
pub const STATUS: &str =
    "written-partial: popup block, asset import and translate operator modelled as plans";

/// DNA socket direction bits and datatype ids.
pub const SOCK_IN: i16 = 1 << 0;
pub const SOCK_OUT: i16 = 1 << 1;
pub const SOCK_CUSTOM: i16 = -1;
pub const MENU_ARROW_SEP: &str = " \u{25b8} ";
pub const TRANSLATE_OPERATOR: &str = "NODE_OT_translate_attach_remove_on_cancel";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub internal: bool,
}

pub const TEST_OPERATOR: OperatorDef = OperatorDef {
    idname: "NODE_OT_link_drag_operation_test",
    name: "Link Drag Operation Test",
    description: "Run a node link-drag operation for testing",
    internal: true,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Socket {
    pub name: String,
    pub identifier: String,
    pub in_out: i16,
    pub datatype: i16,
    pub hidden: bool,
}

impl Socket {
    pub fn is_input(&self) -> bool {
        self.in_out == SOCK_IN
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub idname: String,
    pub location: [f32; 2],
    pub width: f32,
    pub selected: bool,
    pub inputs: Vec<Socket>,
    pub outputs: Vec<Socket>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfaceSocket {
    pub name: String,
    pub identifier: String,
    pub is_input: bool,
    pub is_output: bool,
    pub datatype: i16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkOpKind {
    /// Operation contributed by a node type declaration.
    NodeType { node_idname: String, socket_name: String },
    Reroute,
    /// Create a new group input from the dragged socket.
    NewGroupInput,
    /// Reuse an existing interface input.
    ExistingGroupInput { identifier: String },
    /// Instantiate a node-group asset and link the named socket.
    Asset { asset_name: String, socket_name: String, socket_is_input: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocketLinkOperation {
    pub name: String,
    pub weight: i32,
    pub kind: LinkOpKind,
}

impl SocketLinkOperation {
    pub fn new(name: impl Into<String>, kind: LinkOpKind) -> Self {
        Self { name: name.into(), weight: 0, kind }
    }
}

#[derive(Debug, Clone)]
pub struct LinkDragSearchStorage {
    pub from_node_name: String,
    pub from_socket: Socket,
    pub cursor: [f32; 2],
    pub search_link_ops: Vec<SocketLinkOperation>,
    pub search: String,
    pub update_items_tag: bool,
}

impl LinkDragSearchStorage {
    pub fn new(from_node_name: &str, from_socket: Socket, cursor: [f32; 2]) -> Self {
        Self {
            from_node_name: from_node_name.to_string(),
            from_socket,
            cursor,
            search_link_ops: Vec::new(),
            search: String::new(),
            update_items_tag: true,
        }
    }
    pub fn in_out(&self) -> i16 {
        self.from_socket.in_out
    }
}

/// Asset-list reading notifiers invalidate the gathered operations.
pub fn link_drag_search_listen_fn(
    storage: &mut LinkDragSearchStorage,
    category_is_asset: bool,
    data_is_list_reading: bool,
) {
    if category_is_asset && data_is_list_reading {
        storage.update_items_tag = true;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkPlan {
    pub from_node: String,
    pub from_socket: String,
    pub to_node: String,
    pub to_socket: String,
}

/// Reroute insertion: direction decides which side the reroute feeds.
pub fn add_reroute_node_plan(
    node_name: &str,
    socket: &Socket,
    reroute_name: &str,
) -> LinkPlan {
    if socket.is_input() {
        LinkPlan {
            from_node: reroute_name.to_string(),
            from_socket: "Output".to_string(),
            to_node: node_name.to_string(),
            to_socket: socket.name.clone(),
        }
    } else {
        LinkPlan {
            from_node: node_name.to_string(),
            from_socket: socket.name.clone(),
            to_node: reroute_name.to_string(),
            to_socket: "Input".to_string(),
        }
    }
}

/// Visibility plan for a fresh Group Input node: hide the new socket in all
/// other group-input nodes and every pre-existing socket in the new node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupInputVisibility {
    pub hide_in_other_nodes: String,
    pub show_in_new_node: String,
    pub hide_others_in_new_node: bool,
    pub move_default_value: bool,
}

pub fn add_group_input_node_plan(new_identifier: &str) -> GroupInputVisibility {
    GroupInputVisibility {
        hide_in_other_nodes: new_identifier.to_string(),
        show_in_new_node: new_identifier.to_string(),
        hide_others_in_new_node: true,
        move_default_value: true,
    }
}

pub fn add_existing_group_input_plan(
    node_name: &str,
    socket: &Socket,
    interface_socket: &InterfaceSocket,
    group_input_name: &str,
) -> (LinkPlan, GroupInputVisibility) {
    (
        LinkPlan {
            from_node: group_input_name.to_string(),
            from_socket: interface_socket.name.clone(),
            to_node: node_name.to_string(),
            to_socket: socket.name.clone(),
        },
        GroupInputVisibility {
            hide_in_other_nodes: String::new(),
            show_in_new_node: interface_socket.identifier.clone(),
            hide_others_in_new_node: true,
            move_default_value: false,
        },
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetSocketMeta {
    pub identifier: String,
    pub name: Option<String>,
    pub datatype: Option<i16>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetMeta {
    pub name: String,
    pub tree_type: Option<i32>,
    pub inputs: Option<Vec<AssetSocketMeta>>,
    pub outputs: Option<Vec<AssetSocketMeta>>,
}

/// Operations from one asset's stored socket metadata. Weights decrease so
/// earlier sockets sort first; duplicate socket names are skipped.
pub fn search_link_ops_for_asset_metadata(
    tree_type: i32,
    socket: &Socket,
    asset: &AssetMeta,
    validate_link: &dyn Fn(i16, i16) -> bool,
    ops: &mut Vec<SocketLinkOperation>,
) {
    if asset.tree_type != Some(tree_type) {
        return;
    }
    // The new node needs the opposite direction from the dragged socket.
    let need_input = !socket.is_input();
    let sockets = if need_input { &asset.inputs } else { &asset.outputs };
    let Some(sockets) = sockets else { return };
    let mut weight = -1;
    let mut seen_names: Vec<String> = Vec::new();
    for meta in sockets {
        let Some(datatype) = meta.datatype else { continue };
        let (from, to) = if socket.is_input() {
            (datatype, socket.datatype)
        } else {
            (socket.datatype, datatype)
        };
        if !validate_link(from, to) {
            continue;
        }
        let name = meta.name.clone().unwrap_or_else(|| meta.identifier.clone());
        if seen_names.contains(&name) {
            continue;
        }
        seen_names.push(name.clone());
        ops.push(SocketLinkOperation {
            name: format!("{}{}{}", asset.name, MENU_ARROW_SEP, name),
            weight,
            kind: LinkOpKind::Asset {
                asset_name: asset.name.clone(),
                socket_name: name,
                socket_is_input: need_input,
            },
        });
        weight -= 1;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeTypeCandidate {
    pub idname: String,
    pub ui_name: String,
    pub poll_ok: bool,
    pub add_ui_poll_ok: bool,
    pub ops: Vec<SocketLinkOperation>,
}

#[derive(Debug, Clone)]
pub struct GatherContext {
    pub tree_type: i32,
    pub is_node_group: bool,
    pub interface_sockets: Vec<InterfaceSocket>,
    pub assets: Vec<AssetMeta>,
}

/// Full gathering order: node-type operations, reroute, group inputs
/// (only for inputs of a real group), then asset operations.
pub fn gather_socket_link_operations(
    ctx: &GatherContext,
    socket: &Socket,
    node_types: &[NodeTypeCandidate],
    validate_link: &dyn Fn(i16, i16) -> bool,
) -> Vec<SocketLinkOperation> {
    let mut ops = Vec::new();
    for candidate in node_types {
        if !candidate.poll_ok || !candidate.add_ui_poll_ok {
            continue;
        }
        if candidate.ui_name.ends_with("(Legacy)") {
            continue;
        }
        ops.extend(candidate.ops.iter().cloned());
    }

    ops.push(SocketLinkOperation::new("Reroute", LinkOpKind::Reroute));

    if ctx.is_node_group && socket.is_input() {
        ops.push(SocketLinkOperation::new("Group Input", LinkOpKind::NewGroupInput));
        let mut weight = -1;
        for iface in &ctx.interface_sockets {
            if !iface.is_input {
                continue;
            }
            if !validate_link(iface.datatype, socket.datatype) {
                continue;
            }
            ops.push(SocketLinkOperation {
                name: format!("Group Input{}{}", MENU_ARROW_SEP, iface.name),
                weight,
                kind: LinkOpKind::ExistingGroupInput {
                    identifier: iface.identifier.clone(),
                },
            });
            weight -= 1;
        }
    }

    for asset in &ctx.assets {
        search_link_ops_for_asset_metadata(ctx.tree_type, socket, asset, validate_link, &mut ops);
    }
    ops
}

pub fn matches_search(candidate: &str, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let lower = candidate.to_lowercase();
    query
        .split_whitespace()
        .all(|word| lower.contains(&word.to_lowercase()))
}

/// Refresh operations when tagged, then filter; the first opening shows
/// everything in search order.
pub fn link_drag_search_update_fn<'a>(
    storage: &'a mut LinkDragSearchStorage,
    gathered: Vec<SocketLinkOperation>,
    text: &str,
    is_first: bool,
) -> Vec<&'a SocketLinkOperation> {
    if storage.update_items_tag {
        storage.search_link_ops = gathered;
        storage.update_items_tag = false;
    }
    let query = if is_first { "" } else { text };
    let mut filtered: Vec<&SocketLinkOperation> = storage
        .search_link_ops
        .iter()
        .filter(|op| matches_search(&op.name, query))
        .collect();
    // Higher weight first, stable for equal weights.
    filtered.sort_by(|a, b| b.weight.cmp(&a.weight));
    filtered
}

/// The newly created node directly linked to the dragged socket.
pub fn get_new_linked_node<'a>(
    linked_node_names: &[String],
    new_nodes: &'a [Node],
) -> Option<&'a Node> {
    new_nodes.iter().find(|n| linked_node_names.contains(&n.name))
}

/// Offset applied to created nodes so the linked socket sits at the cursor
/// (with the small vertical lift used by the original).
pub fn new_node_offset(
    cursor: [f32; 2],
    ui_scale: f32,
    linked_node: Option<&Node>,
    socket_is_input: bool,
) -> [f32; 2] {
    let mut offset = [cursor[0] / ui_scale, cursor[1] / ui_scale + 20.0];
    if let Some(node) = linked_node {
        offset[0] -= node.location[0];
        offset[1] -= node.location[1];
        if socket_is_input {
            offset[0] -= node.width;
        }
    }
    offset
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExecPlan {
    pub deselect_all_first: bool,
    pub offset: [f32; 2],
    pub select_new_nodes: bool,
    pub active_node: Option<String>,
    pub start_translate_operator: &'static str,
}

pub fn link_drag_search_exec_plan(
    storage: &LinkDragSearchStorage,
    new_nodes: &[Node],
    linked_node_names: &[String],
    ui_scale: f32,
) -> Option<ExecPlan> {
    if new_nodes.is_empty() {
        return None;
    }
    let linked = get_new_linked_node(linked_node_names, new_nodes);
    Some(ExecPlan {
        deselect_all_first: true,
        offset: new_node_offset(
            storage.cursor,
            ui_scale,
            linked,
            storage.from_socket.is_input(),
        ),
        select_new_nodes: true,
        active_node: Some(new_nodes[0].name.clone()),
        start_translate_operator: TRANSLATE_OPERATOR,
    })
}

/// Popup geometry: search box on the side the link was dragged from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PopupLayout {
    pub search_x: f32,
    pub fake_button_y_offset: f32,
    pub bounds_offset_y: f32,
}

pub fn create_search_popup_layout(
    socket_is_output: bool,
    searchbox_width: f32,
    searchbox_height: f32,
    unit_y: f32,
) -> PopupLayout {
    PopupLayout {
        search_x: if socket_is_output { 10.0 } else { 10.0 - searchbox_width },
        fake_button_y_offset: 10.0 - searchbox_height,
        bounds_offset_y: -unit_y,
    }
}

pub fn link_drag_operation_test_poll(node_editable: bool, has_socket: bool) -> bool {
    node_editable && has_socket
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestExecOutcome {
    Cancelled,
    /// Names written to the tree's `link_operation_names` property.
    WroteNames(Vec<String>),
    RunOperation(usize),
    IndexOutOfRange,
}

pub fn link_drag_operation_test_exec(
    has_edit_tree: bool,
    has_socket: bool,
    ops: &[SocketLinkOperation],
    find_link_operations: bool,
    link_operation_index: i32,
) -> TestExecOutcome {
    if !has_edit_tree || !has_socket {
        return TestExecOutcome::Cancelled;
    }
    if find_link_operations {
        return TestExecOutcome::WroteNames(ops.iter().map(|o| o.name.clone()).collect());
    }
    if link_operation_index < 0 || link_operation_index as usize >= ops.len() {
        return TestExecOutcome::IndexOutOfRange;
    }
    TestExecOutcome::RunOperation(link_operation_index as usize)
}

/// Test operator properties.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestProperties {
    pub find_link_operations: bool,
    pub link_operation_index: i32,
}
impl Default for TestProperties {
    fn default() -> Self {
        Self { find_link_operations: false, link_operation_index: -1 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn socket(in_out: i16) -> Socket {
        Socket {
            name: "Value".into(),
            identifier: "Value".into(),
            in_out,
            datatype: 0,
            hidden: false,
        }
    }

    #[test]
    fn gather_order_and_group_input() {
        let ctx = GatherContext {
            tree_type: 3,
            is_node_group: true,
            interface_sockets: vec![InterfaceSocket {
                name: "Factor".into(),
                identifier: "Factor".into(),
                is_input: true,
                is_output: false,
                datatype: 0,
            }],
            assets: vec![],
        };
        let ops = gather_socket_link_operations(&ctx, &socket(SOCK_IN), &[], &|_, _| true);
        let names: Vec<&str> = ops.iter().map(|o| o.name.as_str()).collect();
        assert_eq!(names[0], "Reroute");
        assert_eq!(names[1], "Group Input");
        assert!(names[2].starts_with("Group Input"));
        assert_eq!(ops[2].weight, -1);
        // No group input when dragging from an output.
        let ops = gather_socket_link_operations(&ctx, &socket(SOCK_OUT), &[], &|_, _| true);
        assert_eq!(ops.len(), 1);
    }

    #[test]
    fn asset_metadata_ops() {
        let asset = AssetMeta {
            name: "My Group".into(),
            tree_type: Some(3),
            inputs: Some(vec![
                AssetSocketMeta { identifier: "a".into(), name: Some("A".into()), datatype: Some(0) },
                AssetSocketMeta { identifier: "a2".into(), name: Some("A".into()), datatype: Some(0) },
                AssetSocketMeta { identifier: "b".into(), name: None, datatype: None },
            ]),
            outputs: None,
        };
        let mut ops = Vec::new();
        search_link_ops_for_asset_metadata(3, &socket(SOCK_OUT), &asset, &|_, _| true, &mut ops);
        assert_eq!(ops.len(), 1);
        assert!(ops[0].name.contains("My Group"));
        assert_eq!(ops[0].weight, -1);
    }

    #[test]
    fn update_and_test_exec() {
        let mut storage = LinkDragSearchStorage::new("Node", socket(SOCK_IN), [0.0, 0.0]);
        let gathered = vec![
            SocketLinkOperation::new("Math", LinkOpKind::Reroute),
            SocketLinkOperation::new("Mix", LinkOpKind::Reroute),
        ];
        let filtered = link_drag_search_update_fn(&mut storage, gathered, "ma", false);
        assert_eq!(filtered.len(), 1);
        assert!(!storage.update_items_tag);
        assert_eq!(
            link_drag_operation_test_exec(true, true, &storage.search_link_ops, true, -1),
            TestExecOutcome::WroteNames(vec!["Math".into(), "Mix".into()])
        );
        assert_eq!(
            link_drag_operation_test_exec(true, true, &storage.search_link_ops, false, 5),
            TestExecOutcome::IndexOutOfRange
        );
    }
}
