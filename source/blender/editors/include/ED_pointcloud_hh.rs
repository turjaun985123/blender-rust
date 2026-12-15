//! Point-cloud editing: selection, attributes and operators.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_pointcloud.hh";
pub const ORIGINAL_LINES: u32 = 154;
pub const STATUS: &str = "written-partial: point selection/attribute logic over stand-ins; geometry storage recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "ARegion"),
    ("struct", "bContext"),
    ("struct", "PointCloud"),
    ("struct", "rcti"),
    ("struct", "UndoType"),
    ("struct", "wmKeyConfig"),
    ("struct", "wmOperator"),
    ("struct", "wmOperatorType"),
    ("class", "AttrType"),
    ("struct", "GSpanAttributeWriter"),
    ("class", "GMutableSpan"),
    ("struct", "FindClosestData"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "operatortypes_pointcloud", signature: "void operatortypes_pointcloud()", category: "operator-registration" },
    FunctionSpec { name: "operatormacros_pointcloud", signature: "void operatormacros_pointcloud()", category: "operator-registration" },
    FunctionSpec { name: "keymap_pointcloud", signature: "void keymap_pointcloud(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "undosys_type_register", signature: "void undosys_type_register(UndoType *ut)", category: "undo" },
    FunctionSpec { name: "get_unique_editable_pointclouds", signature: "VectorSet<PointCloud *> get_unique_editable_pointclouds(const bContext &C)", category: "editor" },
    FunctionSpec { name: "fill_selection_true", signature: "void fill_selection_true(GMutableSpan selection)", category: "selection" },
    FunctionSpec { name: "fill_selection_false", signature: "void fill_selection_false(GMutableSpan selection, const IndexMask &mask)", category: "selection" },
    FunctionSpec { name: "fill_selection_true", signature: "void fill_selection_true(GMutableSpan selection, const IndexMask &mask)", category: "selection" },
    FunctionSpec { name: "has_anything_selected", signature: "bool has_anything_selected(const PointCloud &pointcloud)", category: "selection" },
    FunctionSpec { name: "select_all", signature: "void select_all(PointCloud &pointcloud, int action)", category: "selection" },
    FunctionSpec { name: "ensure_selection_attribute", signature: "bke::GSpanAttributeWriter ensure_selection_attribute(PointCloud &pointcloud, bke::AttrType create_type)", category: "selection" },
    FunctionSpec { name: "select_box", signature: "bool select_box(PointCloud &pointcloud, const ARegion &region, const float4x4 &projection, const rcti &rect, const eSelectOp sel_op)", category: "selection" },
    FunctionSpec { name: "select_lasso", signature: "bool select_lasso(PointCloud &pointcloud, const ARegion &region, const float4x4 &projection, const Span<int2> lasso_coords, const eSelectOp sel_op)", category: "selection" },
    FunctionSpec { name: "select_circle", signature: "bool select_circle(PointCloud &pointcloud, const ARegion &region, const float4x4 &projection, const int2 coord, const float radius, const eSelectOp sel_op)", category: "selection" },
    FunctionSpec { name: "max", signature: "std::numeric_limits<float>:: max()", category: "editor" },
    FunctionSpec { name: "find_closest_point_to_screen_co", signature: "std::optional<FindClosestData> find_closest_point_to_screen_co(const ARegion &region, const Span<float3> positions, const float4x4 &projection, const IndexMask &points_mask, const float2 mouse_pos, const float radius, const FindClosestData &initial_closest)", category: "editor" },
    FunctionSpec { name: "retrieve_selected_points", signature: "IndexMask retrieve_selected_points(const PointCloud &pointcloud, IndexMaskMemory &memory)", category: "selection" },
    FunctionSpec { name: "remove_selection", signature: "bool remove_selection(PointCloud &pointcloud)", category: "selection" },
    FunctionSpec { name: "copy_selection", signature: "PointCloud * copy_selection(const PointCloud &src, const IndexMask &mask)", category: "selection" },
    FunctionSpec { name: "editable_pointcloud_in_edit_mode_poll", signature: "bool editable_pointcloud_in_edit_mode_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "POINTCLOUD_OT_attribute_set", signature: "void POINTCLOUD_OT_attribute_set(wmOperatorType *ot)", category: "editor" },
    FunctionSpec { name: "POINTCLOUD_OT_duplicate", signature: "void POINTCLOUD_OT_duplicate(wmOperatorType *ot)", category: "editor" },
    FunctionSpec { name: "POINTCLOUD_OT_separate", signature: "void POINTCLOUD_OT_separate(wmOperatorType *ot)", category: "editor" },
    FunctionSpec { name: "join_objects_exec", signature: "wmOperatorStatus join_objects_exec(bContext *C, wmOperator *op)", category: "join" },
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

#[derive(Clone, Debug, Default)]
pub struct PointCloudEdit { pub positions: Vec<[f32; 3]>, pub selected: Vec<bool>,
    pub radii: Vec<f32> }
impl PointCloudEdit {
    pub fn has_anything_selected(&self) -> bool { self.selected.iter().any(|s| *s) }
    pub fn select_all(&mut self, action: i32) {
        for s in &mut self.selected {
            *s = match action { 0 => false, 1 => true, _ => !*s };
        }
    }
    pub fn ensure_selection_attribute(&mut self) {
        self.selected.resize(self.positions.len(), false);
    }
    pub fn retrieve_selected(&self) -> Vec<usize> {
        self.selected.iter().enumerate().filter(|(_, s)| **s).map(|(i, _)| i).collect()
    }
    pub fn remove_selected(&mut self) -> usize {
        let keep: Vec<usize> = (0..self.positions.len())
            .filter(|i| !self.selected.get(*i).copied().unwrap_or(false)).collect();
        let removed = self.positions.len() - keep.len();
        self.positions = keep.iter().map(|i| self.positions[*i]).collect();
        if self.radii.len() == keep.len() + removed {
            self.radii = keep.iter().map(|i| self.radii[*i]).collect();
        }
        self.selected = vec![false; self.positions.len()];
        removed
    }
    pub fn copy_selected(&self) -> PointCloudEdit {
        let idx = self.retrieve_selected();
        PointCloudEdit {
            positions: idx.iter().map(|i| self.positions[*i]).collect(),
            selected: vec![true; idx.len()],
            radii: idx.iter().filter_map(|i| self.radii.get(*i).copied()).collect(),
        }
    }
    pub fn select_box(&mut self, min: [f32; 2], max: [f32; 2],
                      projected: &dyn Fn([f32; 3]) -> [f32; 2], action: i32) -> usize {
        let mut hit = 0;
        for (i, p) in self.positions.iter().enumerate() {
            let s = projected(*p);
            if s[0] >= min[0] && s[0] <= max[0] && s[1] >= min[1] && s[1] <= max[1] {
                if let Some(slot) = self.selected.get_mut(i) {
                    *slot = match action { 0 => false, 1 => true, _ => !*slot };
                    hit += 1;
                }
            }
        }
        hit
    }
    pub fn closest_to_screen(&self, target: [f32; 2],
                             projected: &dyn Fn([f32; 3]) -> [f32; 2])
        -> Option<(usize, f32)> {
        self.positions.iter().enumerate().map(|(i, p)| {
            let s = projected(*p);
            (i, ((s[0] - target[0]).powi(2) + (s[1] - target[1]).powi(2)).sqrt())
        }).min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("operatortypes_pointcloud").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
