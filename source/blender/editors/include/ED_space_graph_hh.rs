// Graph editor space runtime: ghost F-Curves plus the animfilter
// runtime cache, editable F-Curve filtering, and the summary tree
// accessor. Curve data is a stand-in table; filtering is real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_space_graph.hh";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written-partial: animfilter channel building recorded as actions";

#[derive(Clone, Debug, PartialEq)]
pub struct FCurveRef {
    pub id: u64,
    pub owner: u64,
    pub rna_path: String,
    pub array_index: i32,
    pub selected: bool,
    pub visible: bool,
    pub editable: bool,
    pub keyframe_count: usize,
}

#[derive(Clone, Debug, Default)]
pub struct SpaceGraphRuntime {
    pub flag: u8,
    pub ghost_curves: Vec<FCurveRef>,
    pub summary_generation: u64,
    pub summary_names: Vec<String>,
}
impl SpaceGraphRuntime {
    pub fn add_ghost_curves(&mut self, curves: impl IntoIterator<Item = FCurveRef>) {
        self.ghost_curves.extend(curves);
    }
    pub fn clear_ghost_curves(&mut self) { self.ghost_curves.clear(); }
    pub fn ghost_keyframe_total(&self) -> usize {
        self.ghost_curves.iter().map(|c| c.keyframe_count).sum()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GraphSpaceAction { RebuildSummaryTree }

/// Editable F-Curves: visible, editable, and (when `only_selected`)
/// selected — mirroring the animfilter editable-list contract.
pub fn get_editable_fcurves(curves: &[FCurveRef], only_selected: bool) -> Vec<u64> {
    curves.iter()
        .filter(|c| c.visible && c.editable && (!only_selected || c.selected))
        .map(|c| c.id)
        .collect()
}

/// Summary tree group names, rebuilt when the channel generation moved.
pub fn get_summary_tree<'a>(runtime: &'a mut SpaceGraphRuntime, curves: &[FCurveRef],
                        generation: u64) -> (&'a [String], Vec<GraphSpaceAction>) {
    let mut actions = Vec::new();
    if runtime.summary_generation != generation {
        runtime.summary_names.clear();
        for curve in curves.iter().filter(|c| c.visible) {
            let group = curve.rna_path.split('.').next().unwrap_or(&curve.rna_path);
            if !runtime.summary_names.iter().any(|n| n == group) {
                runtime.summary_names.push(group.to_string());
            }
        }
        runtime.summary_generation = generation;
        actions.push(GraphSpaceAction::RebuildSummaryTree);
    }
    (&runtime.summary_names, actions)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editable_filter_and_ghosts() {
        let curves = vec![
            FCurveRef { id: 1, owner: 9, rna_path: "location".into(), array_index: 0,
                selected: true, visible: true, editable: true, keyframe_count: 3 },
            FCurveRef { id: 2, owner: 9, rna_path: "rotation_euler".into(), array_index: 2,
                selected: false, visible: true, editable: true, keyframe_count: 2 },
            FCurveRef { id: 3, owner: 9, rna_path: "scale".into(), array_index: 0,
                selected: true, visible: false, editable: true, keyframe_count: 1 },
        ];
        assert_eq!(get_editable_fcurves(&curves, true), vec![1]);
        assert_eq!(get_editable_fcurves(&curves, false), vec![1, 2]);
        let mut rt = SpaceGraphRuntime::default();
        rt.add_ghost_curves(curves.clone());
        assert_eq!(rt.ghost_keyframe_total(), 6);
        let (names, actions) = get_summary_tree(&mut rt, &curves, 1);
        assert_eq!(names, ["location", "rotation_euler"]);
        assert_eq!(actions.len(), 1);
    }
}
