//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_warning.cc` (upstream 7d892b4e).
//! Warning: pass Show through and emit a custom node warning when shown.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_warning.cc";
pub const ORIGINAL_LINES: u32 = 164;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Warning"];
pub const UI_DESCRIPTION: &str = "Create custom warnings in node groups";
pub const IDNAMES: &[&str] = &["GeometryNodeWarning"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_INTERFACE"];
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
    PropertyDef { name: "warning_type", kind: "enum", default_value: "WARNING", items: "ERROR,WARNING,INFO" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Show", identifier: "Show", socket_type: "Bool", structure_type: "Single", default_value: "true", min: "", max: "", flags: "hide_value", description: "" },
    SocketDef { name: "Message", identifier: "Message", socket_type: "String", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Show", identifier: "Show", socket_type: "Bool", structure_type: "Single", default_value: "", min: "", max: "", flags: "align_with_previous", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WarningType { Error, Warning, Info }
impl WarningType {
    pub fn from_custom1(v: i32) -> Self {
        match v { 0 => Self::Error, 2 => Self::Info, _ => Self::Warning }
    }
    pub fn label(self) -> &'static str {
        match self { Self::Error => "Error", Self::Warning => "Warning", Self::Info => "Info" }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ExecResult {
    pub show: bool,
    pub warning: Option<(WarningType, String)>,
}
/// Show is forwarded unchanged (lazy: Message is only requested when
/// Show is true); a shown warning carries the stored warning type.
/// Node label is the warning type name.
pub fn execute(show: bool, message: impl FnOnce() -> String,
               warning_type: WarningType) -> ExecResult {
    if show {
        ExecResult { show, warning: Some((warning_type, message())) }
    } else {
        ExecResult { show, warning: None }
    }
}
pub fn node_label(warning_type: WarningType) -> &'static str { warning_type.label() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn shown_and_hidden() {
        let r = execute(true, || "careful".to_string(), WarningType::Warning);
        assert_eq!(r.warning, Some((WarningType::Warning, "careful".to_string())));
        let r = execute(false, || panic!("message must stay lazy"), WarningType::Error);
        assert!(r.warning.is_none() && !r.show);
        assert_eq!(node_label(WarningType::Info), "Info");
    }
}
