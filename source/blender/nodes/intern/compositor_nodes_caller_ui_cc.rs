//! Rust port of `source/blender/nodes/intern/compositor_nodes_caller_ui.cc`
//! (upstream 7d892b4e). Caller UI for compositor node groups on
//! sequencer strip modifiers/effects: which group inputs are drawn and
//! how, automatic (supplied) inputs, mask-input settings, and group
//! shape error messages. Layout drawing is a stand-in plan; socket-type
//! tables, visibility/active rules and messages mirror upstream.

pub const ORIGINAL_PATH: &str =
    "source/blender/nodes/intern/compositor_nodes_caller_ui.cc";
pub const ORIGINAL_LINES: u32 = 411;
pub const STATUS: &str =
    "written-partial: real ui::Layout/RNA drawing omitted (draw-plan stand-ins)";

/// Socket type ids (DNA_node_types.h).
pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_VECTOR: i32 = 1;
pub const SOCK_RGBA: i32 = 2;
pub const SOCK_BOOLEAN: i32 = 4;
pub const SOCK_INT: i32 = 6;
pub const SOCK_STRING: i32 = 7;
pub const SOCK_OBJECT: i32 = 8;
pub const SOCK_ROTATION: i32 = 14;
pub const SOCK_MENU: i32 = 15;
pub const SOCK_MATRIX: i32 = 16;
pub const SOCK_CLOSURE: i32 = 18;
pub const SOCK_FONT: i32 = 19;
pub const SOCK_INT_VECTOR: i32 = 24;

/// Socket types drawn in the caller UI.
pub const DRAWABLE_SOCKET_TYPES: &[i32] = &[
    SOCK_FLOAT,
    SOCK_INT,
    SOCK_BOOLEAN,
    SOCK_VECTOR,
    SOCK_INT_VECTOR,
    SOCK_RGBA,
    SOCK_ROTATION,
    SOCK_MATRIX,
    SOCK_MENU,
    SOCK_STRING,
    SOCK_FONT,
    SOCK_OBJECT,
    SOCK_CLOSURE,
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SocketUsage {
    pub is_used: bool,
    pub is_visible: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceSocketStandIn {
    pub name: String,
    pub socket_type: i32,
    pub menu_expanded: bool,
    pub hide_in_modifier: bool,
    pub always_expanded: bool,
    pub optional_label: bool,
}

impl InterfaceSocketStandIn {
    pub fn new(name: &str, socket_type: i32) -> Self {
        Self {
            name: name.to_string(),
            socket_type,
            menu_expanded: false,
            hide_in_modifier: false,
            always_expanded: false,
            optional_label: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawKind {
    Hidden,
    /// Plain `value` property row.
    Value,
    /// Object search over Main.objects.
    ObjectSearch,
    /// Expanded or plain menu enum; empty name becomes a single space
    /// when expanded (upstream workaround).
    Menu { expanded: bool },
    /// Font template ID with open/unlink operators.
    FontTemplate,
    /// Builtin closure value panel.
    ClosurePanel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawPlan {
    pub kind: DrawKind,
    pub label: String,
    pub active: bool,
    pub property: &'static str,
}

/// Strip a panel-name prefix from a socket label ("Panel Factor" in
/// panel "Panel" shows as "Factor").
pub fn strip_parent_prefix(name: &str, parent_name: Option<&str>) -> String {
    if let Some(parent) = parent_name {
        if let Some(rest) = name.strip_prefix(parent) {
            if let Some(label) = rest.strip_prefix(' ') {
                if !label.is_empty() {
                    return label.to_string();
                }
            }
        }
    }
    name.to_string()
}

pub fn draw_property_for_socket(
    socket: &InterfaceSocketStandIn,
    usage: SocketUsage,
    parent_name: Option<&str>,
) -> DrawPlan {
    if !usage.is_visible || !DRAWABLE_SOCKET_TYPES.contains(&socket.socket_type) {
        return DrawPlan {
            kind: DrawKind::Hidden,
            label: String::new(),
            active: false,
            property: "value",
        };
    }
    let mut label = strip_parent_prefix(&socket.name, parent_name);
    let kind = match socket.socket_type {
        SOCK_OBJECT => DrawKind::ObjectSearch,
        SOCK_MENU => {
            if socket.menu_expanded && label.is_empty() {
                label = " ".to_string();
            }
            DrawKind::Menu { expanded: socket.menu_expanded }
        }
        SOCK_FONT => DrawKind::FontTemplate,
        SOCK_CLOSURE => DrawKind::ClosurePanel,
        _ => DrawKind::Value,
    };
    DrawPlan { kind, label, active: usage.is_used, property: "value" }
}

/// Automatic inputs supplied by the caller: the first `num_float_inputs`
/// float inputs and first `num_color_inputs` color inputs, in order.
pub fn find_automatic_inputs(
    input_types: &[i32],
    num_float_inputs: usize,
    num_color_inputs: usize,
) -> Vec<bool> {
    let mut supplied = vec![false; input_types.len()];
    let mut floats_left = num_float_inputs;
    let mut colors_left = num_color_inputs;
    for (i, ty) in input_types.iter().enumerate() {
        if floats_left > 0 && *ty == SOCK_FLOAT {
            supplied[i] = true;
            floats_left -= 1;
        } else if colors_left > 0 && *ty == SOCK_RGBA {
            supplied[i] = true;
            colors_left -= 1;
        }
    }
    supplied
}

/// Group-shape error messages, in upstream order.
pub fn error_messages(
    input_types: &[i32],
    output_types: &[i32],
    is_mask_used: bool,
) -> Vec<&'static str> {
    let mut messages = Vec::new();
    if !input_types.is_empty() && input_types[0] != SOCK_RGBA {
        messages.push("The first node group input must have the Color type");
    }
    if is_mask_used {
        if input_types.len() < 2 {
            messages.push("Node group must have at least two inputs to use the mask input");
        } else if input_types[1] != SOCK_RGBA {
            messages.push("The second node group input must have the Color type");
        }
    }
    if output_types.is_empty() {
        messages.push("Node group must have an output");
    } else if output_types[0] != SOCK_RGBA {
        messages.push("The first node group output must have the Color type");
    }
    messages
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskInputKind {
    Strip,
    Id,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaskInputPlan {
    /// Properties drawn, in order.
    pub properties: Vec<&'static str>,
    pub type_expanded: bool,
}

pub fn mask_input_plan(kind: MaskInputKind) -> MaskInputPlan {
    match kind {
        MaskInputKind::Strip => MaskInputPlan {
            properties: vec!["input_mask_type", "input_mask_strip"],
            type_expanded: true,
        },
        MaskInputKind::Id => MaskInputPlan {
            properties: vec!["input_mask_type", "input_mask_id", "mask_time"],
            type_expanded: true,
        },
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModifierUiPlan {
    pub show_datablock_selector: bool,
    pub new_operator: Option<&'static str>,
    pub errors: Vec<&'static str>,
    pub supplied_inputs: Vec<bool>,
    pub mask_panel_label: &'static str,
}

/// Modifier UI: datablock selector (unless hidden), errors, supplied
/// color inputs (1, or 2 with mask), mask panel always offered.
pub fn modifier_ui_plan(
    has_node_group: bool,
    node_group_missing: bool,
    hide_datablock_selector: bool,
    is_mask_used: bool,
    input_types: &[i32],
    output_types: &[i32],
) -> ModifierUiPlan {
    let mut plan = ModifierUiPlan {
        show_datablock_selector: !hide_datablock_selector,
        new_operator: if hide_datablock_selector {
            None
        } else if !has_node_group {
            Some("node.new_compositor_sequencer_node_group")
        } else {
            Some("node.duplicate_compositing_modifier_node_group")
        },
        errors: Vec::new(),
        supplied_inputs: Vec::new(),
        mask_panel_label: "Mask Input",
    };
    if has_node_group && !node_group_missing {
        plan.errors = error_messages(input_types, output_types, is_mask_used);
        plan.supplied_inputs =
            find_automatic_inputs(input_types, 0, if is_mask_used { 2 } else { 1 });
    }
    plan
}

/// Effect UI: one automatic float input plus `effect_num_inputs` colors.
/// Returns None when the strip is not a compositor effect with a group.
pub fn effect_supplied_inputs(
    is_compositor_effect: bool,
    has_node_group: bool,
    node_group_missing: bool,
    effect_num_inputs: usize,
    input_types: &[i32],
) -> Option<Vec<bool>> {
    if !is_compositor_effect || !has_node_group || node_group_missing {
        return None;
    }
    Some(find_automatic_inputs(input_types, 1, effect_num_inputs))
}

/// Usage defaults when the effect provides fewer entries than inputs.
pub fn effect_usages(
    input_count: usize,
    used: &[bool],
    visible: &[bool],
) -> Vec<SocketUsage> {
    (0..input_count)
        .map(|i| SocketUsage {
            is_used: used.get(i).copied().unwrap_or(true),
            is_visible: visible.get(i).copied().unwrap_or(true),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_inputs() {
        let types = [SOCK_RGBA, SOCK_FLOAT, SOCK_RGBA, SOCK_FLOAT];
        assert_eq!(find_automatic_inputs(&types, 0, 1), vec![true, false, false, false]);
        assert_eq!(find_automatic_inputs(&types, 1, 2), vec![true, true, true, false]);
    }

    #[test]
    fn error_message_order() {
        let messages = error_messages(&[SOCK_FLOAT], &[], true);
        assert_eq!(
            messages,
            vec![
                "The first node group input must have the Color type",
                "Node group must have at least two inputs to use the mask input",
                "Node group must have an output",
            ]
        );
        assert!(error_messages(&[SOCK_RGBA, SOCK_RGBA], &[SOCK_RGBA], true).is_empty());
    }

    #[test]
    fn draw_plan_rules() {
        let socket = InterfaceSocketStandIn::new("Panel Factor", SOCK_FLOAT);
        let plan = draw_property_for_socket(
            &socket,
            SocketUsage { is_used: true, is_visible: true },
            Some("Panel"),
        );
        assert_eq!(plan.label, "Factor");
        assert_eq!(plan.kind, DrawKind::Value);
        let hidden = draw_property_for_socket(
            &socket,
            SocketUsage { is_used: true, is_visible: false },
            None,
        );
        assert_eq!(hidden.kind, DrawKind::Hidden);
        let mut menu = InterfaceSocketStandIn::new("", SOCK_MENU);
        menu.menu_expanded = true;
        let plan = draw_property_for_socket(
            &menu,
            SocketUsage { is_used: false, is_visible: true },
            None,
        );
        assert_eq!(plan.label, " ");
    }

    #[test]
    fn modifier_plan() {
        let plan = modifier_ui_plan(
            false,
            false,
            false,
            false,
            &[SOCK_RGBA],
            &[SOCK_RGBA],
        );
        assert_eq!(plan.new_operator, Some("node.new_compositor_sequencer_node_group"));
        assert!(plan.errors.is_empty());
    }
}
