//! Rust conversion of Blender `node_tree_interface_ui.cc`: "Group Sockets"
//! panel. Layout drawing modelled as ordered layout items; RNA pointers and
//! the tree-interface template widget omitted.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_tree_interface_ui.cc";
pub const ORIGINAL_LINES: u32 = 141;
pub const STATUS: &str = "written-partial: RNA layout drawing and template_tree_interface widget omitted; poll, registration and layout sequence modelled";
pub const ID_FLAG_EMBEDDED_DATA: u32 = 1 << 9;
pub const NODE_INTERFACE_SOCKET_OUTPUT: u32 = 1 << 1;
pub const NTREE_GEOMETRY: i32 = 3;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelTypeDef { pub idname: &'static str, pub label: &'static str, pub category: &'static str, pub order: i32, pub poll: &'static str, pub draw: &'static str }
pub const NODE_PT_NODE_TREE_INTERFACE: PanelTypeDef = PanelTypeDef {
    idname: "NODE_PT_node_tree_interface", label: "Group Sockets", category: "Group",
    order: 10, poll: "node_tree_interface_panel_poll", draw: "node_tree_interface_panel_draw" };
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterfaceItemType { Socket, Panel }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfaceSocket { pub flag: u32, pub supports_attributes: bool, pub has_interface_draw: bool }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfaceItem { pub item_type: InterfaceItemType, pub socket: Option<InterfaceSocket>, pub has_header_toggle: bool }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeTree { pub id_flag: u32, pub tree_type: i32, pub no_group_interface: bool, pub editable: bool, pub active_item: Option<InterfaceItem> }
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpaceNode { pub edit_tree: Option<NodeTree> }
pub fn node_tree_interface_panel_poll(space: Option<&SpaceNode>) -> bool {
    let Some(tree) = space.and_then(|s| s.edit_tree.as_ref()) else { return false };
    tree.id_flag & ID_FLAG_EMBEDDED_DATA == 0 && !tree.no_group_interface
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutItem {
    TreeInterfaceTemplate,
    Menu { idname: &'static str, icon: &'static str, enabled: bool },
    Operator { idname: &'static str, icon: &'static str, enabled: bool },
    Separator { enabled: bool },
    Property { identifier: &'static str, label: Option<&'static str> },
    TextBox { identifier: &'static str },
    SubPanel { idname: &'static str, label: &'static str },
    SocketTypeInterfaceDraw,
}
pub fn node_tree_interface_draw(tree: &NodeTree) -> Vec<LayoutItem> {
    let en = tree.editable;
    let mut items = vec![
        LayoutItem::TreeInterfaceTemplate,
        LayoutItem::Menu { idname: "NODE_MT_node_tree_interface_new_item", icon: "ADD", enabled: en },
        LayoutItem::Operator { idname: "node.interface_item_remove", icon: "REMOVE", enabled: en },
        LayoutItem::Separator { enabled: en },
        LayoutItem::Menu { idname: "NODE_MT_node_tree_interface_context_menu", icon: "DOWNARROW_HLT", enabled: en },
    ];
    let Some(active) = &tree.active_item else { return items };
    match active.item_type {
        InterfaceItemType::Socket => {
            items.push(LayoutItem::Property { identifier: "socket_type", label: Some("Type") });
            items.push(LayoutItem::TextBox { identifier: "description" });
            if let Some(socket) = &active.socket {
                if tree.tree_type == NTREE_GEOMETRY && socket.supports_attributes {
                    if socket.flag & NODE_INTERFACE_SOCKET_OUTPUT != 0 {
                        items.push(LayoutItem::Property { identifier: "attribute_domain", label: None });
                    }
                    items.push(LayoutItem::Property { identifier: "default_attribute_name", label: None });
                }
                if socket.has_interface_draw { items.push(LayoutItem::SocketTypeInterfaceDraw); }
            }
        }
        InterfaceItemType::Panel => {
            items.push(LayoutItem::TextBox { identifier: "description" });
            items.push(LayoutItem::Property { identifier: "default_closed", label: Some("Closed by Default") });
            if active.has_header_toggle {
                items.push(LayoutItem::SubPanel { idname: "panel_toggle", label: "Panel Toggle" });
                items.push(LayoutItem::Property { identifier: "default_value", label: Some("Default") });
                items.push(LayoutItem::Property { identifier: "hide_in_modifier", label: None });
                items.push(LayoutItem::Property { identifier: "structure_type", label: Some("Shape") });
            }
        }
    }
    items
}
pub fn node_tree_interface_panel_register() -> PanelTypeDef { NODE_PT_NODE_TREE_INTERFACE.clone() }
#[cfg(test)]
mod tests {
    use super::*;
    fn tree(active: Option<InterfaceItem>) -> NodeTree {
        NodeTree { id_flag: 0, tree_type: NTREE_GEOMETRY, no_group_interface: false, editable: true, active_item: active } }
    #[test] fn poll_rules() {
        assert!(!node_tree_interface_panel_poll(None));
        assert!(!node_tree_interface_panel_poll(Some(&SpaceNode::default())));
        assert!(node_tree_interface_panel_poll(Some(&SpaceNode { edit_tree: Some(tree(None)) })));
        let mut e = tree(None); e.id_flag |= ID_FLAG_EMBEDDED_DATA;
        assert!(!node_tree_interface_panel_poll(Some(&SpaceNode { edit_tree: Some(e) })));
        let mut n = tree(None); n.no_group_interface = true;
        assert!(!node_tree_interface_panel_poll(Some(&SpaceNode { edit_tree: Some(n) })));
    }
    #[test] fn draw_socket_and_panel() {
        assert_eq!(node_tree_interface_draw(&tree(None)).len(), 5);
        let item = InterfaceItem { item_type: InterfaceItemType::Socket, has_header_toggle: false,
            socket: Some(InterfaceSocket { flag: NODE_INTERFACE_SOCKET_OUTPUT, supports_attributes: true, has_interface_draw: false }) };
        let items = node_tree_interface_draw(&tree(Some(item)));
        assert!(items.contains(&LayoutItem::Property { identifier: "attribute_domain", label: None }));
        let panel = InterfaceItem { item_type: InterfaceItemType::Panel, socket: None, has_header_toggle: true };
        assert!(node_tree_interface_draw(&tree(Some(panel))).iter().any(|i| matches!(i, LayoutItem::SubPanel { .. })));
    }
    #[test] fn registration() {
        let p = node_tree_interface_panel_register();
        assert_eq!((p.idname, p.label, p.order), ("NODE_PT_node_tree_interface", "Group Sockets", 10));
    }
}
