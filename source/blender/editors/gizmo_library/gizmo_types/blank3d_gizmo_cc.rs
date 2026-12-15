//! Blank 3D gizmo: fallback gizmo type that catches events without
//! drawing anything or ever being selectable. Mirrors `blank3d_gizmo.cc`:
//! draw is a no-op, invoke enters modal state, test-select always misses.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/gizmo_library/gizmo_types/blank3d_gizmo.cc";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus {
    RunningModal,
    Cancelled,
    Finished,
}

/// Side effects the host window manager must perform, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GizmoAction {
    /// `WM_gizmotype_append(GIZMO_GT_blank_3d)`.
    AppendGizmoType(&'static str),
}

/// Callback table; unset slots are callbacks the original leaves null.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GizmoTypeDef {
    pub idname: &'static str,
    pub has_draw: bool,
    pub has_invoke: bool,
    pub has_test_select: bool,
    pub has_draw_select: bool,
    pub has_modal: bool,
    pub has_setup: bool,
    pub has_exit: bool,
    /// `sizeof(wmGizmo)`: no extra per-instance data.
    pub struct_size_is_base_gizmo: bool,
}

pub const GIZMO_GT_BLANK_3D: GizmoTypeDef = GizmoTypeDef {
    idname: "GIZMO_GT_blank_3d",
    has_draw: true,
    has_invoke: true,
    has_test_select: true,
    has_draw_select: false,
    has_modal: false,
    has_setup: false,
    has_exit: false,
    struct_size_is_base_gizmo: true,
};

/// Per-instance state: exactly a plain gizmo, no blank-specific fields.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlankGizmo3d {
    pub modal_active: bool,
}

impl BlankGizmo3d {
    pub fn new() -> Self {
        Self::default()
    }

    /// `gizmo_blank_draw`: emits no draw commands, ever.
    pub fn draw(&self) -> Vec<GizmoAction> {
        Vec::new()
    }

    /// `gizmo_blank_invoke`: swallows the event and stays modal, which is
    /// what makes this type useful as an event-catching fallback.
    pub fn invoke(&mut self) -> OperatorStatus {
        self.modal_active = true;
        OperatorStatus::RunningModal
    }

    /// `gizmo_blank_test_select`: returns 0 (no part) for any mouse pos.
    pub fn test_select(&self, _mval: [i32; 2]) -> i32 {
        0
    }

    pub fn highlight_part(&self) -> Option<i32> {
        None
    }
}

/// `ED_gizmotypes_blank_3d`: register the type.
pub fn ed_gizmotypes_blank_3d() -> Vec<GizmoAction> {
    vec![GizmoAction::AppendGizmoType(GIZMO_GT_BLANK_3D.idname)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draw_emits_nothing_and_never_selectable() {
        let gz = BlankGizmo3d::new();
        assert!(gz.draw().is_empty());
        for mval in [[0, 0], [100, 200], [-5, -5]] {
            assert_eq!(gz.test_select(mval), 0);
        }
        assert_eq!(gz.highlight_part(), None);
    }

    #[test]
    fn invoke_enters_modal() {
        let mut gz = BlankGizmo3d::new();
        assert_eq!(gz.invoke(), OperatorStatus::RunningModal);
        assert!(gz.modal_active);
    }

    #[test]
    fn registration() {
        assert_eq!(
            ed_gizmotypes_blank_3d(),
            vec![GizmoAction::AppendGizmoType("GIZMO_GT_blank_3d")]
        );
        assert!(GIZMO_GT_BLANK_3D.struct_size_is_base_gizmo);
        assert!(!GIZMO_GT_BLANK_3D.has_modal);
    }
}
