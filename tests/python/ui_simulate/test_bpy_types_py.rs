//! Unregistering an operator still referenced by an open panel popup.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_bpy_types.py";
pub const ORIGINAL_LINES: u32 = 64;
pub const STATUS: &str = "written-partial: live popup refresh replaced by reference-clearing model";
use std::collections::BTreeSet;

#[derive(Clone, Debug)]
pub struct PanelType { pub bl_label: &'static str, pub bl_idname: &'static str,
    pub bl_category: &'static str, pub bl_space_type: &'static str,
    pub bl_region_type: &'static str, pub drawn_operators: Vec<&'static str> }
pub fn test_panel() -> PanelType { PanelType{bl_label:"Test Panel",bl_idname:"TEST_PT_panel",
    bl_category:"Test Panel",bl_space_type:"TEXT_EDITOR",bl_region_type:"UI",
    drawn_operators:vec!["test.operator"]} }
#[derive(Clone, Debug)]
pub struct OperatorType { pub bl_label: &'static str, pub bl_idname: &'static str, pub bl_category: &'static str }
impl OperatorType { pub fn execute(&self) -> &'static str { "FINISHED" } }
pub fn test_operator() -> OperatorType { OperatorType{bl_label:"Test Operator",
    bl_idname:"test.operator",bl_category:"Test Operator"} }
#[derive(Default, Debug)]
pub struct Registry { pub panels: BTreeSet<&'static str>, pub operators: BTreeSet<&'static str>,
    pub popup_panel: Option<&'static str>, pub popup_refs: Vec<&'static str> }
impl Registry {
    pub fn call_panel(&mut self, panel: &PanelType, keep_open: bool) {
        assert!(keep_open);
        self.popup_panel = Some(panel.bl_idname);
        self.popup_refs = panel.drawn_operators.clone();
    }
    pub fn unregister_operator(&mut self, op: &OperatorType) {
        self.operators.remove(op.bl_idname);
        self.popup_refs.retain(|r| *r != op.bl_idname); // refresh drops stale refs
    }
    pub fn press_return(&self) -> Option<&'static str> { self.popup_refs.first().copied() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn unregister_referenced_type() {
        let panel = test_panel(); let op = test_operator();
        assert_eq!(op.execute(), "FINISHED");
        let mut reg = Registry::default();
        reg.panels.insert(panel.bl_idname); reg.operators.insert(op.bl_idname);
        reg.call_panel(&panel, true);
        assert_eq!(reg.press_return(), Some("test.operator"));
        reg.unregister_operator(&op);
        // Activating the refreshed popup must not reach the dead operator.
        assert_eq!(reg.press_return(), None);
        assert!(!reg.operators.contains("test.operator"));
    }
}
