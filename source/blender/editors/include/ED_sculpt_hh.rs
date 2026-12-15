//! Sculpt-mode editor interface: mode enter/exit, active-element
//! picking result, shape-key guard, operator/keymap registration
//! tables, modal transform lifecycle, sculpt undo geometry snapshots,
//! face-set id allocation, and active-color initialisation.
//! Depsgraph/mesh mutation is recorded as actions; id allocation,
//! guards and lifecycle state transitions are real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_sculpt.hh";
pub const ORIGINAL_LINES: u32 = 130;
pub const STATUS: &str = "written-partial: depsgraph/mesh sculpt execution recorded as actions";

#[derive(Clone, Debug, PartialEq)]
pub enum SculptAction {
    EnterMode { object: u64, force_dyntopo: bool },
    ExitMode { object: u64 },
    ReportError(String),
    RegisterOperator(&'static str),
    RegisterKeymap(&'static str),
    InitModalTransform { object: u64, undo_name: String },
    UpdateModalTransform { object: u64 },
    CancelModalTransform { object: u64 },
    EndTransform { object: u64 },
    UndoGeometryBegin { object: u64, name: String },
    UndoGeometryEnd { object: u64 },
    MultiresPushBegin { name: String },
    MultiresPushEnd { name: String },
    InitActiveColor { object: u64, fill: [f32; 4] },
    StoreMeshFromEval { object: u64 },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveElementIndices { pub vert: i32, pub face: i32 }
impl ActiveElementIndices {
    pub const NONE: Self = Self { vert: -1, face: -1 };
    pub fn has_vert(&self) -> bool { self.vert >= 0 }
    pub fn has_face(&self) -> bool { self.face >= 0 }
}

/// Nearest candidate within `radius` (squared distances supplied by
/// the caller's raycast stand-in); -1 when nothing is close enough.
pub fn get_active_element_indices(vert_dists_sq: &[f32], face_dists_sq: &[f32],
                                  radius: f32) -> ActiveElementIndices {
    let nearest = |dists: &[f32]| -> i32 {
        let mut best = -1i32;
        let mut best_d = radius * radius;
        for (i, &d) in dists.iter().enumerate() {
            if d >= 0.0 && d < best_d { best_d = d; best = i as i32; }
        }
        best
    };
    ActiveElementIndices { vert: nearest(vert_dists_sq), face: nearest(face_dists_sq) }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SculptObjectState {
    pub object: u64,
    pub is_mesh: bool,
    pub has_shape_keys: bool,
    pub shape_key_locked: bool,
    pub in_sculpt_mode: bool,
    pub dyntopo: bool,
    pub has_active_color: bool,
}

/// Sculpting with shape keys is only allowed on the basis key unless
/// the key is locked for editing; returns the report message on refusal.
pub fn shape_key_check(state: &SculptObjectState, active_key_is_basis: bool) -> Result<(), String> {
    if state.has_shape_keys && !active_key_is_basis && !state.shape_key_locked {
        return Err("Sculpting is only possible on the basis shape key".to_string());
    }
    Ok(())
}

pub fn object_sculpt_mode_enter(state: &mut SculptObjectState, force_dyntopo: bool,
                                active_key_is_basis: bool) -> Vec<SculptAction> {
    if !state.is_mesh {
        return vec![SculptAction::ReportError("Sculpt mode requires a mesh object".into())];
    }
    if let Err(msg) = shape_key_check(state, active_key_is_basis) {
        return vec![SculptAction::ReportError(msg)];
    }
    state.in_sculpt_mode = true;
    if force_dyntopo { state.dyntopo = true; }
    vec![SculptAction::EnterMode { object: state.object, force_dyntopo }]
}

pub fn object_sculpt_mode_exit(state: &mut SculptObjectState) -> Vec<SculptAction> {
    if !state.in_sculpt_mode { return Vec::new(); }
    state.in_sculpt_mode = false;
    vec![SculptAction::ExitMode { object: state.object }]
}

pub const SCULPT_OPERATORS: &[&str] = &[
    "SCULPT_OT_brush_stroke", "SCULPT_OT_set_pivot_position",
    "SCULPT_OT_expand", "SCULPT_OT_face_set_change_visibility",
    "SCULPT_OT_face_sets_create", "SCULPT_OT_mask_flood_fill",
    "SCULPT_OT_mask_box_gesture", "SCULPT_OT_mask_lasso_gesture",
    "SCULPT_OT_mask_line_gesture", "SCULPT_OT_mask_polyline_gesture",
    "SCULPT_OT_hide_show", "SCULPT_OT_dyntopo_toggle",
    "SCULPT_OT_symmetrize", "SCULPT_OT_trim_box_gesture",
    "SCULPT_OT_trim_lasso_gesture", "SCULPT_OT_trim_line_gesture",
    "SCULPT_OT_project_line_gesture", "SCULPT_OT_face_set_box_gesture",
    "SCULPT_OT_face_set_lasso_gesture", "SCULPT_OT_face_set_line_gesture",
    "SCULPT_OT_face_set_polyline_gesture", "SCULPT_OT_cloth_filter",
    "SCULPT_OT_color_filter", "SCULPT_OT_mesh_filter",
    "SCULPT_OT_dirty_mask", "SCULPT_OT_mask_by_color",
    "SCULPT_OT_mask_by_cavity", "SCULPT_OT_randomize_face_sets",
    "SCULPT_OT_face_set_from_visible", "SCULPT_OT_face_set_from_masked",
    "SCULPT_OT_face_set_from_merged", "SCULPT_OT_face_set_from_loose_parts",
    "SCULPT_OT_face_set_from_materials", "SCULPT_OT_face_set_from_normals",
    "SCULPT_OT_face_set_from_uv_seams", "SCULPT_OT_face_set_from_crease",
    "SCULPT_OT_face_set_from_bevel_weight", "SCULPT_OT_face_set_from_face_sets",
    "SCULPT_OT_face_set_edit", "SCULPT_OT_set_face_set",
];
pub fn operatortypes_sculpt() -> Vec<SculptAction> {
    SCULPT_OPERATORS.iter().map(|id| SculptAction::RegisterOperator(id)).collect()
}
pub fn keymap_sculpt() -> Vec<SculptAction> {
    vec![SculptAction::RegisterKeymap("Sculpt")]
}

/// Modal transform (grab/rotate/scale of the sculpt pivot) lifecycle.
#[derive(Clone, Debug, Default)]
pub struct ModalTransform {
    pub active: bool,
    pub object: u64,
    pub start_mval: [f32; 2],
    pub undo_name: String,
}
impl ModalTransform {
    pub fn init(&mut self, object: u64, mval: [f32; 2], undo_name: &str) -> SculptAction {
        *self = Self { active: true, object, start_mval: mval, undo_name: undo_name.into() };
        SculptAction::InitModalTransform { object, undo_name: undo_name.into() }
    }
    pub fn update(&self) -> Option<SculptAction> {
        self.active.then_some(SculptAction::UpdateModalTransform { object: self.object })
    }
    pub fn cancel(&mut self) -> Option<SculptAction> {
        let was = self.active; self.active = false;
        was.then_some(SculptAction::CancelModalTransform { object: self.object })
    }
    pub fn end(&mut self) -> Option<SculptAction> {
        let was = self.active; self.active = false;
        was.then_some(SculptAction::EndTransform { object: self.object })
    }
}

pub mod undo {
    use super::SculptAction;
    pub const TYPE_NAME: &str = "Sculpt";
    #[derive(Clone, Debug, Default)]
    pub struct Step { pub name: String, pub geometry_bytes: usize, pub multires_bytes: usize }
    impl Step {
        pub fn memory_size(&self) -> usize { self.geometry_bytes + self.multires_bytes }
    }
    pub fn geometry_begin(object: u64, name: &str) -> SculptAction {
        SculptAction::UndoGeometryBegin { object, name: name.into() }
    }
    pub fn geometry_end(object: u64) -> SculptAction {
        SculptAction::UndoGeometryEnd { object }
    }
    pub fn push_multires_mesh_begin(name: &str) -> SculptAction {
        SculptAction::MultiresPushBegin { name: name.into() }
    }
    pub fn push_multires_mesh_end(name: &str) -> SculptAction {
        SculptAction::MultiresPushEnd { name: name.into() }
    }
    pub fn step_memory_size_get(step: &Step) -> usize { step.memory_size() }
}

pub mod face_set {
    /// Smallest positive id not present in `ids` (0 means "none").
    pub fn find_next_available_id(ids: &[i32]) -> i32 {
        let mut candidate = 1;
        loop {
            if !ids.contains(&candidate) { return candidate; }
            candidate += 1;
        }
    }
    /// Assign `new_id` to every face still marked none (0); count changed.
    pub fn initialize_none_to_id(ids: &mut [i32], new_id: i32) -> usize {
        let mut changed = 0;
        for id in ids.iter_mut() {
            if *id == 0 { *id = new_id; changed += 1; }
        }
        changed
    }
    /// Active face-set under the cursor: id of the nearest face, or
    /// the next available id when the cursor hits no face.
    pub fn active_update_and_get(ids: &[i32], nearest_face: Option<usize>) -> i32 {
        match nearest_face.and_then(|f| ids.get(f)) {
            Some(&id) if id != 0 => id,
            _ => find_next_available_id(ids),
        }
    }
}

pub fn object_active_color_init(state: &mut SculptObjectState, fill: [f32; 4]) -> Option<SculptAction> {
    if !state.is_mesh { return None; }
    let clamped = fill.map(|c| c.clamp(0.0, 1.0));
    state.has_active_color = true;
    Some(SculptAction::InitActiveColor { object: state.object, fill: clamped })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn face_set_ids() {
        assert_eq!(face_set::find_next_available_id(&[1, 2, 4]), 3);
        let mut ids = [0, 2, 0];
        assert_eq!(face_set::initialize_none_to_id(&mut ids, 5), 2);
        assert_eq!(ids, [5, 2, 5]);
    }
    #[test]
    fn enter_guards() {
        let mut s = SculptObjectState { object: 7, is_mesh: true,
            has_shape_keys: true, ..Default::default() };
        assert!(matches!(object_sculpt_mode_enter(&mut s, false, false)[0],
            SculptAction::ReportError(_)));
        assert!(!s.in_sculpt_mode);
        object_sculpt_mode_enter(&mut s, true, true);
        assert!(s.in_sculpt_mode && s.dyntopo);
    }
    #[test]
    fn active_pick_radius() {
        let idx = get_active_element_indices(&[9.0, 0.25], &[4.0], 1.0);
        assert_eq!(idx, ActiveElementIndices { vert: 1, face: -1 });
    }
}
