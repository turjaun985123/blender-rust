//! Rust equivalent of Blender `transform_gizmo.hh`: shared declarations for
//! the 3D transform gizmo (matrix preparation, message subscription, modal
//! model-from-constraint/mode hooks) over stand-in types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_gizmo.hh";
pub const ORIGINAL_LINES: u32 = 74;
pub const STATUS: &str = "written-partial: wmMsgBus delivery and RegionView3D internals are stand-ins";

pub const GIZMO_AXIS_LINE_WIDTH: f32 = 2.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TfmMode {
    #[default]
    None,
    Translate,
    Rotate,
    Resize,
    Trackball,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Constraint {
    pub apply: bool,
    pub axis: [bool; 3],
    pub plane: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct TransformBounds {
    pub center: [f32; 3],
    pub axis: [[f32; 3]; 3],
    pub min: [f32; 3],
    pub max: [f32; 3],
}
impl Default for TransformBounds {
    fn default() -> Self {
        Self {
            center: [0.0; 3],
            axis: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            min: [0.0; 3],
            max: [0.0; 3],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GizmoModel {
    pub translate: [bool; 3],
    pub rotate: [bool; 3],
    pub scale: [bool; 3],
    pub trackball: bool,
    pub hidden: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TransInfo {
    pub mode: TfmMode,
    pub constraint: Constraint,
    /// `T_NO_GIZMO`: shortcut-triggered operators keep the gizmo hidden.
    pub no_gizmo: bool,
    pub model: GizmoModel,
    saved_model: Option<GizmoModel>,
}

fn model_for(mode: TfmMode, con: Constraint) -> GizmoModel {
    let mut m = GizmoModel::default();
    let axes = if con.apply && con.axis.iter().any(|a| *a) {
        if con.plane {
            [!con.axis[0], !con.axis[1], !con.axis[2]]
        } else {
            con.axis
        }
    } else {
        [true; 3]
    };
    match mode {
        TfmMode::Translate => m.translate = axes,
        TfmMode::Rotate => m.rotate = axes,
        TfmMode::Resize => m.scale = axes,
        TfmMode::Trackball => {
            m.rotate = axes;
            m.trackball = true;
        }
        TfmMode::None => {
            m.translate = axes;
            m.rotate = axes;
            m.scale = axes;
        }
    }
    m
}

/// Gizmo basis matrix from bounds, column-major 4x4.
pub fn gizmo_prepare_mat(bounds: &TransformBounds) -> [[f32; 4]; 4] {
    let mut m = [[0.0f32; 4]; 4];
    for col in 0..3 {
        for row in 0..3 {
            m[col][row] = bounds.axis[col][row];
        }
    }
    m[3] = [bounds.center[0], bounds.center[1], bounds.center[2], 1.0];
    m
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GizmoSubscription {
    PivotPoint,
    TransformOrientation,
    ToolSettings,
    SpaceData,
}
pub fn gizmo_xform_message_subscribe() -> &'static [GizmoSubscription] {
    &[
        GizmoSubscription::PivotPoint,
        GizmoSubscription::TransformOrientation,
        GizmoSubscription::ToolSettings,
        GizmoSubscription::SpaceData,
    ]
}

pub fn transform_gizmo_3d_model_from_constraint_and_mode_init(t: &mut TransInfo, via_gizmo_drag: bool) {
    t.saved_model = Some(t.model);
    t.no_gizmo = !via_gizmo_drag;
    if t.no_gizmo {
        t.model.hidden = true;
    }
}
pub fn transform_gizmo_3d_model_from_constraint_and_mode_set(t: &mut TransInfo) {
    if t.no_gizmo {
        t.model.hidden = true;
        return;
    }
    t.model = model_for(t.mode, t.constraint);
}
pub fn transform_gizmo_3d_model_from_constraint_and_mode_restore(t: &mut TransInfo) {
    if let Some(saved) = t.saved_model.take() {
        t.model = saved;
    }
    t.no_gizmo = false;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prepare_mat_places_center_and_axes() {
        let b = TransformBounds { center: [1.0, 2.0, 3.0], ..Default::default() };
        let m = gizmo_prepare_mat(&b);
        assert_eq!(m[3], [1.0, 2.0, 3.0, 1.0]);
        assert_eq!(m[0], [1.0, 0.0, 0.0, 0.0]);
    }
    #[test]
    fn shortcut_hides_and_restore_brings_back() {
        let mut t = TransInfo { mode: TfmMode::Translate, ..Default::default() };
        t.model.translate = [true; 3];
        transform_gizmo_3d_model_from_constraint_and_mode_init(&mut t, false);
        transform_gizmo_3d_model_from_constraint_and_mode_set(&mut t);
        assert!(t.model.hidden);
        transform_gizmo_3d_model_from_constraint_and_mode_restore(&mut t);
        assert!(!t.model.hidden);
        assert_eq!(t.model.translate, [true; 3]);
    }
    #[test]
    fn plane_constraint_shows_other_axes() {
        let mut t = TransInfo {
            mode: TfmMode::Translate,
            constraint: Constraint { apply: true, axis: [false, false, true], plane: true },
            ..Default::default()
        };
        transform_gizmo_3d_model_from_constraint_and_mode_set(&mut t);
        assert_eq!(t.model.translate, [true, true, false]);
    }
}
