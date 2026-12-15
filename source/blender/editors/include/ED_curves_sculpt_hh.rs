//! Curves sculpt operator registration entry point.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_curves_sculpt.hh";
pub const ORIGINAL_LINES: u32 = 15;
pub const STATUS: &str = "written";

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_operatortypes_sculpt_curves", signature: "void ED_operatortypes_sculpt_curves()", category: "operator-registration" },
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str, pub undo: bool }
/// Brush/tool operators registered for curves sculpt mode.
pub const CURVES_SCULPT_OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "SCULPT_CURVES_OT_brush_stroke", name: "Curves Sculpt Brush", undo: true },
    OperatorDef { idname: "SCULPT_CURVES_OT_select_grow", name: "Select Grow", undo: true },
    OperatorDef { idname: "SCULPT_CURVES_OT_minimum_length", name: "Minimum Length", undo: true },
];
pub fn operatortypes_sculpt_curves() -> Vec<HostAction> {
    CURVES_SCULPT_OPERATORS.iter().map(|op| HostAction::Register(op.idname)).collect()
}
pub fn find_operator(idname: &str) -> Option<&'static OperatorDef> {
    CURVES_SCULPT_OPERATORS.iter().find(|op| op.idname == idname)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_operatortypes_sculpt_curves").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
