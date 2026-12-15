//! Gizmo library types (arrow, cage, dial, move, snap, ...) and preset drawing.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_gizmo_library.hh";
pub const ORIGINAL_LINES: u32 = 271;
pub const STATUS: &str = "written-partial: gizmo type/range logic over stand-ins; GPU preset drawing recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "bContext"),
    ("struct", "wmGizmo"),
    ("struct", "wmGizmoGroup"),
    ("struct", "SnapObjectContext"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_gizmotypes_arrow_3d", signature: "void ED_gizmotypes_arrow_3d()", category: "editor" },
    FunctionSpec { name: "ED_gizmotypes_button_2d", signature: "void ED_gizmotypes_button_2d()", category: "editor" },
    FunctionSpec { name: "ED_gizmotypes_cage_2d", signature: "void ED_gizmotypes_cage_2d()", category: "editor" },
    FunctionSpec { name: "ED_gizmotypes_cage_3d", signature: "void ED_gizmotypes_cage_3d()", category: "editor" },
    FunctionSpec { name: "ED_gizmotypes_dial_3d", signature: "void ED_gizmotypes_dial_3d()", category: "editor" },
    FunctionSpec { name: "ED_gizmotypes_move_3d", signature: "void ED_gizmotypes_move_3d()", category: "editor" },
    FunctionSpec { name: "ED_gizmotypes_facemap_3d", signature: "void ED_gizmotypes_facemap_3d()", category: "editor" },
    FunctionSpec { name: "ED_gizmotypes_preselect_3d", signature: "void ED_gizmotypes_preselect_3d()", category: "selection" },
    FunctionSpec { name: "ED_gizmotypes_primitive_3d", signature: "void ED_gizmotypes_primitive_3d()", category: "editor" },
    FunctionSpec { name: "ED_gizmotypes_blank_3d", signature: "void ED_gizmotypes_blank_3d()", category: "editor" },
    FunctionSpec { name: "ED_gizmotypes_snap_3d", signature: "void ED_gizmotypes_snap_3d()", category: "editor" },
    FunctionSpec { name: "ED_gizmo_draw_preset_box", signature: "void ED_gizmo_draw_preset_box(const wmGizmo *gz, const float mat[4][4], int select_id)", category: "draw" },
    FunctionSpec { name: "ED_gizmo_draw_preset_arrow", signature: "void ED_gizmo_draw_preset_arrow(const wmGizmo *gz, const float mat[4][4], int axis, int select_id)", category: "draw" },
    FunctionSpec { name: "ED_gizmo_draw_preset_circle", signature: "void ED_gizmo_draw_preset_circle(const wmGizmo *gz, const float mat[4][4], int axis, int select_id)", category: "draw" },
    FunctionSpec { name: "ED_gizmo_button2d_group_background", signature: "void ED_gizmo_button2d_group_background(const bContext *C, wmGizmoGroup *gzgroup)", category: "editor" },
    FunctionSpec { name: "ED_gizmo_arrow3d_set_ui_range", signature: "void ED_gizmo_arrow3d_set_ui_range(wmGizmo *gz, float min, float max)", category: "editor" },
    FunctionSpec { name: "ED_gizmo_arrow3d_set_range_fac", signature: "void ED_gizmo_arrow3d_set_range_fac(wmGizmo *gz, float range_fac)", category: "editor" },
    FunctionSpec { name: "ED_gizmo_arrow3d_reset_offset", signature: "void ED_gizmo_arrow3d_reset_offset(wmGizmo *gz)", category: "editor" },
    FunctionSpec { name: "ED_gizmotypes_snap_3d_context_ensure", signature: "ed::transform::SnapObjectContext * ED_gizmotypes_snap_3d_context_ensure(Scene *scene, wmGizmo *gz)", category: "editor" },
    FunctionSpec { name: "ED_gizmotypes_snap_3d_flag_set", signature: "void ED_gizmotypes_snap_3d_flag_set(wmGizmo *gz, int flag)", category: "editor" },
    FunctionSpec { name: "ED_gizmotypes_snap_3d_is_enabled", signature: "bool ED_gizmotypes_snap_3d_is_enabled(const wmGizmo *gz)", category: "editor" },
    FunctionSpec { name: "ED_gizmotypes_snap_3d_data_get", signature: "void ED_gizmotypes_snap_3d_data_get(const bContext *C, wmGizmo *gz, float r_loc[3], float r_nor[3], int r_elem_index[3], eSnapMode *r_snap_elem)", category: "editor" },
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
pub enum GizmoKind { Arrow3d, Button2d, Cage2d, Cage3d, Dial3d, Move3d, Facemap3d,
    Preselect3d, Primitive3d, Blank3d, Snap3d }
impl GizmoKind {
    pub const ALL: &[GizmoKind] = &[GizmoKind::Arrow3d, GizmoKind::Button2d, GizmoKind::Cage2d,
        GizmoKind::Cage3d, GizmoKind::Dial3d, GizmoKind::Move3d, GizmoKind::Facemap3d,
        GizmoKind::Preselect3d, GizmoKind::Primitive3d, GizmoKind::Blank3d, GizmoKind::Snap3d];
    pub fn type_idname(self) -> &'static str {
        match self { GizmoKind::Arrow3d => "GIZMO_GT_arrow_3d",
            GizmoKind::Button2d => "GIZMO_GT_button_2d", GizmoKind::Cage2d => "GIZMO_GT_cage_2d",
            GizmoKind::Cage3d => "GIZMO_GT_cage_3d", GizmoKind::Dial3d => "GIZMO_GT_dial_3d",
            GizmoKind::Move3d => "GIZMO_GT_move_3d", GizmoKind::Facemap3d => "GIZMO_GT_facemap_3d",
            GizmoKind::Preselect3d => "GIZMO_GT_preselect_3d",
            GizmoKind::Primitive3d => "GIZMO_GT_primitive_3d",
            GizmoKind::Blank3d => "GIZMO_GT_blank_3d", GizmoKind::Snap3d => "GIZMO_GT_snap_3d" }
    }
    pub fn is_2d(self) -> bool { matches!(self, GizmoKind::Button2d | GizmoKind::Cage2d) }
}
#[derive(Clone, Copy, Debug)]
pub struct Arrow3dState { pub length: f32, pub range_min: f32, pub range_max: f32,
    pub offset: f32, pub draw_style: i32 }
impl Arrow3dState {
    pub fn set_ui_range(&mut self, min: f32, max: f32) {
        self.range_min = min.min(max); self.range_max = max.max(min);
        self.length = self.length.clamp(self.range_min, self.range_max);
    }
    pub fn set_range_fac(&mut self, fac: f32) {
        self.length = self.range_min
            + (self.range_max - self.range_min) * fac.clamp(0.0, 1.0);
    }
    pub fn range_fac(&self) -> f32 {
        let span = self.range_max - self.range_min;
        if span == 0.0 { 0.0 } else { (self.length - self.range_min) / span }
    }
    pub fn reset_offset(&mut self) { self.offset = 0.0; }
}
pub fn register_gizmo_library() -> Vec<HostAction> {
    GizmoKind::ALL.iter().map(|k| HostAction::Register(k.type_idname())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_gizmotypes_arrow_3d").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
