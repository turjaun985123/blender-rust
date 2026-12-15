//! Snap 3D gizmo: invisible gizmo that owns a view3d snap-cursor state,
//! keeps it active while drawn, and is selectable exactly when the snap
//! cursor currently has a target. Mirrors `snap3d_gizmo.cc`; snap-cursor
//! internals in ED_view3d are recorded as actions / stand-in data.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/gizmo_library/gizmo_types/snap3d_gizmo.cc";
pub const ORIGINAL_LINES: u32 = 379;
pub const STATUS: &str =
    "written-partial: ED_view3d snap-cursor update/draw internals and RNA enum items borrowed from ToolSettings recorded as actions";

/// `SCE_SNAP_TO_NONE`: no snap target under the cursor.
pub const SNAP_TO_NONE: i32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus {
    RunningModal,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SnapAction {
    /// `ED_view3d_cursor_snap_context_ensure(scene)`.
    EnsureSnapContext,
    /// `ED_view3d_cursor_snap_state_create`.
    CreateSnapState,
    /// `ED_view3d_cursor_snap_state_free`.
    FreeSnapState,
    /// `ED_view3d_cursor_snap_state_active_set`.
    SetActiveSnapState,
    /// `ED_view3d_cursor_snap_data_update(state, C, region, mval)`.
    UpdateSnapData { mval: [i32; 2] },
    /// `ED_view3d_cursor_snap_state_prevpoint_set`.
    SetPrevPoint([f32; 3]),
    AppendGizmoType(&'static str),
}

/// Stand-in for `V3DSnapCursorState` fields this file touches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnapCursorState {
    pub flag: i32,
    pub draw_point: bool,
    pub draw_plane: bool,
    pub prevpoint: Option<[f32; 3]>,
    /// Poll callback installed (`snap_cursor_poll` with self as data).
    pub poll_installed: bool,
}

impl Default for SnapCursorState {
    fn default() -> Self {
        Self {
            flag: 0,
            draw_point: false,
            draw_plane: false,
            prevpoint: None,
            poll_installed: false,
        }
    }
}

/// Stand-in for the global `V3DSnapCursorData`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnapCursorData {
    pub is_enabled: bool,
    pub loc: [f32; 3],
    pub nor: [f32; 3],
    /// Face / edge / vert indices snapped to.
    pub elem_index: [i32; 3],
    pub type_source: i32,
    pub type_target: i32,
}

impl Default for SnapCursorData {
    fn default() -> Self {
        Self {
            is_enabled: false,
            loc: [0.0; 3],
            nor: [0.0; 3],
            elem_index: [0; 3],
            type_source: SNAP_TO_NONE,
            type_target: SNAP_TO_NONE,
        }
    }
}

/// `SnapGizmo3D`: live state plus the stored copy kept across frees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnapGizmo3d {
    pub snap_state: Option<SnapCursorState>,
    pub snap_state_stored: SnapCursorState,
    /// `WM_GIZMO_NO_TOOLTIP`, set by setup.
    pub no_tooltip: bool,
    pub hidden: bool,
    pub highlight: bool,
    pub draw_value: bool,
}

impl Default for SnapGizmo3d {
    fn default() -> Self {
        Self {
            snap_state: None,
            snap_state_stored: SnapCursorState::default(),
            no_tooltip: false,
            hidden: false,
            highlight: false,
            draw_value: false,
        }
    }
}

impl SnapGizmo3d {
    /// `snap_gizmo_setup`.
    pub fn setup(&mut self) -> Vec<SnapAction> {
        self.no_tooltip = true;
        let mut state = SnapCursorState::default();
        state.draw_point = true;
        state.draw_plane = false;
        state.poll_installed = true;
        self.snap_state = Some(state);
        self.snap_state_stored = state;
        vec![SnapAction::CreateSnapState]
    }

    /// `ED_gizmotypes_snap_3d_flag_set`.
    pub fn flag_set(&mut self, flag: i32) {
        if let Some(state) = &mut self.snap_state {
            state.flag |= flag;
        }
    }

    /// `snap_cursor_free`: stash a copy, then free the live state.
    pub fn cursor_free(&mut self) -> Vec<SnapAction> {
        if let Some(state) = self.snap_state.take() {
            self.snap_state_stored = state;
            return vec![SnapAction::FreeSnapState];
        }
        Vec::new()
    }

    /// `snap_cursor_poll`: keep the cursor alive only while highlighted
    /// or showing its value, visible, and still in the region's gizmo map.
    pub fn cursor_poll(&mut self, group_in_region_map: bool) -> (bool, Vec<SnapAction>) {
        if !self.highlight && !self.draw_value {
            return (false, Vec::new());
        }
        if self.hidden {
            let actions = self.cursor_free();
            return (false, actions);
        }
        if !group_in_region_map {
            let actions = self.cursor_free();
            return (false, actions);
        }
        (true, Vec::new())
    }

    /// `snap_gizmo_draw`: recreate state if freed, mark it active. The
    /// gizmo itself draws nothing; the snap cursor draws via its state.
    pub fn draw(&mut self) -> Vec<SnapAction> {
        let mut actions = Vec::new();
        if self.snap_state.is_none() {
            self.snap_state = Some(SnapCursorState::default());
            actions.push(SnapAction::CreateSnapState);
        }
        actions.push(SnapAction::SetActiveSnapState);
        actions
    }

    /// `snap_gizmo_test_select`: refresh snap data at the event mouse
    /// position (region-relative), selectable iff a target was found.
    pub fn test_select(
        &self,
        event_xy: Option<[i32; 2]>,
        region_min: [i32; 2],
        mval: [i32; 2],
        data: &SnapCursorData,
    ) -> (i32, Vec<SnapAction>) {
        let mval_copy = match event_xy {
            Some(xy) => [xy[0] - region_min[0], xy[1] - region_min[1]],
            None => mval,
        };
        let actions = vec![SnapAction::UpdateSnapData { mval: mval_copy }];
        let part = if data.type_target != SNAP_TO_NONE { 0 } else { -1 };
        (part, actions)
    }

    /// Modal and invoke both just stay modal; the operator bound to the
    /// gizmo does the real work.
    pub fn modal(&self) -> OperatorStatus {
        OperatorStatus::RunningModal
    }
    pub fn invoke(&self) -> OperatorStatus {
        OperatorStatus::RunningModal
    }

    /// `snap_gizmo_free`.
    pub fn free(&mut self) -> Vec<SnapAction> {
        self.cursor_free()
    }
}

/// `ED_gizmotypes_snap_3d_context_ensure`.
pub fn context_ensure() -> Vec<SnapAction> {
    vec![SnapAction::EnsureSnapContext]
}

/// `ED_gizmotypes_snap_3d_is_enabled`.
pub fn is_enabled(data: &SnapCursorData) -> bool {
    data.is_enabled
}

/// Result of `ED_gizmotypes_snap_3d_data_get`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnapDataOut {
    pub loc: [f32; 3],
    pub nor: [f32; 3],
    pub elem_index: [i32; 3],
}

/// Optionally refresh from the current event, then copy the data out.
/// (Upstream leaves `r_snap_elem` unassigned; mirrored by its absence.)
pub fn data_get(
    event_xy: Option<[i32; 2]>,
    region_min: [i32; 2],
    data: &SnapCursorData,
) -> (SnapDataOut, Vec<SnapAction>) {
    let mut actions = Vec::new();
    if let Some(xy) = event_xy {
        actions.push(SnapAction::UpdateSnapData {
            mval: [xy[0] - region_min[0], xy[1] - region_min[1]],
        });
    }
    (
        SnapDataOut {
            loc: data.loc,
            nor: data.nor,
            elem_index: data.elem_index,
        },
        actions,
    )
}

// RNA accessors. prev_point goes through the gizmo's own state when the
// RNA pointer resolves to one, else the active state; the rest read and
// write the global snap data directly.
pub fn rna_prevpoint_get(state: &SnapCursorState) -> Option<[f32; 3]> {
    state.prevpoint
}
pub fn rna_prevpoint_set(state: &mut SnapCursorState, values: [f32; 3]) -> Vec<SnapAction> {
    state.prevpoint = Some(values);
    vec![SnapAction::SetPrevPoint(values)]
}
pub fn rna_location_get(data: &SnapCursorData) -> [f32; 3] {
    data.loc
}
pub fn rna_location_set(data: &mut SnapCursorData, values: [f32; 3]) {
    data.loc = values;
}
pub fn rna_normal_get(data: &SnapCursorData) -> [f32; 3] {
    data.nor
}
pub fn rna_snap_elem_index_get(data: &SnapCursorData) -> [i32; 3] {
    data.elem_index
}
pub fn rna_snap_source_type_get(data: &SnapCursorData) -> i32 {
    data.type_source
}
pub fn rna_snap_source_type_set(data: &mut SnapCursorData, value: i32) {
    data.type_source = value;
}

/// RNA property table of `GIZMO_GT_snap_3d`. `snap_source_type` items are
/// borrowed from ToolSettings `snap_elements` upstream.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RnaProp {
    pub name: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub kind: &'static str,
    pub array_len: usize,
    pub writable: bool,
}

pub const RNA_PROPS: &[RnaProp] = &[
    RnaProp {
        name: "prev_point",
        label: "Previous Point",
        description: "Point that defines the location of the perpendicular snap",
        kind: "float_array",
        array_len: 3,
        writable: true,
    },
    RnaProp {
        name: "location",
        label: "Location",
        description: "Snap Point Location",
        kind: "float_array_translation",
        array_len: 3,
        writable: true,
    },
    RnaProp {
        name: "normal",
        label: "Normal",
        description: "Snap Point Normal",
        kind: "float_array_xyz_length",
        array_len: 3,
        writable: false,
    },
    RnaProp {
        name: "snap_elem_index",
        label: "Snap Element",
        description: "Array index of face, edge and vert snapped",
        kind: "int_array_xyz",
        array_len: 3,
        writable: false,
    },
    RnaProp {
        name: "snap_source_type",
        label: "Snap Source Type",
        description: "Snap Source type (influences drawing)",
        kind: "enum_from_toolsettings_snap_elements",
        array_len: 1,
        writable: true,
    },
];

pub const GIZMO_TYPE_IDNAME: &str = "GIZMO_GT_snap_3d";
pub const CALLBACKS: &[&str] = &["setup", "draw", "test_select", "modal", "invoke", "free"];

pub fn ed_gizmotypes_snap_3d() -> Vec<SnapAction> {
    vec![SnapAction::AppendGizmoType(GIZMO_TYPE_IDNAME)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_and_free_stash_state() {
        let mut gz = SnapGizmo3d::default();
        gz.setup();
        assert!(gz.no_tooltip);
        let state = gz.snap_state.unwrap();
        assert!(state.draw_point && !state.draw_plane && state.poll_installed);
        gz.flag_set(0b101);
        assert_eq!(gz.free(), vec![SnapAction::FreeSnapState]);
        assert!(gz.snap_state.is_none());
        assert_eq!(gz.snap_state_stored.flag, 0b101);
        assert!(gz.free().is_empty());
    }

    #[test]
    fn poll_rules() {
        let mut gz = SnapGizmo3d::default();
        gz.setup();
        assert_eq!(gz.cursor_poll(true).0, false); // not highlighted
        gz.highlight = true;
        assert_eq!(gz.cursor_poll(true).0, true);
        gz.hidden = true;
        let (keep, actions) = gz.cursor_poll(true);
        assert!(!keep);
        assert_eq!(actions, vec![SnapAction::FreeSnapState]);
    }

    #[test]
    fn test_select_needs_target() {
        let gz = SnapGizmo3d::default();
        let mut data = SnapCursorData::default();
        let (part, actions) = gz.test_select(Some([110, 60]), [10, 10], [0, 0], &data);
        assert_eq!(part, -1);
        assert_eq!(actions, vec![SnapAction::UpdateSnapData { mval: [100, 50] }]);
        data.type_target = 3;
        assert_eq!(gz.test_select(None, [0, 0], [5, 5], &data).0, 0);
    }

    #[test]
    fn draw_recreates_and_activates() {
        let mut gz = SnapGizmo3d::default();
        assert_eq!(
            gz.draw(),
            vec![SnapAction::CreateSnapState, SnapAction::SetActiveSnapState]
        );
        assert_eq!(gz.draw(), vec![SnapAction::SetActiveSnapState]);
        assert_eq!(gz.modal(), OperatorStatus::RunningModal);
        assert_eq!(gz.invoke(), OperatorStatus::RunningModal);
    }

    #[test]
    fn rna_accessors() {
        let mut data = SnapCursorData::default();
        rna_location_set(&mut data, [1.0, 2.0, 3.0]);
        assert_eq!(rna_location_get(&data), [1.0, 2.0, 3.0]);
        rna_snap_source_type_set(&mut data, 7);
        assert_eq!(rna_snap_source_type_get(&data), 7);
        assert!(!is_enabled(&data));
        let (out, actions) = data_get(Some([3, 4]), [1, 1], &data);
        assert_eq!(out.loc, [1.0, 2.0, 3.0]);
        assert_eq!(actions.len(), 1);
    }
}
