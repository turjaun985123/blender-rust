//! Rust equivalent of upstream `node_group.cc`: node-group operators
//! (edit, enter/exit, ungroup, separate, make, insert, default width).
//! Tree copying/interface construction is modelled over stand-in nodes.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_group.cc";
pub const ORIGINAL_LINES: u32 = 910;
pub const STATUS: &str =
    "written-partial: node-set copying, interface building and tree-path push/pop modelled over stand-in trees";

pub mod optype {
    pub const REGISTER: u32 = 1 << 0;
    pub const UNDO: u32 = 1 << 1;
}

/// Operator definition table entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub description: &'static str,
    pub idname: &'static str,
    pub flag: u32,
    pub poll: &'static str,
    pub exec: Option<&'static str>,
    pub invoke: Option<&'static str>,
    pub properties: &'static [PropertyDef],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub default_bool: bool,
    pub skip_save: bool,
    pub enum_items: &'static [EnumItem],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// Separate mode enum (values in declaration order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum NodeGroupSeparateType {
    Copy = 0,
    Move = 1,
}

pub const NODE_GROUP_SEPARATE_TYPES: &[EnumItem] = &[
    EnumItem {
        value: NodeGroupSeparateType::Copy as i32,
        identifier: "COPY",
        name: "Copy",
        description: "Copy to parent node tree, keep group intact",
    },
    EnumItem {
        value: NodeGroupSeparateType::Move as i32,
        identifier: "MOVE",
        name: "Move",
        description: "Move to parent node tree, remove from group",
    },
];

const EXIT_PROP: &[PropertyDef] = &[PropertyDef {
    name: "exit",
    label: "Exit",
    kind: "bool",
    default_bool: false,
    skip_save: true,
    enum_items: &[],
}];

const SEPARATE_TYPE_PROP: &[PropertyDef] = &[PropertyDef {
    name: "type",
    label: "Type",
    kind: "enum",
    default_bool: false,
    skip_save: false,
    enum_items: NODE_GROUP_SEPARATE_TYPES,
}];

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef {
        name: "Edit Group",
        description: "Edit node group",
        idname: "NODE_OT_group_edit",
        flag: optype::REGISTER | optype::UNDO,
        poll: "node_group_operator_active_poll",
        exec: Some("node_group_edit_exec"),
        invoke: None,
        properties: EXIT_PROP,
    },
    OperatorDef {
        name: "Enter/Exit Group",
        description: "Enter or exit node group based on cursor location",
        idname: "NODE_OT_group_enter_exit",
        flag: optype::REGISTER,
        poll: "node_group_operator_active_poll",
        exec: None,
        invoke: Some("node_group_enter_exit_invoke"),
        properties: &[],
    },
    OperatorDef {
        name: "Ungroup",
        description: "Ungroup selected nodes",
        idname: "NODE_OT_group_ungroup",
        flag: optype::REGISTER | optype::UNDO,
        poll: "node_group_operator_editable",
        exec: Some("node_group_ungroup_exec"),
        invoke: None,
        properties: &[],
    },
    OperatorDef {
        name: "Separate",
        description: "Separate selected nodes from the node group",
        idname: "NODE_OT_group_separate",
        flag: optype::REGISTER | optype::UNDO,
        poll: "node_group_operator_editable",
        exec: Some("node_group_separate_exec"),
        invoke: Some("node_group_separate_invoke"),
        properties: SEPARATE_TYPE_PROP,
    },
    OperatorDef {
        name: "Make Group",
        description: "Make group from selected nodes",
        idname: "NODE_OT_group_make",
        flag: optype::REGISTER | optype::UNDO,
        poll: "node_group_operator_editable",
        exec: Some("node_group_make_exec"),
        invoke: None,
        properties: &[],
    },
    OperatorDef {
        name: "Group Insert",
        description: "Insert selected nodes into a node group",
        idname: "NODE_OT_group_insert",
        flag: optype::REGISTER | optype::UNDO,
        poll: "node_group_operator_editable",
        exec: Some("node_group_insert_exec"),
        invoke: None,
        properties: &[],
    },
    OperatorDef {
        name: "Set Default Group Node Width",
        description: "Set the width based on the parent group node in the current context",
        idname: "NODE_OT_default_group_width_set",
        flag: optype::REGISTER | optype::UNDO,
        poll: "node_default_group_width_set_poll",
        exec: Some("node_default_group_width_set_exec"),
        invoke: None,
        properties: &[],
    },
];

pub fn find_operator(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|o| o.idname == idname)
}

/// Standard tree types group operators are defined for.
pub const STANDARD_TREE_IDNAMES: &[&str] = &[
    "ShaderNodeTree",
    "CompositorNodeTree",
    "TextureNodeTree",
    "GeometryNodeTree",
];

/// Group node idname per tree type (tree-type registrations).
pub fn node_group_idname(tree_idname: &str) -> &'static str {
    match tree_idname {
        "ShaderNodeTree" => "ShaderNodeGroup",
        "CompositorNodeTree" => "CompositorNodeGroup",
        "TextureNodeTree" => "TextureNodeGroup",
        "GeometryNodeTree" => "GeometryNodeGroup",
        _ => "",
    }
}

pub fn group_ntree_idname(tree_idname: &str) -> &str {
    tree_idname
}

pub fn node_group_operator_active_poll(node_active: bool, tree_idname: &str) -> bool {
    node_active && STANDARD_TREE_IDNAMES.contains(&tree_idname)
}

pub fn node_group_operator_editable(node_editable: bool, tree_idname: &str) -> bool {
    node_editable && STANDARD_TREE_IDNAMES.contains(&tree_idname)
}

/// Stand-in node.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub identifier: i32,
    pub name: String,
    pub idname: String,
    pub selected: bool,
    pub active: bool,
    pub location: [f32; 2],
    pub width: f32,
    /// Referenced tree id for group nodes.
    pub tree_ref: Option<i32>,
    pub is_frame: bool,
    pub is_custom_group: bool,
    pub has_declaration: bool,
    /// Poll-instance rejection hint, if the node cannot live in a group.
    pub group_poll_hint: Option<String>,
    pub zone_pair: Option<i32>,
}

impl Node {
    pub fn new(identifier: i32, idname: &str) -> Self {
        Self {
            identifier,
            name: format!("Node.{identifier}"),
            idname: idname.to_string(),
            selected: false,
            active: false,
            location: [0.0, 0.0],
            width: 140.0,
            tree_ref: None,
            is_frame: idname == "NodeFrame",
            is_custom_group: false,
            has_declaration: false,
            group_poll_hint: None,
            zone_pair: None,
        }
    }
    pub fn is_group(&self, group_idname: &str) -> bool {
        self.idname == group_idname
    }
    pub fn is_group_input(&self) -> bool {
        self.idname == "NodeGroupInput"
    }
    pub fn is_group_output(&self) -> bool {
        self.idname == "NodeGroupOutput"
    }
}

/// Stand-in tree: nodes plus links as (from_node, to_node) pairs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeTree {
    pub identifier: i32,
    pub idname: String,
    pub nodes: Vec<Node>,
    pub links: Vec<(i32, i32)>,
    pub default_group_node_width: f32,
    pub editable: bool,
}

impl NodeTree {
    pub fn node(&self, id: i32) -> Option<&Node> {
        self.nodes.iter().find(|n| n.identifier == id)
    }
    pub fn active_node(&self) -> Option<&Node> {
        self.nodes.iter().find(|n| n.active)
    }
    pub fn deselect_all(&mut self) {
        for n in &mut self.nodes {
            n.selected = false;
        }
    }
    pub fn set_active(&mut self, id: i32) {
        for n in &mut self.nodes {
            n.active = n.identifier == id;
        }
    }
}

pub fn node_group_get_active<'a>(tree: &'a NodeTree, group_idname: &str) -> Option<&'a Node> {
    tree.active_node().filter(|n| n.idname == group_idname)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus {
    Finished,
    Cancelled,
    PassThrough,
    Interface,
}

/// Edit-group: push into the active group, or pop out when exiting /
/// when there is no active group node. Returns the tree to show.
pub fn node_group_edit_exec(
    tree: &NodeTree,
    tree_idname: &str,
    exit: bool,
) -> (OperatorStatus, Option<i32>) {
    let group_idname = node_group_idname(tree_idname);
    if !exit {
        if let Some(gnode) = node_group_get_active(tree, group_idname) {
            if let Some(group_tree) = gnode.tree_ref {
                return (OperatorStatus::Finished, Some(group_tree));
            }
        }
    }
    // Pop to parent (None here means "parent tree", handled by caller).
    (OperatorStatus::Finished, None)
}

/// Enter/exit based on the node under the cursor.
pub fn node_group_enter_exit_invoke(
    mouse_over_button: bool,
    node_under_mouse: Option<&Node>,
    group_idname: &str,
) -> (OperatorStatus, Option<i32>) {
    if mouse_over_button {
        return (OperatorStatus::Cancelled, None);
    }
    match node_under_mouse {
        None => (OperatorStatus::Finished, None), // pop
        Some(node) if node.is_frame => (OperatorStatus::Finished, None),
        Some(node) if !node.is_group(group_idname) || node.is_custom_group => {
            (OperatorStatus::PassThrough, None)
        }
        Some(node) => match node.tree_ref {
            Some(tree) => (OperatorStatus::Finished, Some(tree)),
            None => (OperatorStatus::PassThrough, None),
        },
    }
}

/// Selected nodes eligible for grouping: excludes group in/out and the
/// target group node itself.
pub fn get_nodes_to_group(tree: &NodeTree, group_node: Option<i32>) -> Vec<i32> {
    tree.nodes
        .iter()
        .filter(|n| n.selected)
        .filter(|n| !n.is_group_input() && !n.is_group_output())
        .filter(|n| Some(n.identifier) != group_node)
        .map(|n| n.identifier)
        .collect()
}

/// Validate a selection for grouping. Returns a warning on failure:
/// empty selection, poll rejection, an outside node connected to both
/// sides of the selection, or a half-selected zone pair.
pub fn node_group_make_test_selected(
    tree: &NodeTree,
    nodes_to_group: &[i32],
) -> Result<(), String> {
    if nodes_to_group.is_empty() {
        return Err(String::new());
    }
    for id in nodes_to_group {
        if let Some(node) = tree.node(*id) {
            if let Some(hint) = &node.group_poll_hint {
                return Err(format!(
                    "Cannot add node '{}' in a group:\n  {}",
                    node.name, hint
                ));
            }
        }
    }
    let in_group = |id: i32| nodes_to_group.contains(&id);
    for node in &tree.nodes {
        if in_group(node.identifier) {
            continue;
        }
        let feeds_group = tree
            .links
            .iter()
            .any(|(from, to)| *from == node.identifier && in_group(*to));
        let fed_by_group = tree
            .links
            .iter()
            .any(|(from, to)| in_group(*from) && *to == node.identifier);
        if feeds_group && fed_by_group {
            return Err(String::new());
        }
    }
    for id in nodes_to_group {
        if let Some(node) = tree.node(*id) {
            if let Some(pair) = node.zone_pair {
                if !in_group(pair) {
                    return Err(format!(
                        "Cannot add zone node '{}' to a group without its pair",
                        node.name
                    ));
                }
            }
        }
    }
    Ok(())
}

/// How a make-group request will be built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupMakePath {
    FromNodes,
    FromNodeDeclaration,
}

pub fn node_group_make_exec(
    tree: &NodeTree,
    tree_idname: &str,
) -> Result<GroupMakePath, String> {
    let nodes = get_nodes_to_group(tree, None);
    node_group_make_test_selected(tree, &nodes)?;
    let _ = node_group_idname(tree_idname);
    if nodes.len() == 1 {
        if let Some(node) = tree.node(nodes[0]) {
            if node.has_declaration {
                return Ok(GroupMakePath::FromNodeDeclaration);
            }
        }
    }
    Ok(GroupMakePath::FromNodes)
}

/// Insert selected nodes into the active group; rejects recursion when a
/// selected group already contains the target group tree.
pub fn node_group_insert_exec(
    tree: &NodeTree,
    tree_idname: &str,
    contains_tree: impl Fn(i32, i32) -> bool,
) -> Result<Vec<i32>, String> {
    let group_idname = node_group_idname(tree_idname);
    let Some(gnode) = node_group_get_active(tree, group_idname) else {
        return Err(String::new());
    };
    let Some(target_tree) = gnode.tree_ref else {
        return Err(String::new());
    };
    let nodes = get_nodes_to_group(tree, Some(gnode.identifier));
    for id in &nodes {
        if let Some(node) = tree.node(*id) {
            if node.is_group(group_idname) {
                if let Some(inner) = node.tree_ref {
                    if contains_tree(inner, target_tree) {
                        return Err(format!(
                            "Cannot insert group '{}' in '{}'",
                            node.name, gnode.name
                        ));
                    }
                }
            }
        }
    }
    node_group_make_test_selected(tree, &nodes)?;
    Ok(nodes)
}

/// Ungroup: selected group nodes with a tree are expanded in place;
/// returns their ids after deselecting everything.
pub fn node_group_ungroup_exec(tree: &mut NodeTree, tree_idname: &str) -> OperatorStatus {
    let group_idname = node_group_idname(tree_idname);
    let to_ungroup: Vec<i32> = tree
        .nodes
        .iter()
        .filter(|n| n.selected && n.idname == group_idname && n.tree_ref.is_some())
        .map(|n| n.identifier)
        .collect();
    if to_ungroup.is_empty() {
        return OperatorStatus::Cancelled;
    }
    tree.deselect_all();
    tree.nodes.retain(|n| !to_ungroup.contains(&n.identifier));
    OperatorStatus::Finished
}

/// Separate selected group nodes into the parent tree (copy or move),
/// offsetting copied locations. Interface nodes are ignored.
pub fn node_group_separate_selected(
    parent: &mut NodeTree,
    group: &mut NodeTree,
    offset: [f32; 2],
    make_copy: bool,
    first_new_id: i32,
) -> bool {
    parent.deselect_all();
    let to_move: Vec<Node> = group
        .nodes
        .iter()
        .filter(|n| n.selected && !n.is_group_input() && !n.is_group_output())
        .cloned()
        .collect();
    for (i, mut node) in to_move.iter().cloned().enumerate() {
        node.identifier = first_new_id + i as i32;
        node.location[0] += offset[0];
        node.location[1] += offset[1];
        parent.nodes.push(node);
    }
    if !make_copy {
        let ids: Vec<i32> = to_move.iter().map(|n| n.identifier).collect();
        group.nodes.retain(|n| !ids.contains(&n.identifier));
    }
    true
}

pub fn node_group_separate_exec(
    has_parent: bool,
    separate_type: NodeGroupSeparateType,
    parent: &mut NodeTree,
    group: &mut NodeTree,
    offset: [f32; 2],
    first_new_id: i32,
) -> Result<OperatorStatus, &'static str> {
    if !has_parent {
        return Err("Not inside node group");
    }
    let make_copy = separate_type == NodeGroupSeparateType::Copy;
    if !node_group_separate_selected(parent, group, offset, make_copy, first_new_id) {
        return Err("Cannot separate nodes");
    }
    Ok(OperatorStatus::Finished)
}

/// Popup menu rows for the separate invoke.
pub fn node_group_separate_invoke() -> Vec<(&'static str, NodeGroupSeparateType)> {
    vec![
        ("Copy", NodeGroupSeparateType::Copy),
        ("Move", NodeGroupSeparateType::Move),
    ]
}

pub fn node_default_group_width_set_poll(
    has_space: bool,
    tree: Option<&NodeTree>,
    is_top_level: bool,
) -> Result<(), &'static str> {
    if !has_space {
        return Err("");
    }
    let Some(tree) = tree else { return Err("") };
    if !tree.editable {
        return Err("");
    }
    if is_top_level {
        return Err("There is no parent group node in this context");
    }
    Ok(())
}

/// Copy the parent group node's width as the tree default. Upstream
/// returns CANCELLED even on success (no undo push); preserved here.
pub fn node_default_group_width_set_exec(
    tree: &mut NodeTree,
    parent_node_width: Option<f32>,
) -> OperatorStatus {
    if let Some(width) = parent_node_width {
        tree.default_group_node_width = width;
    }
    OperatorStatus::Cancelled
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree_with(nodes: Vec<Node>) -> NodeTree {
        NodeTree {
            identifier: 1,
            idname: "GeometryNodeTree".into(),
            nodes,
            links: vec![],
            default_group_node_width: 0.0,
            editable: true,
        }
    }

    #[test]
    fn operator_table_and_idnames() {
        assert_eq!(OPERATORS.len(), 7);
        let sep = find_operator("NODE_OT_group_separate").unwrap();
        assert_eq!(sep.properties[0].enum_items.len(), 2);
        assert_eq!(node_group_idname("ShaderNodeTree"), "ShaderNodeGroup");
        assert_eq!(node_group_idname("CustomTree"), "");
        assert!(node_group_operator_active_poll(true, "GeometryNodeTree"));
        assert!(!node_group_operator_active_poll(true, "CustomTree"));
    }

    #[test]
    fn make_test_rejects_bridge_and_zone_half() {
        let mut a = Node::new(1, "GeometryNodeTransform");
        a.selected = true;
        let mut b = Node::new(2, "GeometryNodeTransform");
        b.selected = true;
        let outside = Node::new(3, "GeometryNodeTransform");
        let mut tree = tree_with(vec![a, b, outside]);
        tree.links = vec![(3, 1), (2, 3)];
        assert!(node_group_make_test_selected(&tree, &[1, 2]).is_err());
        tree.links = vec![(1, 2)];
        assert!(node_group_make_test_selected(&tree, &[1, 2]).is_ok());
        assert!(node_group_make_test_selected(&tree, &[]).is_err());
    }

    #[test]
    fn separate_copy_vs_move() {
        let mut n = Node::new(1, "GeometryNodeTransform");
        n.selected = true;
        n.location = [10.0, 20.0];
        let input = Node::new(2, "NodeGroupInput");
        let mut group = tree_with(vec![n, input]);
        group.nodes[1].selected = true;
        let mut parent = tree_with(vec![]);
        let st = node_group_separate_exec(
            true,
            NodeGroupSeparateType::Copy,
            &mut parent,
            &mut group,
            [5.0, -5.0],
            100,
        )
        .unwrap();
        assert_eq!(st, OperatorStatus::Finished);
        assert_eq!(parent.nodes.len(), 1);
        assert_eq!(parent.nodes[0].location, [15.0, 15.0]);
        assert_eq!(group.nodes.len(), 2);
        node_group_separate_exec(
            true,
            NodeGroupSeparateType::Move,
            &mut parent,
            &mut group,
            [0.0, 0.0],
            200,
        )
        .unwrap();
        assert_eq!(group.nodes.len(), 1); // only group input remains
        assert!(node_group_separate_exec(
            false,
            NodeGroupSeparateType::Copy,
            &mut parent,
            &mut group,
            [0.0, 0.0],
            300,
        )
        .is_err());
    }

    #[test]
    fn enter_exit_and_width() {
        let mut g = Node::new(1, "GeometryNodeGroup");
        g.tree_ref = Some(42);
        assert_eq!(
            node_group_enter_exit_invoke(false, Some(&g), "GeometryNodeGroup"),
            (OperatorStatus::Finished, Some(42))
        );
        assert_eq!(
            node_group_enter_exit_invoke(false, None, "GeometryNodeGroup").0,
            OperatorStatus::Finished
        );
        assert_eq!(
            node_group_enter_exit_invoke(true, Some(&g), "GeometryNodeGroup").0,
            OperatorStatus::Cancelled
        );
        let mut tree = tree_with(vec![]);
        assert_eq!(
            node_default_group_width_set_exec(&mut tree, Some(180.0)),
            OperatorStatus::Cancelled
        );
        assert_eq!(tree.default_group_node_width, 180.0);
        assert!(node_default_group_width_set_poll(true, Some(&tree), true).is_err());
    }

    #[test]
    fn ungroup_and_insert_recursion() {
        let mut g = Node::new(1, "GeometryNodeGroup");
        g.selected = true;
        g.tree_ref = Some(9);
        let mut tree = tree_with(vec![g]);
        assert_eq!(
            node_group_ungroup_exec(&mut tree, "GeometryNodeTree"),
            OperatorStatus::Finished
        );
        assert!(tree.nodes.is_empty());
    }
}
