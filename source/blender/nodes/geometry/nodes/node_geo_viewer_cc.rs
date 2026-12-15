//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_viewer.cc` (upstream 7d892b4e).
//! Viewer: log typed items (geometry/attribute/single values) for the Spreadsheet Editor.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_viewer.cc";
pub const ORIGINAL_LINES: u32 = 574;
pub const STATUS: &str = "written-partial: spreadsheet logging, extra-info drawing and item UI omitted";

pub const UI_NAMES: &[&str] = &["Viewer"];
pub const UI_DESCRIPTION: &str = "Display the input data in the Spreadsheet Editor";
pub const IDNAMES: &[&str] = &["GeometryNodeViewer"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_OUTPUT"];
pub const DEFAULT_WIDTH: u32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    pub flags: &'static str,
    pub description: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
}

pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef { name: "domain", kind: "enum", default_value: "AUTO", items: "AUTO,POINT,EDGE,FACE,CORNER,CURVE,INSTANCE,LAYER" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "<viewer item>", identifier: "<viewer item>", socket_type: "Dynamic", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "", identifier: "__extend__", socket_type: "Extend", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
];

#[derive(Clone, Debug, PartialEq)]
pub struct ViewerItem {
    pub name: String,
    pub identifier: i32,
    pub socket_type: &'static str,
    pub auto_remove: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ViewerStorage {
    pub items: Vec<ViewerItem>,
    pub domain: &'static str, // Auto/Point/Edge/Face/Corner/Curve/Instance/Layer
    pub next_identifier: i32,
}
impl Default for ViewerStorage {
    /// Init: one Float item, domain Auto (legacy data_type CD_PROP_FLOAT).
    fn default() -> Self {
        Self { items: vec![ViewerItem { name: "Value".into(), identifier: 0,
                                        socket_type: "Float", auto_remove: false }],
               domain: "Auto", next_identifier: 1 }
    }
}
pub fn socket_type_supports_attributes(socket_type: &str) -> bool {
    matches!(socket_type, "Float" | "Int" | "Bool" | "Vector" | "Color" | "Rotation")
}
/// Declare: geometry items first, then attribute-capable items (with the
/// domain property shown), then the rest, then __extend__.
pub fn declared_inputs(storage: &ViewerStorage) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for item in &storage.items {
        if item.socket_type == "Geometry" { names.push(item.name.clone()); }
    }
    for item in &storage.items {
        if item.socket_type != "Geometry" { names.push(item.name.clone()); }
    }
    names.push("__extend__".into());
    names
}
#[derive(Clone, Debug, PartialEq)]
pub enum LoggedValue {
    Geometry { component_count: usize },
    Attribute { domain: String, element_count: usize },
    Single(String),
    Empty,
}
/// Logging classification: geometry logs components, attribute-capable
/// fields log as attributes on the chosen domain, singles log as values;
/// unsupported types are skipped.
pub fn log_value(socket_type: &str, is_field: bool, domain: &str,
                 element_count: usize, single: Option<&str>) -> Option<LoggedValue> {
    if socket_type == "Geometry" {
        Some(LoggedValue::Geometry { component_count: element_count })
    } else if socket_type_supports_attributes(socket_type) && is_field {
        Some(LoggedValue::Attribute { domain: domain.to_string(), element_count })
    } else {
        single.map(|s| LoggedValue::Single(s.to_string()))
    }
}
/// Insert-link adds an item for the dragged socket type (auto_remove set
/// for the implicitly created item upstream).
pub fn add_item(storage: &mut ViewerStorage, name: &str, socket_type: &'static str) {
    let id = storage.next_identifier;
    storage.next_identifier += 1;
    storage.items.push(ViewerItem { name: name.into(), identifier: id,
                                    socket_type, auto_remove: true });
}
/// Value formatting for extra-info labels (truncated strings).
pub fn format_single(value: &str, max_display_length: usize) -> String {
    if value.chars().count() > max_display_length {
        value.chars().take(max_display_length).collect::<String>() + "…"
    } else { value.to_string() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn declare_order() {
        let mut s = ViewerStorage::default();
        add_item(&mut s, "Mesh", "Geometry");
        assert_eq!(declared_inputs(&s), vec!["Mesh", "Value", "__extend__"]);
    }
    #[test] fn log_classification() {
        assert!(matches!(log_value("Float", true, "Point", 3, None),
                         Some(LoggedValue::Attribute { .. })));
        assert_eq!(log_value("Float", false, "Auto", 0, Some("1.5")),
                   Some(LoggedValue::Single("1.5".into())));
        assert_eq!(format_single("abcdef", 3), "abc…");
    }
}
