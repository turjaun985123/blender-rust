//! Transform editor interface: transform modes, operator/keymap and
//! gizmo-group registration tables, transform-orientation management,
//! operator property flags, orientation/pivot calculation, gizmo
//! bounds statistics, incremental snap constants, and sequencer
//! drag-drop snapping. Matrix/pivot/bounds math is real; operator and
//! gizmo execution are recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_transform.hh";
pub const ORIGINAL_LINES: u32 = 235;
pub const STATUS: &str = "written-partial: operator/gizmo execution recorded as actions";

pub const SNAP_INCREMENTAL_ANGLE: f32 = 0.087_266_46; // 5 degrees in radians
pub const SNAP_INCREMENTAL_SNAP_STEP: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum TfmMode {
    Init = -1, Dummy = 0, Translation, Rotation, Resize, SkinResize,
    ToSphere, Shear, Bend, ShrinkFatten, Tilt, Trackball, PushPull,
    EdgeCrease, VertCrease, Mirror, BoneSize, BoneEnvelope,
    CurveShrinkFatten, MaskShrinkFatten, BoneRoll, TimeTranslate,
    TimeSlide, TimeScale, TimeExtend, Deprecated = 27, BWeight, Align,
    EdgeSlide, VertSlide, SeqSlide, BoneEnvelopeDist, NormalRotation,
    GpencilOpacity,
}
impl TfmMode {
    pub fn is_time_mode(self) -> bool {
        matches!(self, Self::TimeTranslate | Self::TimeSlide
            | Self::TimeScale | Self::TimeExtend)
    }
    pub fn uses_numeric_input(self) -> bool {
        !matches!(self, Self::Init | Self::Dummy | Self::Trackball | Self::Deprecated)
    }
}

pub const TRANSFORM_OPERATORS: &[&str] = &[
    "TRANSFORM_OT_translate", "TRANSFORM_OT_rotate", "TRANSFORM_OT_resize",
    "TRANSFORM_OT_tosphere", "TRANSFORM_OT_shear", "TRANSFORM_OT_bend",
    "TRANSFORM_OT_shrink_fatten", "TRANSFORM_OT_tilt", "TRANSFORM_OT_trackball",
    "TRANSFORM_OT_push_pull", "TRANSFORM_OT_edge_crease",
    "TRANSFORM_OT_vertex_crease", "TRANSFORM_OT_mirror",
    "TRANSFORM_OT_bone_size", "TRANSFORM_OT_bone_envelope",
    "TRANSFORM_OT_curve_shrink_fatten", "TRANSFORM_OT_mask_shrink_fatten",
    "TRANSFORM_OT_bone_roll", "TRANSFORM_OT_transform",
    "TRANSFORM_OT_edge_slide", "TRANSFORM_OT_vert_slide",
    "TRANSFORM_OT_seq_slide", "TRANSFORM_OT_bone_envelope_distance",
    "TRANSFORM_OT_normal_rotation", "TRANSFORM_OT_gpencil_opacity",
    "TRANSFORM_OT_create_orientation", "TRANSFORM_OT_delete_orientation",
    "TRANSFORM_OT_select_orientation", "TRANSFORM_OT_snap_selected_to_cursor",
    "TRANSFORM_OT_snap_selected_to_grid", "TRANSFORM_OT_snap_cursor_to_selected",
    "TRANSFORM_OT_snap_cursor_to_grid", "TRANSFORM_OT_snap_cursor_to_center",
    "TRANSFORM_OT_snap_cursor_to_active", "TRANSFORM_OT_align",
    "TRANSFORM_OT_apply", "TRANSFORM_OT_mouse_translate",
];
pub const TRANSFORM_KEYMAPS: &[&str] = &["Transform", "Transform Modal Map"];
pub const TRANSFORM_GIZMO_GROUPS: &[&str] = &[
    "VIEW3D_GGT_xform_gizmo", "VIEW3D_GGT_xform_gizmo_context",
    "VIEW3D_GGT_xform_cage", "VIEW3D_GGT_xform_shear",
    "VIEW3D_GGT_xform_extrude",
];
pub const GIZMO2D_CALLBACK_SETS: &[&str] = &[
    "gizmo2d_xform", "gizmo2d_xform_no_cage", "gizmo2d_resize", "gizmo2d_rotate",
];

#[derive(Clone, Debug, PartialEq)]
pub enum TransformAction {
    RegisterOperator(&'static str),
    RegisterKeymap(&'static str),
    RegisterGizmoGroup(&'static str),
    SetGizmo2dCallbacks(&'static str),
    DrawSequencerSnap { point: [f32; 2] },
    ReportError(String),
}
pub fn transform_operatortypes() -> Vec<TransformAction> {
    TRANSFORM_OPERATORS.iter().map(|id| TransformAction::RegisterOperator(id)).collect()
}
pub fn keymap_transform() -> Vec<TransformAction> {
    TRANSFORM_KEYMAPS.iter().map(|id| TransformAction::RegisterKeymap(id)).collect()
}
pub fn gizmo_groups_register() -> Vec<TransformAction> {
    TRANSFORM_GIZMO_GROUPS.iter().map(|id| TransformAction::RegisterGizmoGroup(id))
        .chain(GIZMO2D_CALLBACK_SETS.iter().map(|id| TransformAction::SetGizmo2dCallbacks(id)))
        .collect()
}

/// Operator property flags (P_*).
pub mod prop_flag {
    pub const MIRROR: i32 = 1 << 0;
    pub const MIRROR_DUMMY: i32 = MIRROR | (1 << 1);
    pub const PROPORTIONAL: i32 = 1 << 2;
    pub const ORIENT_AXIS: i32 = 1 << 3;
    pub const ORIENT_AXIS_ORTHO: i32 = 1 << 4;
    pub const ORIENT_MATRIX: i32 = 1 << 5;
    pub const SNAP: i32 = 1 << 6;
    pub const GEO_SNAP: i32 = SNAP | (1 << 7);
    pub const ALIGN_SNAP: i32 = GEO_SNAP | (1 << 8);
    pub const CONSTRAINT: i32 = 1 << 9;
    pub const OPTIONS: i32 = 1 << 10;
    pub const CORRECT_UV: i32 = 1 << 11;
    pub const NO_DEFAULTS: i32 = 1 << 12;
    pub const NO_TEXSPACE: i32 = 1 << 13;
    pub const CENTER: i32 = 1 << 14;
    pub const GPENCIL_EDIT: i32 = 1 << 15;
    pub const CURSOR_EDIT: i32 = 1 << 16;
    pub const VIEW2D_EDGE_PAN: i32 = 1 << 17;
    pub const POST_TRANSFORM: i32 = 1 << 18;
    pub const TRANSLATE_ORIGIN: i32 = 1 << 19;
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TransformProperties {
    pub mirror: bool,
    pub proportional: bool,
    pub orient_axis: bool,
    pub snap: bool,
    pub constraint: bool,
    pub correct_uv: bool,
    pub center: bool,
    pub post_transform: bool,
}
pub fn properties_register(flags: i32) -> TransformProperties {
    TransformProperties {
        mirror: flags & prop_flag::MIRROR != 0,
        proportional: flags & prop_flag::PROPORTIONAL != 0,
        orient_axis: flags & prop_flag::ORIENT_AXIS != 0,
        snap: flags & prop_flag::SNAP != 0,
        constraint: flags & prop_flag::CONSTRAINT != 0,
        correct_uv: flags & prop_flag::CORRECT_UV != 0,
        center: flags & prop_flag::CENTER != 0,
        post_transform: flags & prop_flag::POST_TRANSFORM != 0,
    }
}

pub type Mat3 = [[f32; 3]; 3];
pub const MAT3_IDENTITY: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

#[derive(Clone, Debug, PartialEq)]
pub struct TransformOrientation {
    pub name: String,
    pub matrix: Mat3,
    pub use_view: bool,
    pub builtin: bool,
}

#[derive(Clone, Debug)]
pub struct OrientationSet {
    pub orientations: Vec<TransformOrientation>,
    pub active_index: i32, // -1 = none / global fallback
}
impl Default for OrientationSet {
    fn default() -> Self {
        let builtin = |name: &str| TransformOrientation {
            name: name.into(), matrix: MAT3_IDENTITY, use_view: false, builtin: true };
        Self { orientations: vec![builtin("Global"), builtin("Local"), builtin("Normal"),
            builtin("Gimbal"), builtin("View"), builtin("Cursor"), builtin("Parent")],
            active_index: 0 }
    }
}
impl OrientationSet {
    pub fn count(&self) -> usize { self.orientations.len() }
    pub fn create(&mut self, name: &str, matrix: Mat3, use_view: bool,
                  activate: bool, overwrite: bool) -> Result<usize, String> {
        if name.is_empty() { return Err("Orientation name is empty".into()); }
        if let Some(pos) = self.orientations.iter().position(|o| o.name == name) {
            if self.orientations[pos].builtin {
                return Err(format!("Cannot overwrite built-in orientation {name}"));
            }
            if !overwrite {
                return Err(format!("Orientation {name} already exists"));
            }
            self.orientations[pos].matrix = matrix;
            self.orientations[pos].use_view = use_view;
            if activate { self.active_index = pos as i32; }
            return Ok(pos);
        }
        self.orientations.push(TransformOrientation {
            name: name.into(), matrix, use_view, builtin: false });
        let pos = self.orientations.len() - 1;
        if activate { self.active_index = pos as i32; }
        Ok(pos)
    }
    pub fn remove_index(&mut self, index: usize) -> bool {
        if index >= self.orientations.len() || self.orientations[index].builtin {
            return false;
        }
        self.orientations.remove(index);
        if self.active_index as usize >= self.orientations.len() {
            self.active_index = 0;
        }
        true
    }
    pub fn remove_named(&mut self, name: &str) -> bool {
        match self.orientations.iter().position(|o| o.name == name) {
            Some(pos) => self.remove_index(pos),
            None => false,
        }
    }
    pub fn select(&mut self, name: &str) -> bool {
        match self.orientations.iter().position(|o| o.name == name) {
            Some(pos) => { self.active_index = pos as i32; true }
            None => false,
        }
    }
    pub fn clear(&mut self) {
        self.orientations.retain(|o| o.builtin);
        self.active_index = 0;
    }
    pub fn active_matrix(&self) -> Mat3 {
        self.orientations.get(self.active_index.max(0) as usize)
            .map(|o| o.matrix).unwrap_or(MAT3_IDENTITY)
    }
}

/// Orientation matrix for a type index, falling back to the active
/// object's matrix for Local/Parent and identity otherwise.
pub fn calc_orientation_from_type(set: &OrientationSet, object_matrix: Option<Mat3>) -> Mat3 {
    let name = set.orientations.get(set.active_index.max(0) as usize)
        .map(|o| o.name.as_str()).unwrap_or("Global");
    match name {
        "Local" | "Parent" => object_matrix.unwrap_or(MAT3_IDENTITY),
        "Global" => MAT3_IDENTITY,
        _ => set.active_matrix(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PivotPoint {
    BoundingBoxCenter, Cursor, IndividualOrigins, MedianPoint, ActiveElement,
}

/// Pivot position from selected points / cursor / active element.
pub fn calc_pivot_pos(pivot: PivotPoint, points: &[[f32; 3]],
                      cursor: [f32; 3], active: Option<[f32; 3]>) -> Option<[f32; 3]> {
    match pivot {
        PivotPoint::Cursor => Some(cursor),
        PivotPoint::ActiveElement => active.or_else(|| calc_pivot_pos(
            PivotPoint::MedianPoint, points, cursor, None)),
        PivotPoint::MedianPoint | PivotPoint::IndividualOrigins => {
            if points.is_empty() { return None; }
            let mut sum = [0.0f32; 3];
            for p in points { for i in 0..3 { sum[i] += p[i]; } }
            let n = points.len() as f32;
            Some([sum[0] / n, sum[1] / n, sum[2] / n])
        }
        PivotPoint::BoundingBoxCenter => {
            if points.is_empty() { return None; }
            let (mut lo, mut hi) = (points[0], points[0]);
            for p in points {
                for i in 0..3 { lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]); }
            }
            Some([(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0])
        }
    }
}

/// Transform centre in 3D plus its 2D projection (caller supplies the
/// projection of the centre); false when there is nothing selected.
pub fn calculate_transform_center(points: &[[f32; 3]], center_mode: PivotPoint,
                                  cursor: [f32; 3], project: impl Fn([f32; 3]) -> [f32; 2])
                                  -> Option<([f32; 3], [f32; 2])> {
    let center = calc_pivot_pos(center_mode, points, cursor, None)?;
    Some((center, project(center)))
}

#[derive(Clone, Copy, Debug)]
pub struct TransformBounds {
    pub center: [f32; 3],
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub axis: Mat3,
    pub axis_min: [f32; 3],
    pub axis_max: [f32; 3],
    pub use_matrix_space: bool,
    pub matrix_space: [[f32; 4]; 4],
}
#[derive(Clone, Copy, Debug, Default)]
pub struct TransformCalcParams {
    pub use_only_center: bool,
    pub use_local_axis: bool,
    pub orientation_index: u16,
}

/// Gizmo statistics: bounds of `points`, optionally in axis space.
/// Returns the number of points used (0 = nothing to show).
pub fn calc_gizmo_stats(points: &[[f32; 3]], params: &TransformCalcParams,
                        axis: Mat3) -> Option<(usize, TransformBounds)> {
    if points.is_empty() { return None; }
    let center = calc_pivot_pos(PivotPoint::BoundingBoxCenter, points, [0.0; 3], None)?;
    let (mut lo, mut hi) = (points[0], points[0]);
    let (mut alo, mut ahi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
    for p in points {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]);
            // Project onto axis rows for axis-space extents.
            let d = (p[0] - center[0]) * axis[i][0]
                + (p[1] - center[1]) * axis[i][1]
                + (p[2] - center[2]) * axis[i][2];
            alo[i] = alo[i].min(d); ahi[i] = ahi[i].max(d);
        }
    }
    let bounds = TransformBounds {
        center: if params.use_only_center { center } else { center },
        min: lo, max: hi, axis, axis_min: alo, axis_max: ahi,
        use_matrix_space: params.use_local_axis,
        matrix_space: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0], [center[0], center[1], center[2], 1.0]],
    };
    Some((points.len(), bounds))
}

/// Sequencer drag-drop snap: nearest strip edge / playhead within
/// `threshold` frames of the dragged edge on the same channel.
pub fn snap_sequencer_calc_drag_drop(edges: &[f32], playhead: f32, drag_frame: f32,
                                     threshold: f32) -> Option<(i32, [f32; 2])> {
    let mut best: Option<f32> = None;
    for &candidate in edges.iter().chain(std::iter::once(&playhead)) {
        let dist = (candidate - drag_frame).abs();
        if dist <= threshold
            && best.map(|b| dist < (b - drag_frame).abs()).unwrap_or(true) {
            best = Some(candidate);
        }
    }
    best.map(|snap| ((snap - drag_frame).round() as i32, [snap, 0.0]))
}
pub fn snap_sequencer_draw_drag_drop(point: [f32; 2]) -> TransformAction {
    TransformAction::DrawSequencerSnap { point }
}

/// Incremental snapping helpers (angle / translation steps).
pub fn snap_incremental_angle(angle_rad: f32) -> f32 {
    (angle_rad / SNAP_INCREMENTAL_ANGLE).round() * SNAP_INCREMENTAL_ANGLE
}
pub fn snap_incremental_value(value: f32) -> f32 {
    (value / SNAP_INCREMENTAL_SNAP_STEP).round() * SNAP_INCREMENTAL_SNAP_STEP
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orientations_lifecycle() {
        let mut set = OrientationSet::default();
        assert_eq!(set.count(), 7);
        let idx = set.create("Face", MAT3_IDENTITY, false, true, false).unwrap();
        assert_eq!(set.active_index, idx as i32);
        assert!(set.create("Face", MAT3_IDENTITY, false, false, false).is_err());
        assert!(set.create("Global", MAT3_IDENTITY, false, false, true).is_err());
        assert!(set.remove_named("Face"));
        assert!(!set.remove_named("Global"));
    }
    #[test]
    fn pivot_and_snap() {
        let pts = [[0.0, 0.0, 0.0], [2.0, 4.0, 6.0]];
        assert_eq!(calc_pivot_pos(PivotPoint::BoundingBoxCenter, &pts, [9.0; 3], None),
            Some([1.0, 2.0, 3.0]));
        assert_eq!(snap_sequencer_calc_drag_drop(&[10.0, 20.0], 15.0, 19.0, 2.0),
            Some((1, [20.0, 0.0])));
        assert!((snap_incremental_angle(0.1) - SNAP_INCREMENTAL_ANGLE).abs() < 1e-6);
    }
}
