//! Rust port of `source/blender/nodes/intern/geometry_nodes_caller_ui.cc`
//! (upstream 7d892b4e). Caller UI for geometry node groups (modifier and
//! operator redo): input property drawing per socket type, attribute /
//! layer search, warnings panel, output-attributes, bake and named-
//! attributes panels. Layout is a stand-in plan; type tables, panel
//! names, operators and visibility rules mirror upstream.

pub const ORIGINAL_PATH: &str =
    "source/blender/nodes/intern/geometry_nodes_caller_ui.cc";
pub const ORIGINAL_LINES: u32 = 1002;
pub const STATUS: &str =
    "written-partial: real ui::Layout/RNA drawing and eval-log lookup omitted (draw-plan stand-ins)";

/// Socket type ids (DNA_node_types.h).
pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_VECTOR: i32 = 1;
pub const SOCK_RGBA: i32 = 2;
pub const SOCK_BOOLEAN: i32 = 4;
pub const SOCK_INT: i32 = 6;
pub const SOCK_STRING: i32 = 7;
pub const SOCK_OBJECT: i32 = 8;
pub const SOCK_IMAGE: i32 = 9;
pub const SOCK_GEOMETRY: i32 = 10;
pub const SOCK_COLLECTION: i32 = 11;
pub const SOCK_MATERIAL: i32 = 13;
pub const SOCK_ROTATION: i32 = 14;
pub const SOCK_MENU: i32 = 15;
pub const SOCK_MATRIX: i32 = 16;
pub const SOCK_BUNDLE: i32 = 17;
pub const SOCK_CLOSURE: i32 = 18;
pub const SOCK_FONT: i32 = 19;
pub const SOCK_SCENE: i32 = 20;
pub const SOCK_TEXT_ID: i32 = 21;
pub const SOCK_MASK: i32 = 22;
pub const SOCK_SOUND: i32 = 23;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum GeometryNodesInputType {
    Fallback = 0,
    Value = 1,
    Attribute = 2,
    Layer = 3,
    BuiltinClosure = 4,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SocketUsage {
    pub is_used: bool,
    pub is_visible: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceSocketStandIn {
    pub name: String,
    pub identifier: String,
    pub socket_type: i32,
    pub menu_expanded: bool,
    pub hide_in_modifier: bool,
    pub is_layer_selection_field: bool,
    pub has_attribute_toggle: bool,
}

impl InterfaceSocketStandIn {
    pub fn new(name: &str, socket_type: i32) -> Self {
        Self {
            name: name.to_string(),
            identifier: name.to_string(),
            socket_type,
            menu_expanded: false,
            hide_in_modifier: false,
            is_layer_selection_field: false,
            has_attribute_toggle: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawKind {
    Hidden,
    Value,
    /// Attribute search button instead of the value.
    AttributeSearch,
    LayerNameSearch,
    /// prop_search over a Main collection.
    IdSearch(&'static str),
    /// template_id with open/new operators.
    TemplateId { new_op: Option<&'static str>, unlink_op: Option<&'static str> },
    Menu { expanded: bool },
    ClosurePanel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawPlan {
    pub kind: DrawKind,
    pub label: String,
    pub active: bool,
    /// Blank spacer label appended when there is no attribute toggle.
    pub trailing_blank: bool,
}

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
    input_type: GeometryNodesInputType,
    parent_name: Option<&str>,
) -> DrawPlan {
    let hidden = DrawPlan {
        kind: DrawKind::Hidden,
        label: String::new(),
        active: false,
        trailing_blank: false,
    };
    if !usage.is_visible {
        return hidden;
    }
    if matches!(socket.socket_type, SOCK_GEOMETRY | SOCK_MATRIX | SOCK_BUNDLE) {
        return hidden;
    }
    let mut label = strip_parent_prefix(&socket.name, parent_name);
    let kind = match socket.socket_type {
        SOCK_CLOSURE => DrawKind::ClosurePanel,
        SOCK_OBJECT => DrawKind::IdSearch("objects"),
        SOCK_COLLECTION => DrawKind::IdSearch("collections"),
        SOCK_MATERIAL => DrawKind::IdSearch("materials"),
        SOCK_FONT => DrawKind::TemplateId {
            new_op: Some("FONT_OT_open"),
            unlink_op: Some("FONT_OT_unlink"),
        },
        SOCK_SCENE => DrawKind::IdSearch("scenes"),
        SOCK_TEXT_ID => DrawKind::IdSearch("texts"),
        SOCK_MASK => DrawKind::IdSearch("masks"),
        SOCK_SOUND => DrawKind::TemplateId { new_op: Some("SOUND_OT_open"), unlink_op: None },
        SOCK_IMAGE => DrawKind::TemplateId { new_op: Some("image.new"), unlink_op: None },
        SOCK_MENU => {
            if socket.menu_expanded && label.is_empty() {
                label = " ".to_string();
            }
            DrawKind::Menu { expanded: socket.menu_expanded }
        }
        SOCK_BOOLEAN if socket.is_layer_selection_field => DrawKind::LayerNameSearch,
        _ => {
            if socket.has_attribute_toggle
                && input_type == GeometryNodesInputType::Attribute
            {
                DrawKind::AttributeSearch
            } else {
                DrawKind::Value
            }
        }
    };
    DrawPlan {
        kind,
        label,
        active: usage.is_used,
        trailing_blank: !socket.has_attribute_toggle,
    }
}

/// Search data resolution guard: no search info while animation plays
/// (stale-pointer workaround upstream) or without a node group.
pub fn search_info_available(
    animation_playing: bool,
    object_found: bool,
    modifier_found: bool,
    has_node_group: bool,
    node_group_missing: bool,
) -> bool {
    !animation_playing
        && object_found
        && modifier_found
        && has_node_group
        && !node_group_missing
}

/// Undo labels pushed by search exec functions.
pub const ASSIGN_LAYER_NAME_UNDO: &str = "Assign Layer Name";
pub const ASSIGN_ATTRIBUTE_NAME_UNDO: &str = "Assign Attribute Name";
pub const LAYER_PLACEHOLDER: &str = "Layer";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WarningType {
    Info,
    Warning,
    Error,
}

impl WarningType {
    pub fn severity(self) -> i32 {
        match self {
            WarningType::Error => 2,
            WarningType::Warning => 1,
            WarningType::Info => 0,
        }
    }
}

/// "Errors (n), Warnings (n), Info (n)" with empty parts omitted.
pub fn node_warning_panel_name(num_errors: usize, num_warnings: usize, num_infos: usize) -> String {
    let mut parts = Vec::new();
    if num_errors > 0 {
        parts.push(format!("Errors ({num_errors})"));
    }
    if num_warnings > 0 {
        parts.push(format!("Warnings ({num_warnings})"));
    }
    if num_infos > 0 {
        parts.push(format!("Info ({num_infos})"));
    }
    parts.join(", ")
}

/// Warnings sorted by severity descending, then message (natural,
/// case-insensitive approximation).
pub fn sort_warnings(warnings: &[(WarningType, String)]) -> Vec<(WarningType, String)> {
    let mut sorted = warnings.to_vec();
    sorted.sort_by(|a, b| {
        b.0.severity()
            .cmp(&a.0.severity())
            .then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase()))
    });
    sorted
}

pub fn warning_counts(warnings: &[(WarningType, String)]) -> (usize, usize, usize) {
    let count = |ty: WarningType| warnings.iter().filter(|(t, _)| *t == ty).count();
    (count(WarningType::Error), count(WarningType::Warning), count(WarningType::Info))
}

/// Socket types with an attribute toggle (field-capable value types).
pub fn socket_type_has_attribute_toggle(socket_type: i32) -> bool {
    matches!(
        socket_type,
        SOCK_FLOAT | SOCK_VECTOR | SOCK_RGBA | SOCK_BOOLEAN | SOCK_INT | SOCK_ROTATION | SOCK_MATRIX
    )
}

pub fn has_output_attribute(outputs: &[(i32, SocketUsage)], tree_missing: bool) -> bool {
    if tree_missing {
        return false;
    }
    outputs
        .iter()
        .any(|(ty, usage)| usage.is_visible && socket_type_has_attribute_toggle(*ty))
}

/// Output sockets drawn in the Output Attributes panel.
pub fn output_attribute_sockets(outputs: &[(i32, SocketUsage)]) -> Vec<usize> {
    outputs
        .iter()
        .enumerate()
        .filter(|(_, (ty, usage))| {
            usage.is_visible && socket_type_has_attribute_toggle(*ty)
        })
        .map(|(i, _)| i)
        .collect()
}

pub const BAKE_PANEL_PROPERTIES: &[(&str, Option<&str>)] =
    &[("bake_target", None), ("bake_directory", Some("Bake Path"))];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NamedAttributeUsage {
    pub read: bool,
    pub write: bool,
    pub remove: bool,
}

pub fn named_attribute_usage_label(usage: NamedAttributeUsage) -> String {
    let mut parts = Vec::new();
    if usage.read {
        parts.push("Read");
    }
    if usage.write {
        parts.push("Write");
    }
    if usage.remove {
        parts.push("Remove");
    }
    parts.join(", ")
}

pub const NO_NAMED_ATTRIBUTES_LABEL: &str = "No named attributes used";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModifierUiPlan {
    pub new_operator: &'static str,
    pub attribute_toggle_operator: &'static str,
    pub panels: Vec<(&'static str, &'static str)>, // (property, label)
}

/// Modifier UI structure: node-group selector, inputs, then Output
/// Attributes and Manage (Bake + Named Attributes) panels.
pub fn modifier_ui_plan(has_node_group: bool) -> ModifierUiPlan {
    ModifierUiPlan {
        new_operator: if has_node_group {
            "object.geometry_node_tree_copy_assign"
        } else {
            "node.new_geometry_node_group_assign"
        },
        attribute_toggle_operator: "object.geometry_nodes_input_attribute_toggle",
        panels: vec![
            ("open_output_attributes_panel", "Output Attributes"),
            ("open_manage_panel", "Manage"),
            ("open_bake_panel", "Bake"),
            ("open_named_attributes_panel", "Named Attributes"),
            ("open_warnings_panel", ""),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warning_panel_name() {
        assert_eq!(node_warning_panel_name(2, 1, 3), "Errors (2), Warnings (1), Info (3)");
        assert_eq!(node_warning_panel_name(0, 1, 0), "Warnings (1)");
        assert_eq!(node_warning_panel_name(0, 0, 0), "");
    }

    #[test]
    fn draw_kinds() {
        let usage = SocketUsage { is_used: true, is_visible: true };
        let object = InterfaceSocketStandIn::new("Object", SOCK_OBJECT);
        assert_eq!(
            draw_property_for_socket(&object, usage, GeometryNodesInputType::Value, None).kind,
            DrawKind::IdSearch("objects")
        );
        let geometry = InterfaceSocketStandIn::new("Geometry", SOCK_GEOMETRY);
        assert_eq!(
            draw_property_for_socket(&geometry, usage, GeometryNodesInputType::Value, None).kind,
            DrawKind::Hidden
        );
        let mut field = InterfaceSocketStandIn::new("Factor", SOCK_FLOAT);
        field.has_attribute_toggle = true;
        assert_eq!(
            draw_property_for_socket(&field, usage, GeometryNodesInputType::Attribute, None)
                .kind,
            DrawKind::AttributeSearch
        );
    }

    #[test]
    fn output_attributes_and_usage_label() {
        let outputs = [
            (SOCK_GEOMETRY, SocketUsage { is_used: true, is_visible: true }),
            (SOCK_FLOAT, SocketUsage { is_used: true, is_visible: true }),
            (SOCK_FLOAT, SocketUsage { is_used: true, is_visible: false }),
        ];
        assert!(has_output_attribute(&outputs, false));
        assert_eq!(output_attribute_sockets(&outputs), vec![1]);
        assert_eq!(
            named_attribute_usage_label(NamedAttributeUsage {
                read: true,
                write: true,
                remove: false
            }),
            "Read, Write"
        );
    }
}
