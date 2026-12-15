//! Operator-search poll gating plus the all-operator poll sweep.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_operator_poll.py";
pub const ORIGINAL_LINES: u32 = 114;
pub const STATUS: &str = "written-partial: registered-operator enumeration replaced by supplied operator table";
use std::collections::HashMap;
#[derive(Clone, Debug)]
pub struct GatedOperator { pub bl_idname: &'static str, pub bl_label: &'static str }
impl GatedOperator {
    pub fn poll(&self, scene: &HashMap<String,i64>) -> bool {
        scene.get("ui_test_allow_gated").copied().unwrap_or(0) != 0
    }
    pub fn execute(&self, scene: &mut HashMap<String,i64>) -> &'static str {
        *scene.entry("ui_simulate_marker".into()).or_insert(0) += 1; "FINISHED"
    }
}
pub fn register() -> GatedOperator { GatedOperator{bl_idname:"wm.ui_test_poll_gated",bl_label:"NQZ Gated"} }
/// Search matches the label; only poll-passing operators execute.
pub fn search_operator(op: &GatedOperator, scene: &mut HashMap<String,i64>, text: &str) -> bool {
    if op.bl_label.to_lowercase().contains(&text.to_lowercase()) && op.poll(scene) {
        op.execute(scene); true
    } else { false }
}
pub const UNSETTABLE: &[&str] = &["EMPTY","TOPBAR","STATUSBAR"];
pub fn poll_sweep<F: FnMut(&str,&str)->Result<bool,String>>(
    area_types: &[String], operators: &[String], mut poll: F) -> (usize, Vec<String>) {
    let mut total=0; let mut failures=Vec::new();
    for area in area_types.iter().filter(|a| !UNSETTABLE.contains(&a.as_str())) {
        for op in operators { total+=1;
            if let Err(ex)=poll(area,op) { failures.push(format!("{area}: {op} poll raised {ex}")); } }
    }
    (total, failures)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_operator_search_poll_gating() {
        let op = register();
        let mut scene: HashMap<String,i64> = HashMap::new();
        let marker_before = scene.get("ui_simulate_marker").copied().unwrap_or(0);
        scene.insert("ui_test_allow_gated".into(), 0);
        let m0 = scene.get("ui_simulate_marker").copied().unwrap_or(0);
        assert!(!search_operator(&op,&mut scene,"nqz"));
        assert_eq!(scene.get("ui_simulate_marker").copied().unwrap_or(0), m0,
            "poll=False operator must not be found");
        assert!(!op.poll(&scene));
        scene.insert("ui_test_allow_gated".into(), 1);
        assert!(search_operator(&op,&mut scene,"nqz"));
        assert_eq!(scene["ui_simulate_marker"], m0+1, "poll=True operator must be found");
        assert!(op.poll(&scene));
        scene.remove("ui_test_allow_gated");
        scene.insert("ui_simulate_marker".into(), marker_before);
    }
    #[test] fn test_operator_poll_sweep() {
        let areas: Vec<String> = ["VIEW_3D","IMAGE_EDITOR","TOPBAR","STATUSBAR","EMPTY"]
            .iter().map(|s|s.to_string()).collect();
        let ops: Vec<String> = ["object.delete","mesh.extrude","wm.quit_blender"]
            .iter().map(|s|s.to_string()).collect();
        let (total, failures) = poll_sweep(&areas,&ops,|_,_| Ok(true));
        assert_eq!(total, 6);
        assert_eq!(failures.len(), 0, "{}", failures.join("\n"));
    }
}
