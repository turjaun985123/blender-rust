// Rust equivalent of upstream `node_ops.cc`: registration tables for the
// node editor operators, its keymaps, and the operator macros.
// Self-contained: registration is modelled over local stand-in types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_ops.cc";
pub const ORIGINAL_LINES: u32 = 255;
pub const STATUS: &str = "written";

/// Operator type flags (WM_types.hh values).
pub mod optype {
    pub const REGISTER: u32 = 1 << 0;
    pub const UNDO: u32 = 1 << 1;
    pub const BLOCKING: u32 = 1 << 2;
    pub const DEPENDS_ON_CURSOR: u32 = 1 << 11;
}

/// Space/region identifiers used by the keymap registration.
pub const SPACE_NODE: i32 = 16; // DNA_space_enums.h eSpace_Type
pub const RGN_TYPE_WINDOW: i32 = 0; // DNA_screen_types.h eRegion_Type

/// One registered operator type, identified by its registration callback name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorRegistration {
    pub callback: &'static str,
}

/// A node type that may register its own operators.
#[derive(Clone, Copy, Debug)]
pub struct NodeTypeRegistration {
    pub idname: &'static str,
    pub register_operators: Option<fn() -> Vec<&'static str>>,
}

/// Registry collecting operator registrations in upstream order.
#[derive(Default, Debug)]
pub struct OperatorRegistry {
    pub operators: Vec<OperatorRegistration>,
    pub extra_from_node_types: Vec<&'static str>,
}

impl OperatorRegistry {
    pub fn append(&mut self, callback: &'static str) {
        self.operators.push(OperatorRegistration { callback });
    }
    pub fn contains(&self, callback: &str) -> bool {
        self.operators.iter().any(|o| o.callback == callback)
    }
}

/// Callback names in the exact upstream registration order.
pub const OPERATOR_CALLBACKS: &[&str] = &[
    "NODE_OT_select",
    "NODE_OT_select_all",
    "NODE_OT_select_linked_to",
    "NODE_OT_select_linked_from",
    "NODE_OT_select_box",
    "NODE_OT_select_circle",
    "NODE_OT_select_lasso",
    "NODE_OT_select_grouped",
    "NODE_OT_select_same_type_step",
    "NODE_OT_find_node",
    "NODE_OT_view_all",
    "NODE_OT_view_selected",
    "NODE_OT_mute_toggle",
    "NODE_OT_comment_edit",
    "NODE_OT_collapse_toggle",
    "NODE_OT_preview_toggle",
    "NODE_OT_options_toggle",
    "NODE_OT_hide_socket_toggle",
    "NODE_OT_node_copy_color",
    "NODE_OT_deactivate_viewer",
    "NODE_OT_activate_viewer",
    "NODE_OT_toggle_viewer",
    "NODE_OT_test_inlining_shader_nodes",
    "NODE_OT_duplicate",
    "NODE_OT_delete",
    "NODE_OT_delete_reconnect",
    "NODE_OT_resize",
    "NODE_OT_link",
    "NODE_OT_link_make",
    "NODE_OT_links_cut",
    "NODE_OT_links_detach",
    "NODE_OT_links_mute",
    "NODE_OT_add_reroute",
    "NODE_OT_group_make",
    "NODE_OT_group_insert",
    "NODE_OT_group_ungroup",
    "NODE_OT_group_separate",
    "NODE_OT_group_edit",
    "NODE_OT_group_enter_exit",
    "NODE_OT_default_group_width_set",
    "NODE_OT_link_viewer",
    "NODE_OT_insert_offset",
    "NODE_OT_read_viewlayers",
    "NODE_OT_render_changed",
    "NODE_OT_backimage_move",
    "NODE_OT_backimage_zoom",
    "NODE_OT_backimage_fit",
    "NODE_OT_backimage_sample",
    "NODE_OT_add_group",
    "NODE_OT_add_group_asset",
    "NODE_OT_add_object",
    "NODE_OT_add_collection",
    "NODE_OT_add_image",
    "NODE_OT_add_mask",
    "NODE_OT_add_material",
    "NODE_OT_add_color",
    "NODE_OT_add_import_node",
    "NODE_OT_add_group_input_node",
    "NODE_OT_swap_group_asset",
    "NODE_OT_new_node_tree",
    "NODE_OT_new_compositing_node_group",
    "NODE_OT_duplicate_compositing_modifier_node_group",
    "NODE_OT_new_compositor_sequencer_node_group",
    "NODE_OT_parent_set",
    "NODE_OT_join",
    "NODE_OT_attach",
    "NODE_OT_detach",
    "NODE_OT_join_nodes",
    "NODE_OT_clipboard_copy",
    "NODE_OT_clipboard_paste",
    "NODE_OT_shader_script_update",
    "NODE_OT_viewer_border",
    "NODE_OT_clear_viewer_border",
    "NODE_OT_cryptomatte_layer_add",
    "NODE_OT_cryptomatte_layer_remove",
    "NODE_OT_sockets_sync",
    "NODE_OT_link_drag_operation_test",
];

/// Register every built-in operator, then let node types add their own.
pub fn node_operatortypes(
    registry: &mut OperatorRegistry,
    node_types: &[NodeTypeRegistration],
) {
    for callback in OPERATOR_CALLBACKS {
        registry.append(callback);
    }
    for ntype in node_types {
        if let Some(register) = ntype.register_operators {
            registry.extra_from_node_types.extend(register());
        }
    }
}

/// A keymap ensured for the node editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeymapRegistration {
    pub name: &'static str,
    pub space_type: i32,
    pub region_type: i32,
}

/// Modal keymaps installed alongside the plain keymaps.
pub const MODAL_KEYMAP_CALLBACKS: &[&str] =
    &["node_link_modal_keymap", "node_resize_modal_keymap"];

pub fn node_keymap() -> Vec<KeymapRegistration> {
    vec![
        KeymapRegistration {
            name: "Node Generic",
            space_type: SPACE_NODE,
            region_type: RGN_TYPE_WINDOW,
        },
        KeymapRegistration {
            name: "Node Editor",
            space_type: SPACE_NODE,
            region_type: RGN_TYPE_WINDOW,
        },
    ]
}

/// A property value preset on one step of an operator macro.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MacroPropertyValue {
    Bool(bool),
    String(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MacroProperty {
    pub name: &'static str,
    pub value: MacroPropertyValue,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MacroStep {
    pub operator_idname: &'static str,
    pub properties: Vec<MacroProperty>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OperatorMacro {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flag: u32,
    pub steps: Vec<MacroStep>,
}

fn step(idname: &'static str) -> MacroStep {
    MacroStep { operator_idname: idname, properties: Vec::new() }
}
fn step_props(idname: &'static str, properties: Vec<MacroProperty>) -> MacroStep {
    MacroStep { operator_idname: idname, properties }
}
const fn bool_prop(name: &'static str, value: bool) -> MacroProperty {
    MacroProperty { name, value: MacroPropertyValue::Bool(value) }
}

/// All operator macros, in upstream definition order.
pub fn ed_operatormacros_node() -> Vec<OperatorMacro> {
    use optype::{REGISTER, UNDO};
    vec![
        OperatorMacro {
            idname: "NODE_OT_select_link_viewer",
            name: "Link Viewer",
            description: "Select node and link it to a viewer node",
            flag: UNDO,
            steps: vec![
                step_props(
                    "NODE_OT_select",
                    vec![
                        bool_prop("extend", false),
                        bool_prop("socket_select", true),
                        bool_prop("clear_viewer", true),
                    ],
                ),
                step("NODE_OT_link_viewer"),
            ],
        },
        OperatorMacro {
            idname: "NODE_OT_join_named",
            name: "Join in Named Frame",
            description: "Create a new frame node around the selected nodes and name it immediately",
            flag: UNDO,
            steps: vec![
                step("NODE_OT_join"),
                step_props(
                    "WM_OT_call_panel",
                    vec![
                        MacroProperty {
                            name: "name",
                            value: MacroPropertyValue::String("TOPBAR_PT_name"),
                        },
                        bool_prop("keep_open", false),
                    ],
                ),
            ],
        },
        OperatorMacro {
            idname: "NODE_OT_translate_attach",
            name: "Move and Attach",
            description: "Move nodes and attach to frame",
            flag: UNDO | REGISTER,
            steps: vec![step("TRANSFORM_OT_translate"), step("NODE_OT_attach")],
        },
        OperatorMacro {
            idname: "NODE_OT_translate_attach_remove_on_cancel",
            name: "Move and Attach",
            description: "Move nodes and attach to frame",
            flag: UNDO | REGISTER,
            steps: vec![
                step_props(
                    "TRANSFORM_OT_translate",
                    vec![
                        bool_prop("remove_on_cancel", true),
                        bool_prop("view2d_edge_pan", true),
                    ],
                ),
                step("NODE_OT_attach"),
            ],
        },
        OperatorMacro {
            idname: "NODE_OT_detach_translate_attach",
            name: "Detach and Move",
            description: "Detach nodes, move and attach to frame",
            flag: UNDO | REGISTER,
            steps: vec![
                step("NODE_OT_detach"),
                step("TRANSFORM_OT_translate"),
                step("NODE_OT_attach"),
            ],
        },
        OperatorMacro {
            idname: "NODE_OT_duplicate_move",
            name: "Duplicate",
            description: "Duplicate selected nodes and move them",
            flag: UNDO | REGISTER,
            steps: vec![
                step_props("NODE_OT_duplicate", vec![bool_prop("linked", false)]),
                step("NODE_OT_translate_attach"),
            ],
        },
        OperatorMacro {
            idname: "NODE_OT_duplicate_move_linked",
            name: "Duplicate Linked",
            description: "Duplicate selected nodes, but not their node trees, and move them",
            flag: UNDO | REGISTER,
            steps: vec![
                step_props("NODE_OT_duplicate", vec![bool_prop("linked", true)]),
                step("NODE_OT_translate_attach"),
            ],
        },
        OperatorMacro {
            idname: "NODE_OT_duplicate_move_keep_inputs",
            name: "Duplicate",
            description: "Duplicate selected nodes keeping input links and move them",
            flag: UNDO | REGISTER,
            steps: vec![
                step_props("NODE_OT_duplicate", vec![bool_prop("keep_inputs", true)]),
                step("NODE_OT_translate_attach"),
            ],
        },
        OperatorMacro {
            idname: "NODE_OT_move_detach_links",
            name: "Detach",
            description: "Move a node to detach links",
            flag: UNDO | REGISTER,
            steps: vec![step("NODE_OT_links_detach"), step("TRANSFORM_OT_translate")],
        },
        OperatorMacro {
            idname: "NODE_OT_move_detach_links_release",
            name: "Detach",
            description: "Move a node to detach links",
            flag: UNDO | REGISTER,
            steps: vec![step("NODE_OT_links_detach"), step("NODE_OT_translate_attach")],
        },
        OperatorMacro {
            idname: "NODE_OT_delete_copy_reconnect",
            name: "Delete with Copy and Reconnect",
            description: "Copy nodes to clipboard, remove and reconnect them.",
            flag: UNDO | REGISTER,
            steps: vec![step("NODE_OT_clipboard_copy"), step("NODE_OT_delete_reconnect")],
        },
        OperatorMacro {
            idname: "NODE_OT_duplicate_compositing_node_group",
            name: "New Compositing Node Group",
            description: "Duplicate the currently assigned compositing node group.",
            flag: UNDO | REGISTER,
            steps: vec![step("SCENE_OT_duplicate_compositor_effect_node_group")],
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_order_and_count() {
        let mut reg = OperatorRegistry::default();
        node_operatortypes(&mut reg, &[]);
        assert_eq!(reg.operators.len(), OPERATOR_CALLBACKS.len());
        assert_eq!(reg.operators[0].callback, "NODE_OT_select");
        assert!(reg.contains("NODE_OT_link_drag_operation_test"));
        // No duplicates.
        let mut names: Vec<_> = reg.operators.iter().map(|o| o.callback).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), reg.operators.len());
    }

    #[test]
    fn node_type_operators_appended() {
        fn extra() -> Vec<&'static str> {
            vec!["NODE_OT_custom"]
        }
        let types = [
            NodeTypeRegistration { idname: "A", register_operators: Some(extra) },
            NodeTypeRegistration { idname: "B", register_operators: None },
        ];
        let mut reg = OperatorRegistry::default();
        node_operatortypes(&mut reg, &types);
        assert_eq!(reg.extra_from_node_types, vec!["NODE_OT_custom"]);
    }

    #[test]
    fn keymaps_and_macros() {
        let kms = node_keymap();
        assert_eq!(kms.len(), 2);
        assert_eq!(kms[0].name, "Node Generic");
        assert_eq!(kms[1].name, "Node Editor");
        let macros = ed_operatormacros_node();
        assert_eq!(macros.len(), 12);
        let dup = macros.iter().find(|m| m.idname == "NODE_OT_duplicate_move").unwrap();
        assert_eq!(dup.flag, optype::UNDO | optype::REGISTER);
        assert_eq!(dup.steps[0].properties[0].value, MacroPropertyValue::Bool(false));
        let viewer = &macros[0];
        assert_eq!(viewer.flag, optype::UNDO);
        assert_eq!(viewer.steps.len(), 2);
    }
}
