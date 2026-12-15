
#![allow(dead_code)]
//! Transform mode registry declarations: mode info table and shared helpers.
//!
//! Self-contained Rust equivalent over local stand-in types: the mode's
//! configuration, value computation and per-element application are real;
//! Blender context, RNA, drawing and the snap/modal event machinery that
//! feed these values in the full editor are represented by plain inputs.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_mode.hh";
pub const ORIGINAL_LINES: u32 = 248;
pub const STATUS: &str = "written-partial: callback bodies live in their own mode files";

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

/// eTfmMode values (ED_transform.hh), order and numbering preserved.
pub mod tfm {
    pub const INIT: i32 = -1;
    pub const DUMMY: i32 = 0;
    pub const TRANSLATION: i32 = 1;
    pub const ROTATION: i32 = 2;
    pub const RESIZE: i32 = 3;
    pub const SKIN_RESIZE: i32 = 4;
    pub const TOSPHERE: i32 = 5;
    pub const SHEAR: i32 = 6;
    pub const BEND: i32 = 7;
    pub const SHRINKFATTEN: i32 = 8;
    pub const TILT: i32 = 9;
    pub const TRACKBALL: i32 = 10;
    pub const PUSHPULL: i32 = 11;
    pub const EDGE_CREASE: i32 = 12;
    pub const VERT_CREASE: i32 = 13;
    pub const MIRROR: i32 = 14;
    pub const BONESIZE: i32 = 15;
    pub const BONE_ENVELOPE: i32 = 16;
    pub const CURVE_SHRINKFATTEN: i32 = 17;
    pub const MASK_SHRINKFATTEN: i32 = 18;
    pub const BONE_ROLL: i32 = 19;
    pub const TIME_TRANSLATE: i32 = 20;
    pub const TIME_SLIDE: i32 = 21;
    pub const TIME_SCALE: i32 = 22;
    pub const TIME_EXTEND: i32 = 23;
    pub const DEPRECATED: i32 = 27;
    pub const BWEIGHT: i32 = 28;
    pub const ALIGN: i32 = 29;
    pub const EDGE_SLIDE: i32 = 30;
    pub const VERT_SLIDE: i32 = 31;
    pub const SEQ_SLIDE: i32 = 32;
    pub const BONE_ENVELOPE_DIST: i32 = 33;
    pub const NORMAL_ROTATION: i32 = 34;
    pub const GPENCIL_OPACITY: i32 = 35;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RedrawFlag { Nothing, Hard, Soft }

/// Callback presence table for one mode (upstream `TransModeInfo`).
#[derive(Clone, Copy, Debug)]
pub struct TransModeInfo {
    pub name: &'static str,
    pub mode: i32,
    pub flags: u32,
    pub has_transform_matrix_fn: bool,
    pub has_handle_event_fn: bool,
    pub has_snap_distance_fn: bool,
    pub has_snap_apply_fn: bool,
    pub has_draw_fn: bool,
    pub has_status_fn: bool,
}
const fn info(name: &'static str, mode: i32, flags: u32,
              matrix: bool, event: bool, snap: bool, draw: bool, status: bool)
              -> TransModeInfo {
    TransModeInfo { name, mode, flags, has_transform_matrix_fn: matrix,
        has_handle_event_fn: event, has_snap_distance_fn: snap,
        has_snap_apply_fn: snap, has_draw_fn: draw, has_status_fn: status }
}
/// Every extern mode declared in the header, with its init flags.
pub const TRANS_MODES: &[TransModeInfo] = &[
    info("align", tfm::ALIGN, T_NO_CONSTRAINT, false, false, false, false, false),
    info("bboneresize", tfm::BONESIZE, 0, false, false, false, false, false),
    info("bend", tfm::BEND, T_NO_CONSTRAINT, false, true, false, false, false),
    info("boneenvelope", tfm::BONE_ENVELOPE, T_NO_CONSTRAINT | T_NO_PROJECT, false, false, false, false, false),
    info("boneroll", tfm::BONE_ROLL, T_NO_CONSTRAINT | T_NO_PROJECT, false, false, false, false, false),
    info("curveshrinkfatten", tfm::CURVE_SHRINKFATTEN, T_NO_CONSTRAINT, false, false, false, false, false),
    info("edgecrease", tfm::EDGE_CREASE, T_NO_CONSTRAINT | T_NO_PROJECT, false, false, false, false, false),
    info("vertcrease", tfm::VERT_CREASE, T_NO_CONSTRAINT | T_NO_PROJECT, false, false, false, false, false),
    info("bevelweight", tfm::BWEIGHT, T_NO_CONSTRAINT | T_NO_PROJECT, false, false, false, false, false),
    info("rotatenormal", tfm::NORMAL_ROTATION, 0, false, false, false, false, false),
    info("seqslide", tfm::SEQ_SLIDE, 0, false, true, true, false, true),
    info("edgeslide", tfm::EDGE_SLIDE, T_NO_CONSTRAINT, true, true, true, true, true),
    info("gpopacity", tfm::GPENCIL_OPACITY, T_NO_CONSTRAINT, false, false, false, false, false),
    info("maskshrinkfatten", tfm::MASK_SHRINKFATTEN, T_NO_CONSTRAINT, false, false, false, false, false),
    info("mirror", tfm::MIRROR, T_NULL_ONE, false, false, false, false, false),
    info("pushpull", tfm::PUSHPULL, 0, false, false, false, false, false),
    info("resize", tfm::RESIZE, T_NULL_ONE, true, false, true, false, false),
    info("rotate", tfm::ROTATION, 0, true, false, true, false, false),
    info("shear", tfm::SHEAR, T_NO_CONSTRAINT, false, true, false, false, true),
    info("shrinkfatten", tfm::SHRINKFATTEN, T_NO_CONSTRAINT, false, true, false, false, false),
    info("skinresize", tfm::SKIN_RESIZE, 0, false, false, false, false, false),
    info("snapsource", tfm::DUMMY, 0, false, true, true, false, false),
    info("tilt", tfm::TILT, T_NO_CONSTRAINT | T_NO_PROJECT, false, false, false, false, false),
    info("timescale", tfm::TIME_SCALE, T_NULL_ONE, true, false, true, false, false),
    info("timeslide", tfm::TIME_SLIDE, T_NULL_ONE, false, false, false, false, false),
    info("timetranslate", tfm::TIME_TRANSLATE, T_NO_CONSTRAINT, false, false, true, false, false),
    info("tosphere", tfm::TOSPHERE, T_NO_CONSTRAINT, false, false, false, false, false),
    info("trackball", tfm::TRACKBALL, T_NO_CONSTRAINT, true, false, false, false, false),
    info("translate", tfm::TRANSLATION, 0, true, false, true, false, false),
    info("vertslide", tfm::VERT_SLIDE, T_NO_CONSTRAINT, true, true, true, true, false),
];
pub fn mode_info_by_name(name: &str) -> Option<&'static TransModeInfo> {
    TRANS_MODES.iter().find(|m| m.name == name)
}
/// Generic slide vertex shared by edge/vertex slide data builders.
#[derive(Clone, Copy, Debug)]
pub struct TransDataGenericSlideVert {
    pub vert_index: usize,
    pub co_orig_3d: Vec3,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_covers_declared_modes() {
        assert_eq!(TRANS_MODES.len(), 30);
        assert_eq!(mode_info_by_name("tilt").unwrap().mode, 9);
        assert_eq!(mode_info_by_name("translate").unwrap().mode, 1);
        assert!(mode_info_by_name("nope").is_none());
        assert_eq!(tfm::GPENCIL_OPACITY, 35);
    }
}
