//! Rust port of `source/blender/nodes/intern/warning.cc`: node warning type helpers.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/warning.cc";
pub const ORIGINAL_LINES: u32 = 91;
pub const STATUS: &str = "written-partial: RNA enum name lookup and icon id values substituted by name strings";

/// Values are also written to .blend files; do not renumber.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(i32)]
pub enum NodeWarningType { Error = 0, Warning = 1, Info = 2 }
impl Default for NodeWarningType { fn default() -> Self { Self::Error } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum NodeWarningPropagation {
    All = 0, None = 1, OnlyErrors = 2, OnlyErrorsAndWarnings = 3,
}

/// Report stand-in; `report_type` uses the BKE_report bit values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report { pub report_type: i32, pub message: String }
pub const RPT_ERROR: i32 = 1 << 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeWarning { pub warning_type: NodeWarningType, pub message: String }
impl Default for NodeWarning {
    fn default() -> Self { Self { warning_type: NodeWarningType::Error, message: String::new() } }
}
impl NodeWarning {
    pub fn new(warning_type: NodeWarningType, message: impl Into<String>) -> Self {
        Self { warning_type, message: message.into() }
    }
    /// Only error reports become errors; everything else is info.
    pub fn from_report(report: &Report) -> Self {
        let warning_type = if report.report_type == RPT_ERROR {
            NodeWarningType::Error
        } else { NodeWarningType::Info };
        Self { warning_type, message: report.message.clone() }
    }
}

pub fn node_warning_type_icon(warning_type: NodeWarningType) -> &'static str {
    match warning_type {
        NodeWarningType::Error => "ICON_STATUS_ERROR_FILLED",
        NodeWarningType::Warning => "ICON_STATUS_WARNING_FILLED",
        NodeWarningType::Info => "ICON_STATUS_INFO_FILLED",
    }
}
pub fn node_warning_type_severity(warning_type: NodeWarningType) -> i32 {
    match warning_type {
        NodeWarningType::Error => 3,
        NodeWarningType::Warning => 2,
        NodeWarningType::Info => 1,
    }
}
pub fn node_warning_type_name(warning_type: NodeWarningType) -> &'static str {
    match warning_type {
        NodeWarningType::Error => "Error",
        NodeWarningType::Warning => "Warning",
        NodeWarningType::Info => "Info",
    }
}
pub fn warning_is_propagated(propagation: NodeWarningPropagation,
                             warning_type: NodeWarningType) -> bool {
    match propagation {
        NodeWarningPropagation::All => true,
        NodeWarningPropagation::None => false,
        NodeWarningPropagation::OnlyErrors => warning_type == NodeWarningType::Error,
        NodeWarningPropagation::OnlyErrorsAndWarnings =>
            matches!(warning_type, NodeWarningType::Error | NodeWarningType::Warning),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn helpers() {
        assert_eq!(node_warning_type_severity(NodeWarningType::Error), 3);
        assert!(warning_is_propagated(NodeWarningPropagation::OnlyErrors, NodeWarningType::Error));
        assert!(!warning_is_propagated(NodeWarningPropagation::OnlyErrors, NodeWarningType::Warning));
        let w = NodeWarning::from_report(&Report { report_type: 0, message: "m".into() });
        assert_eq!(w.warning_type, NodeWarningType::Info);
    }
}
