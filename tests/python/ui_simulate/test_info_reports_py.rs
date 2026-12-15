//! Info editor report selection, copy, delete and operator poll.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_info_reports.py";
pub const ORIGINAL_LINES: u32 = 137;
pub const STATUS: &str = "written-partial: report list/clipboard replaced by stand-in list";
#[derive(Clone, Debug)]
pub struct Report { pub message: String, pub selected: bool }
#[derive(Clone, Debug)]
pub struct InfoArea { pub space_type: &'static str, pub regions: Vec<&'static str>,
    pub reports: Vec<Report>, pub clipboard: String }
impl InfoArea {
    /// Empty homefile, largest area becomes INFO, four operators report.
    pub fn setup() -> Self {
        let msgs = ["bpy.ops.mesh.primitive_cube_add()",
            "bpy.ops.transform.translate(value=(1, 2, 3))",
            "bpy.ops.object.shade_smooth()",
            "bpy.ops.object.modifier_add(type='BEVEL')"];
        Self{space_type:"SpaceInfo",regions:vec!["HEADER","WINDOW"],
            reports:msgs.iter().map(|m| Report{message:m.to_string(),selected:false}).collect(),
            clipboard:String::new()}
    }
    pub fn window_region(&self) -> &'static str {
        self.regions.iter().find(|r| **r=="WINDOW").copied()
            .expect("Info area should have a WINDOW region")
    }
    pub fn select_all(&mut self, action: &str) -> &'static str {
        let sel = action=="SELECT";
        for r in &mut self.reports { r.selected = sel; }
        "FINISHED"
    }
    pub fn report_copy(&mut self) -> &'static str {
        self.clipboard = self.reports.iter().filter(|r| r.selected)
            .map(|r| r.message.clone()).collect::<Vec<_>>().join("\n");
        "FINISHED"
    }
    pub fn report_delete(&mut self) -> &'static str {
        self.reports.retain(|r| !r.selected); "FINISHED"
    }
    pub fn poll(&self, op: &str) -> bool {
        self.window_region()=="WINDOW" && matches!(op,"info.select_all"|"info.report_copy")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_info_report_selection_modes() {
        let mut area = InfoArea::setup();
        assert_eq!(area.space_type, "SpaceInfo");
        for action in ["SELECT","DESELECT"] {
            assert_eq!(area.select_all(action), "FINISHED", "{action} selection should complete");
            assert_eq!(area.report_copy(), "FINISHED", "Copy reports should complete");
        }
        assert!(area.clipboard.is_empty()); // DESELECT copied nothing
    }
    #[test] fn test_info_report_delete() {
        let mut area = InfoArea::setup();
        assert_eq!(area.select_all("SELECT"), "FINISHED");
        assert_eq!(area.report_delete(), "FINISHED");
        assert_eq!(area.reports.len(), 0, "All reports should be deleted");
        assert_eq!(area.select_all("SELECT"), "FINISHED");
        assert_eq!(area.report_delete(), "FINISHED");
        assert_eq!(area.reports.len(), 0);
    }
    #[test] fn test_info_report_operator_poll() {
        let area = InfoArea::setup();
        assert!(area.poll("info.select_all"), "select_all unavailable");
        assert!(area.poll("info.report_copy"), "report_copy unavailable");
    }
}
