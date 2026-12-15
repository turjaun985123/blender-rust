//! Gizmo group poll helpers that unlink delayed groups from operators/tools.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_gizmo_utils.hh";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "bContext"),
    ("struct", "wmGizmoGroupType"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_gizmo_poll_or_unlink_delayed_from_operator", signature: "bool ED_gizmo_poll_or_unlink_delayed_from_operator(const bContext *C, wmGizmoGroupType *gzgt, const char *idname)", category: "poll" },
    FunctionSpec { name: "ED_gizmo_poll_or_unlink_delayed_from_tool_ex", signature: "bool ED_gizmo_poll_or_unlink_delayed_from_tool_ex(const bContext *C, wmGizmoGroupType *gzgt, const char *gzgt_idname)", category: "poll" },
    FunctionSpec { name: "ED_gizmo_poll_or_unlink_delayed_from_tool", signature: "bool ED_gizmo_poll_or_unlink_delayed_from_tool(const bContext *C, wmGizmoGroupType *gzgt)", category: "poll" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Debug)]
pub struct GizmoGroupType { pub idname: String, pub poll_operator: Option<String>,
    pub poll_tool: Option<String>, pub delayed_unlink: bool }
impl GizmoGroupType {
    /// Poll against the running operator; a mismatch schedules unlinking.
    pub fn poll_or_unlink_delayed_from_operator(&mut self, running: Option<&str>) -> bool {
        let ok = match (&self.poll_operator, running) {
            (Some(want), Some(got)) => want == got,
            (None, _) => true,
            (Some(_), None) => false,
        };
        if !ok { self.delayed_unlink = true; }
        ok
    }
    pub fn poll_or_unlink_delayed_from_tool(&mut self, active_tool: Option<&str>) -> bool {
        let ok = match (&self.poll_tool, active_tool) {
            (Some(want), Some(got)) => want == got,
            (None, _) => true,
            (Some(_), None) => false,
        };
        if !ok { self.delayed_unlink = true; }
        ok
    }
    pub fn take_delayed_unlink(&mut self) -> bool {
        let was = self.delayed_unlink; self.delayed_unlink = false; was
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_gizmo_poll_or_unlink_delayed_from_operator").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
