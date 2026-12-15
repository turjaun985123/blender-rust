
#![allow(dead_code)]
//! Exact 90-degree rotation detection and matrix construction.
//!
//! Self-contained Rust equivalent over local stand-in types: the mode's
//! configuration, value computation and per-element application are real;
//! Blender context, RNA, drawing and the snap/modal event machinery that
//! feed these values in the full editor are represented by plain inputs.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_mode_rotate_quadrants.cc";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written";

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

pub const SIN_LUT: [f32; 4] = [0.0, 1.0, 0.0, -1.0];
pub const COS_LUT: [f32; 4] = [1.0, 0.0, -1.0, 0.0];

fn is_int(x: f64) -> bool { x.is_finite() && x.fract() == 0.0 }

/// Quadrant index 0..3 when `degrees` is an exact multiple of 90.
pub fn quadrant_from_degrees(degrees: f64) -> Option<i32> {
    if !is_int(degrees) { return None; }
    let deg = degrees as i64;
    if deg % 90 != 0 { return None; }
    Some(((deg / 90).rem_euclid(4)) as i32)
}
/// From typed numeric input, only when it was entered as an integer
/// number of degrees (no unit conversion applied).
pub fn quadrant_from_numinput(is_int_input: bool, value_no_units: f64) -> Option<i32> {
    if !is_int_input { return None; }
    quadrant_from_degrees(value_no_units)
}
/// From an increment-snapped radian angle: recover the integer step
/// count and degree increment. Zero angle is quadrant 0; zero or
/// non-integer-degree increments give None.
pub fn quadrant_from_radians(angle: f32, snap_increment: f32) -> Option<i32> {
    if angle == 0.0 { return quadrant_from_degrees(0.0); }
    if snap_increment == 0.0 { return None; }
    let increment_deg = (snap_increment as f64).to_degrees().round();
    if !is_int(increment_deg) || increment_deg == 0.0 { return None; }
    let steps = (angle / snap_increment).round() as i64;
    quadrant_from_degrees((steps * increment_deg as i64) as f64)
}
#[derive(Clone, Copy, Debug, Default)]
pub struct QuadrantQuery {
    pub large_rotation_limited: bool,
    pub has_num_input: bool,
    pub num_is_int_input: bool,
    pub num_value_no_units: f64,
    pub snap_active: bool,
    pub geometry_snap_valid: bool,
    pub values_final_angle: f32,
    pub snap_increment: f32,
}
/// Priority: large-rotation limiting voids detection; numeric input
/// wins; otherwise increment snap (not geometry snap) is consulted.
pub fn transform_angle_to_quadrant(q: &QuadrantQuery) -> Option<i32> {
    if q.large_rotation_limited { return None; }
    if q.has_num_input {
        return quadrant_from_numinput(q.num_is_int_input, q.num_value_no_units);
    }
    if q.snap_active && !q.geometry_snap_valid {
        return quadrant_from_radians(q.values_final_angle, q.snap_increment);
    }
    None
}
/// Rotation matrix using exact sin/cos for a quadrant when given.
pub fn axis_angle_to_mat3_with_quadrant(axis: Vec3, angle: f32,
                                        quadrant: Option<i32>) -> Mat3 {
    match quadrant {
        Some(q) if (0..4).contains(&q) => {
            axis_angle_sincos_to_mat3(axis, SIN_LUT[q as usize], COS_LUT[q as usize])
        }
        _ => axis_angle_to_mat3(axis, angle),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn degree_detection() {
        assert_eq!(quadrant_from_degrees(0.0), Some(0));
        assert_eq!(quadrant_from_degrees(90.0), Some(1));
        assert_eq!(quadrant_from_degrees(-90.0), Some(3));
        assert_eq!(quadrant_from_degrees(450.0), Some(1));
        assert_eq!(quadrant_from_degrees(45.0), None);
        assert_eq!(quadrant_from_degrees(90.5), None);
    }
    #[test]
    fn exact_quarter_turn_matrix() {
        let m = axis_angle_to_mat3_with_quadrant([0.0,0.0,1.0], 1.234, Some(1));
        assert_vec_close(mat_vec(&m, [1.0,0.0,0.0]), [0.0,1.0,0.0]);
        let m = axis_angle_to_mat3_with_quadrant([0.0,0.0,1.0], 0.0, Some(2));
        assert_vec_close(mat_vec(&m, [1.0,2.0,0.0]), [-1.0,-2.0,0.0]);
    }
    #[test]
    fn query_priority() {
        let mut q = QuadrantQuery::default();
        q.has_num_input = true;
        q.num_is_int_input = true;
        q.num_value_no_units = 180.0;
        assert_eq!(transform_angle_to_quadrant(&q), Some(2));
        q.large_rotation_limited = true;
        assert_eq!(transform_angle_to_quadrant(&q), None);
        assert_eq!(quadrant_from_radians(std::f32::consts::FRAC_PI_2,
                                         std::f32::consts::FRAC_PI_4), Some(1));
    }
}
