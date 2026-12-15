//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Node Wrangler panel and menus (Shift+W).
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/interface.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 477;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy menu/panel drawing omitted (complete class, layout, menu and registration tables modelled as data with tree-type conditionals)";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeKind { Shader, Geometry, Compositor, Other }

/// socket_to_icon: CUSTOM and VALUE have special icons.
pub fn socket_to_icon(socket_type: &str) -> String {
    match socket_type {
        "CUSTOM" => "RADIOBUT_OFF".to_string(),
        "VALUE" => "FLOAT".to_string(),
        other => format!("NODE_SOCKET_{other}"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuClass {
    pub class_name: &'static str,
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
}
/// Panel + menus, in registration order.
pub const CLASSES: &[MenuClass] = &[
    MenuClass { class_name: "NodeWranglerPanel",
        bl_idname: "NODE_PT_nw_node_wrangler", bl_label: "Node Wrangler" },
    MenuClass { class_name: "NodeWranglerMenu",
        bl_idname: "NODE_MT_nw_node_wrangler_menu", bl_label: "Node Wrangler" },
    MenuClass { class_name: "NWMergeNodesMenu",
        bl_idname: "NODE_MT_nw_merge_nodes_menu", bl_label: "Merge Selected Nodes" },
    MenuClass { class_name: "NWMergeGeometryMenu",
        bl_idname: "NODE_MT_nw_merge_geometry_menu",
        bl_label: "Merge Selected Nodes using Geometry Nodes" },
    MenuClass { class_name: "NWMergeShadersMenu",
        bl_idname: "NODE_MT_nw_merge_shaders_menu",
        bl_label: "Merge Selected Nodes using Shaders" },
    MenuClass { class_name: "NWMergeMixMenu",
        bl_idname: "NODE_MT_nw_merge_mix_menu",
        bl_label: "Merge Selected Nodes using Mix" },
    MenuClass { class_name: "NWMergeMathMenu",
        bl_idname: "NODE_MT_nw_merge_math_menu",
        bl_label: "Merge Selected Nodes using Math" },
    MenuClass { class_name: "NWBatchChangeNodesMenu",
        bl_idname: "NODE_MT_nw_batch_change_nodes_menu",
        bl_label: "Batch Change Selected Nodes" },
    MenuClass { class_name: "NWBatchChangeBlendTypeMenu",
        bl_idname: "NODE_MT_nw_batch_change_blend_type_menu",
        bl_label: "Batch Change Blend Type" },
    MenuClass { class_name: "NWBatchChangeOperationMenu",
        bl_idname: "NODE_MT_nw_batch_change_operation_menu",
        bl_label: "Batch Change Math Operation" },
    MenuClass { class_name: "NWCopyToSelectedMenu",
        bl_idname: "NODE_MT_nw_copy_node_properties_menu",
        bl_label: "Copy to Selected" },
    MenuClass { class_name: "NWCopyLabelMenu",
        bl_idname: "NODE_MT_nw_copy_label_menu", bl_label: "Copy Label" },
    MenuClass { class_name: "NWAddReroutesMenu",
        bl_idname: "NODE_MT_nw_add_reroutes_menu", bl_label: "Add Reroutes" },
    MenuClass { class_name: "NWLinkActiveToSelectedMenu",
        bl_idname: "NODE_MT_nw_link_active_to_selected_menu",
        bl_label: "Link Active to Selected" },
    MenuClass { class_name: "NWLinkStandardMenu",
        bl_idname: "NODE_MT_nw_link_standard_menu", bl_label: "To All Selected" },
    MenuClass { class_name: "NWLinkUseNodeNameMenu",
        bl_idname: "NODE_MT_nw_link_use_node_name_menu",
        bl_label: "Use Node Name/Label" },
    MenuClass { class_name: "NWLinkUseOutputsNamesMenu",
        bl_idname: "NODE_MT_nw_link_use_outputs_names_menu",
        bl_label: "Use Output Names" },
    MenuClass { class_name: "NWAttributeMenuAdd",
        bl_idname: "NODE_MT_nw_node_attribute_menu_add", bl_label: "Attributes" },
    MenuClass { class_name: "NWAttributeMenuSwap",
        bl_idname: "NODE_MT_nw_node_attribute_menu_swap", bl_label: "Attributes" },
];

pub const PANEL_SPACE_TYPE: &str = "NODE_EDITOR";
pub const PANEL_REGION_TYPE: &str = "UI";
pub const PANEL_CATEGORY: &str = "Node Wrangler";
pub const PANEL_QUICK_ACCESS_LABEL: &str = "(Quick Access: Shift+W)";
pub const MENU_OPERATOR_CONTEXT: &str = "INVOKE_DEFAULT";
pub const REROUTES_MENU_DESCRIPTION: &str =
    "Add reroute nodes to selected nodes' outputs";
/// Panel StringProperties (used by the keymap draw).
pub const PANEL_PROPERTIES: &[&str] = &["prepend", "append", "remove"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutItem {
    Separator,
    Menu { menu_id: &'static str, text: Option<&'static str>,
           icon: Option<&'static str> },
    Operator { idname: &'static str, icon: Option<&'static str>,
               text: Option<&'static str> },
    Label(&'static str),
}
use LayoutItem::{Label, Menu, Operator, Separator};

/// drawlayout(): the shared panel/menu body, conditional on tree kind
/// and panel vs menu mode.
pub fn draw_layout(tree: TreeKind, panel_mode: bool) -> Vec<LayoutItem> {
    let mut items = vec![
        Menu { menu_id: "NODE_MT_nw_merge_nodes_menu", text: None, icon: None },
        Separator,
    ];
    if tree == TreeKind::Shader {
        items.push(Operator { idname: "node.nw_add_texture",
                              icon: Some("NODE_SEL"), text: None });
        items.push(Operator { idname: "node.nw_add_textures_for_principled",
                              icon: Some("NODE_SEL"), text: None });
        items.push(Separator);
    }
    items.push(Operator { idname: "node.nw_detach_outputs",
                          icon: Some("UNLINKED"), text: None });
    items.push(Operator { idname: "node.nw_swap_links", icon: None, text: None });
    items.push(Menu { menu_id: "NODE_MT_nw_add_reroutes_menu", text: None,
                      icon: Some("LAYER_USED") });
    items.push(Separator);
    items.push(Menu { menu_id: "NODE_MT_nw_link_active_to_selected_menu",
                      text: None, icon: Some("LINKED") });
    if tree != TreeKind::Geometry {
        items.push(Operator { idname: "node.nw_link_out",
                              icon: Some("DRIVER"), text: None });
    }
    items.push(Separator);
    // Clear/modify labels: row in panel, column in menu; both carry
    // option=True on clear.
    let _ = panel_mode;
    items.push(Operator { idname: "node.nw_clear_label", icon: None, text: None });
    items.push(Operator { idname: "node.nw_modify_labels", icon: None, text: None });
    items.push(Menu { menu_id: "NODE_MT_nw_batch_change_nodes_menu",
                      text: Some("Batch Change"), icon: None });
    items.push(Separator);
    items.push(Menu { menu_id: "NODE_MT_nw_copy_node_properties_menu",
                      text: None, icon: None });
    items.push(Separator);
    if tree == TreeKind::Compositor {
        items.push(Operator { idname: "node.nw_bg_reset",
                              icon: Some("ZOOM_PREVIOUS"), text: None });
    }
    if tree != TreeKind::Geometry {
        items.push(Operator { idname: "node.nw_reload_images",
                              icon: Some("FILE_REFRESH"), text: None });
    }
    items.push(Separator);
    items.push(Operator { idname: "node.join",
                          icon: Some("STICKY_UVS_LOC"), text: None });
    items.push(Separator);
    items.push(Operator { idname: "node.nw_align_nodes",
                          icon: Some("CENTER_ONLY"), text: None });
    items.push(Operator { idname: "node.nw_center_nodes",
                          icon: Some("SNAP_FACE_CENTER"), text: None });
    items.push(Separator);
    items.push(Operator { idname: "node.nw_del_unused",
                          icon: Some("CANCEL"), text: None });
    items
}

/// Merge menu entries per tree kind. Enum tables (blend types, math
/// operations, geometry combine operations) come from RNA at runtime
/// and are supplied by the caller.
pub fn merge_menu(tree: TreeKind) -> Vec<LayoutItem> {
    match tree {
        TreeKind::Shader => vec![Menu {
            menu_id: "NODE_MT_nw_merge_shaders_menu",
            text: Some("Use Shaders"), icon: None }],
        TreeKind::Geometry => vec![
            Menu { menu_id: "NODE_MT_nw_merge_geometry_menu",
                   text: Some("Use Geometry Nodes"), icon: None },
            Menu { menu_id: "NODE_MT_nw_merge_math_menu",
                   text: Some("Use Math Nodes"), icon: None },
        ],
        _ => vec![
            Menu { menu_id: "NODE_MT_nw_merge_mix_menu",
                   text: Some("Use Mix Nodes"), icon: None },
            Menu { menu_id: "NODE_MT_nw_merge_math_menu",
                   text: Some("Use Math Nodes"), icon: None },
            Operator { idname: "node.nw_merge_nodes", icon: None,
                       text: Some("Use Depth Combine Nodes") },
            Operator { idname: "node.nw_merge_nodes", icon: None,
                       text: Some("Use Alpha Over Nodes") },
        ],
    }
}
pub const MERGE_DEPTH_COMBINE: (&str, &str) = ("MIX", "DEPTH_COMBINE");
pub const MERGE_ALPHA_OVER: (&str, &str) = ("MIX", "ALPHAOVER");
pub const MERGE_SHADER_MODES: &[(&str, &str)] =
    &[("MIX", "Mix Shader"), ("ADD", "Add Shader")];
/// Geometry combine table head; boolean ops follow from RNA.
pub const GEO_COMBINE_HEAD: &[(&str, &str)] = &[
    ("JOIN", "Join Geometry"), ("INSTANCES", "Geometry to Instance"),
];
pub const MERGE_OPERATOR: &str = "node.nw_merge_nodes";
pub const BATCH_CHANGE_OPERATOR: &str = "node.nw_batch_change";

pub const COPY_LABEL_OPTIONS: &[(&str, &str)] = &[
    ("From Active Node's Label", "FROM_ACTIVE"),
    ("From Linked Node's Label", "FROM_NODE"),
    ("From Linked Output's Name", "FROM_SOCKET"),
];
pub const REROUTE_OPTIONS: &[(&str, &str)] = &[
    ("To All Outputs", "ALL"),
    ("To Loose Outputs", "LOOSE"),
    ("To Linked Outputs", "LINKED"),
];
/// Link-active variants: (use_node_name, use_outputs_names).
pub const LINK_VARIANTS: &[(&str, bool, bool)] = &[
    ("NODE_MT_nw_link_standard_menu", false, false),
    ("NODE_MT_nw_link_use_node_name_menu", true, false),
    ("NODE_MT_nw_link_use_outputs_names_menu", false, true),
];
pub const LINK_REPLACE_OPTIONS: &[(&str, bool)] = &[
    ("Do Not Replace Links", false), ("Replace Links", true),
];

/// Attribute menu poll + empty label.
pub fn attribute_menu_poll(tree: TreeKind, has_tree: bool, is_library: bool,
                           shader_type: &str) -> bool {
    has_tree && !is_library && tree == TreeKind::Shader
        && shader_type == "OBJECT"
}
pub const ATTRIBUTE_EMPTY_LABEL: &str =
    "No attributes on objects with this material";
pub const ATTRIBUTE_NODE_TYPE: &str = "ShaderNodeAttribute";

/// Appendage draw functions and their items.
pub const SELECT_HIERARCHY_ITEMS: &[(&str, &str)] = &[
    ("Select Frame Children", "CHILD"), ("Select Parent Frame", "PARENT"),
];
pub fn multiple_images_items() -> Vec<LayoutItem> {
    vec![
        Operator { idname: "node.add_image", icon: None,
                   text: Some("Multiple Images") },
        Operator { idname: "node.nw_add_sequence", icon: None,
                   text: Some("Image Sequence") },
        Separator,
    ]
}
pub fn save_viewer_visible(tree: TreeKind, is_local: bool,
                           active_node_type: &str) -> bool {
    tree == TreeKind::Compositor && is_local && active_node_type == "VIEWER"
}

/// (target, append|prepend, function) registration table, in order;
/// unregistration removes in the same order, classes reversed.
pub const APPENDAGES: &[(&str, &str, &str)] = &[
    ("NODE_MT_select", "append", "select_parent_children_buttons"),
    ("NODE_MT_category_shader_input", "prepend", "attr_nodes_add_menu_func"),
    ("NODE_MT_shader_node_input_swap", "prepend", "attr_nodes_swap_menu_func"),
    ("NODE_PT_backdrop", "append", "bgreset_menu_func"),
    ("NODE_PT_active_node_generic", "append", "save_viewer_menu_func"),
    ("NODE_MT_category_shader_texture", "prepend", "multipleimages_menu_func"),
    ("NODE_MT_category_compositor_input", "prepend", "multipleimages_menu_func"),
    ("NODE_PT_active_node_generic", "prepend", "reset_nodes_button"),
    ("NODE_MT_node", "prepend", "reset_nodes_button"),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn icons_and_classes() {
        assert_eq!(socket_to_icon("CUSTOM"), "RADIOBUT_OFF");
        assert_eq!(socket_to_icon("VALUE"), "FLOAT");
        assert_eq!(socket_to_icon("RGBA"), "NODE_SOCKET_RGBA");
        assert_eq!(CLASSES.len(), 19);
        assert_eq!(APPENDAGES.len(), 9);
    }
    #[test]
    fn layout_conditionals() {
        let shader = draw_layout(TreeKind::Shader, true);
        assert!(shader.iter().any(|i| matches!(i,
            LayoutItem::Operator { idname: "node.nw_add_texture", .. })));
        let geo = draw_layout(TreeKind::Geometry, false);
        assert!(!geo.iter().any(|i| matches!(i,
            LayoutItem::Operator { idname: "node.nw_reload_images", .. })));
        assert_eq!(merge_menu(TreeKind::Shader).len(), 1);
        assert_eq!(merge_menu(TreeKind::Compositor).len(), 4);
        let _ = Label("x");
    }
}
