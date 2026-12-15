
#![allow(dead_code)]
//! Snap-source editing mode: temporarily replaces the active mode to pick a snap base point.
//!
//! Self-contained Rust equivalent over local stand-in types: the mode's
//! configuration, value computation and per-element application are real;
//! Blender context, RNA, drawing and the snap/modal event machinery that
//! feed these values in the full editor are represented by plain inputs.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_mode_snapsource.cc";
pub const ORIGINAL_LINES: u32 = 279;
pub const STATUS: &str = "written-partial: gizmo/context restore and snap-point picking represented by state";

pub type Vec3 = [f32; 3];
/// Row-major 3x3 matrix: `m[row][col]`, applied as `m * v`.
pub type Mat3 = [[f32; 3]; 3];
pub const IDENTITY3: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];

pub const T_NO_CONSTRAINT: u32 = 1 << 2;
pub const T_NULL_ONE: u32 = 1 << 3;
pub const T_NO_PROJECT: u32 = 1 << 14;
pub const TD_SKIP: u32 = 1 << 7;

pub fn v_add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn v_sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn v_scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn v_dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn v_cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn v_len(a: Vec3) -> f32 { v_dot(a, a).sqrt() }
pub fn v_normalize(a: Vec3) -> Vec3 {
    let l = v_len(a);
    if l > 0.0 { v_scale(a, 1.0 / l) } else { [0.0; 3] }
}
pub fn v_lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 { v_add(a, v_scale(v_sub(b, a), t)) }
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn clampf(v: f32, lo: f32, hi: f32) -> f32 { if v < lo { lo } else if v > hi { hi } else { v } }

pub fn mat_vec(m: &Mat3, v: Vec3) -> Vec3 {
    [v_dot(m[0], v), v_dot(m[1], v), v_dot(m[2], v)]
}
pub fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut r = [[0.0f32; 3]; 3];
    for i in 0..3 { for j in 0..3 {
        r[i][j] = a[i][0]*b[0][j] + a[i][1]*b[1][j] + a[i][2]*b[2][j];
    } }
    r
}
pub fn mat_transpose(m: &Mat3) -> Mat3 {
    [[m[0][0],m[1][0],m[2][0]],[m[0][1],m[1][1],m[2][1]],[m[0][2],m[1][2],m[2][2]]]
}
pub fn mat_diag(s: Vec3) -> Mat3 { [[s[0],0.0,0.0],[0.0,s[1],0.0],[0.0,0.0,s[2]]] }
/// Column lengths of a matrix (the scale it carries, ignoring sign).
pub fn mat3_to_size(m: &Mat3) -> Vec3 {
    let mut s = [0.0f32; 3];
    for j in 0..3 { s[j] = (m[0][j]*m[0][j] + m[1][j]*m[1][j] + m[2][j]*m[2][j]).sqrt(); }
    s
}
pub fn axis_angle_to_mat3(axis: Vec3, angle: f32) -> Mat3 {
    axis_angle_sincos_to_mat3(axis, angle.sin(), angle.cos())
}
pub fn axis_angle_sincos_to_mat3(axis: Vec3, sin: f32, cos: f32) -> Mat3 {
    let a = v_normalize(axis);
    let (x, y, z) = (a[0], a[1], a[2]);
    let t = 1.0 - cos;
    [
        [t*x*x + cos,     t*x*y - sin*z,   t*x*z + sin*y],
        [t*x*y + sin*z,   t*y*y + cos,     t*y*z - sin*x],
        [t*x*z - sin*y,   t*y*z + sin*x,   t*z*z + cos],
    ]
}

/// Stand-in for one transformed element (upstream `TransData` subset).
#[derive(Clone, Debug)]
pub struct TransData {
    pub loc: Vec3,
    pub iloc: Vec3,
    pub center: Vec3,
    /// Proportional-editing / falloff weight in 0..=1.
    pub factor: f32,
    /// Initial scalar value (radius, tilt, crease, ...).
    pub ival: f32,
    pub val: f32,
    pub has_val: bool,
    pub skip: bool,
    pub protectflag: u16,
    pub mtx: Mat3,
    pub smtx: Mat3,
}
impl TransData {
    pub fn new(iloc: Vec3) -> Self {
        TransData { loc: iloc, iloc, center: iloc, factor: 1.0, ival: 0.0, val: 0.0,
                    has_val: false, skip: false, protectflag: 0,
                    mtx: IDENTITY3, smtx: IDENTITY3 }
    }
    pub fn with_val(mut self, ival: f32) -> Self {
        self.ival = ival; self.val = ival; self.has_val = true; self
    }
}

/// Mouse-input kinds (upstream `INPUT_*`, order preserved).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseInput {
    None, Vector, Spring, SpringFlip, SpringDelta, Angle, AngleSpring,
    Trackball, HorizontalRatio, HorizontalAbsolute, VerticalRatio,
    VerticalAbsolute, CustomRatio, CustomRatioFlip, Error, ErrorDash,
}

/// Static description of a transform mode (upstream `TransModeInfo` +
/// the fields its init function installs).
#[derive(Clone, Copy, Debug)]
pub struct ModeConfig {
    pub mode: i32,
    pub flags: u32,
    pub mouse_input: MouseInput,
    pub idx_max: usize,
    pub increment: f32,
    pub increment_precision: f32,
    pub has_transform_matrix_fn: bool,
    pub has_handle_event_fn: bool,
    pub has_snap_fns: bool,
}

/// Modal state feeding a mode: raw values, modal offset, optional typed
/// numeric input, and increment snapping.
#[derive(Clone, Copy, Debug, Default)]
pub struct TransState {
    pub values: [f32; 4],
    pub modal_offset: [f32; 4],
    pub num_input: Option<[f32; 4]>,
    pub snap_increment_active: bool,
    pub increment: f32,
}
impl TransState {
    pub fn scalar(v: f32) -> Self {
        let mut s = TransState::default();
        s.values[0] = v;
        s
    }
    /// values + modal offset, snapped to the increment when active,
    /// then overridden by typed numeric input when present.
    pub fn final_values(&self) -> [f32; 4] {
        let mut out = [0.0f32; 4];
        for i in 0..4 {
            let mut v = self.values[i] + self.modal_offset[i];
            if self.snap_increment_active && self.increment != 0.0 {
                v = (v / self.increment).round() * self.increment;
            }
            out[i] = v;
        }
        if let Some(num) = self.num_input { out = num; }
        out
    }
    pub fn final_scalar(&self) -> f32 { self.final_values()[0] }
    pub fn has_num_input(&self) -> bool { self.num_input.is_some() }
}

pub fn header_scalar(label: &str, value: f32, proptext: &str) -> String {
    if proptext.is_empty() {
        format!("{}: {:.4}", label, value)
    } else {
        format!("{}: {:.4} {}", label, value, proptext)
    }
}
pub fn header_degrees(label: &str, radians: f32, proptext: &str) -> String {
    let deg = radians.to_degrees();
    if proptext.is_empty() {
        format!("{}: {:.2}\u{00b0}", label, deg)
    } else {
        format!("{}: {:.2}\u{00b0} {}", label, deg, proptext)
    }
}

#[cfg(test)]
pub(crate) fn assert_close(a: f32, b: f32) {
    assert!((a - b).abs() < 1e-5, "{} != {}", a, b);
}
#[cfg(test)]
pub(crate) fn assert_vec_close(a: Vec3, b: Vec3) {
    for i in 0..3 { assert_close(a[i], b[i]); }
}

pub const TFM_INIT: i32 = -1;
pub const TFM_DUMMY: i32 = 0;
pub const TFM_TRANSLATION: i32 = 1;
// Snap mode bits (DNA scene snap flags, subset used here).
pub const SCE_SNAP_TO_INCREMENT: u32 = 1 << 0;
pub const SCE_SNAP_TO_EDGE_PERPENDICULAR: u32 = 1 << 8;
pub const SCE_SNAP_INDIVIDUAL_PROJECT: u32 = 1 << 10;
pub const SCE_SNAP_INDIVIDUAL_NEAREST: u32 = 1 << 11;
pub const SCE_SNAP_TO_GEOM: u32 = 0x3f8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransStateKind { Running, Confirm, Cancel }

/// Saved state of the interrupted mode, restored on exit.
#[derive(Clone, Debug)]
pub struct SnapSourceSession {
    pub prev_mode: i32,
    pub snap_mode_confirm: u32,
    pub snap_mode_active: u32,
    pub snap_source: Vec3,
    pub state: TransStateKind,
}
impl SnapSourceSession {
    /// Entering: dummy/init modes first become translation; individual
    /// projection and perpendicular-edge snapping are disabled while
    /// picking; pure increment snapping is swapped for geometry snap.
    pub fn enter(current_mode: i32, snap_mode: u32) -> Self {
        let prev_mode = if current_mode == TFM_INIT || current_mode == TFM_DUMMY {
            TFM_TRANSLATION
        } else { current_mode };
        let mut confirm = snap_mode;
        let mut active = snap_mode & !(SCE_SNAP_TO_EDGE_PERPENDICULAR
            | SCE_SNAP_INDIVIDUAL_PROJECT | SCE_SNAP_INDIVIDUAL_NEAREST);
        if active & !SCE_SNAP_TO_INCREMENT == 0 {
            active &= !SCE_SNAP_TO_INCREMENT;
            active |= SCE_SNAP_TO_GEOM & !SCE_SNAP_TO_EDGE_PERPENDICULAR;
            if confirm & SCE_SNAP_TO_EDGE_PERPENDICULAR == 0 {
                confirm = active;
            }
        }
        SnapSourceSession { prev_mode, snap_mode_confirm: confirm,
            snap_mode_active: active, snap_source: [0.0; 3],
            state: TransStateKind::Running }
    }
    pub fn pick(&mut self, point: Vec3) { self.snap_source = point; }
    /// Confirm key release returns to running the previous mode;
    /// cancel restores it without keeping the picked point applied.
    pub fn handle_event(&mut self, confirm_pressed: bool, cancel: bool) -> TransStateKind {
        if cancel {
            self.state = TransStateKind::Cancel;
        } else if confirm_pressed {
            self.state = TransStateKind::Confirm;
        } else if self.state == TransStateKind::Confirm {
            self.state = TransStateKind::Running;
        }
        self.state
    }
    /// Snap source in object-local space: inverse matrix, minus the
    /// current translation delta.
    pub fn snap_source_local(&self, inv_mat: &Mat3, delta: Vec3) -> Vec3 {
        v_sub(mat_vec(inv_mat, self.snap_source), delta)
    }
}
pub fn init_snap_source() -> ModeConfig {
    ModeConfig { mode: TFM_DUMMY, flags: 0,
        mouse_input: MouseInput::Vector, idx_max: 2,
        increment: 1.0, increment_precision: 0.1,
        has_transform_matrix_fn: false, has_handle_event_fn: true, has_snap_fns: true }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enter_from_dummy_becomes_translation() {
        let s = SnapSourceSession::enter(TFM_DUMMY, SCE_SNAP_TO_INCREMENT);
        assert_eq!(s.prev_mode, TFM_TRANSLATION);
        assert_eq!(s.snap_mode_active & SCE_SNAP_TO_INCREMENT, 0);
        assert_ne!(s.snap_mode_active & SCE_SNAP_TO_GEOM, 0);
    }
    #[test]
    fn pick_and_local_conversion() {
        let mut s = SnapSourceSession::enter(3, 0);
        s.pick([2.0, 0.0, 0.0]);
        assert_vec_close(s.snap_source_local(&IDENTITY3, [0.5,0.0,0.0]), [1.5,0.0,0.0]);
        assert_eq!(s.handle_event(true, false), TransStateKind::Confirm);
        assert_eq!(s.handle_event(false, false), TransStateKind::Running);
        assert_eq!(s.handle_event(false, true), TransStateKind::Cancel);
    }
}
