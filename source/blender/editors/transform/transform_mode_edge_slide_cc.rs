
#![allow(dead_code)]
//! Edge slide: slides an edge loop along its adjacent faces.
//!
//! Self-contained Rust equivalent over local stand-in types: the mode's
//! configuration, value computation and per-element application are real;
//! Blender context, RNA, drawing and the snap/modal event machinery that
//! feed these values in the full editor are represented by plain inputs.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_mode_edge_slide.cc";
pub const ORIGINAL_LINES: u32 = 997;
pub const STATUS: &str = "written-partial: screen-space mouse projection, drawing and snap apply omitted";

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

pub const TFM_EDGE_SLIDE: i32 = 30;
pub fn init_edge_slide() -> ModeConfig {
    ModeConfig { mode: TFM_EDGE_SLIDE, flags: T_NO_CONSTRAINT,
        mouse_input: MouseInput::CustomRatioFlip, idx_max: 0,
        increment: 0.1, increment_precision: 0.1,
        has_transform_matrix_fn: true, has_handle_event_fn: true, has_snap_fns: true }
}
/// One sliding vertex: original position and the two side direction
/// vectors toward the neighboring loops (dir_side[0] is the positive
/// slide direction, dir_side[1] the negative).
#[derive(Clone, Copy, Debug)]
pub struct EdgeSlideVert {
    pub co_orig: Vec3,
    pub dir_side: [Vec3; 2],
    pub edge_len: f32,
}
impl EdgeSlideVert {
    pub fn new(co_orig: Vec3, dir_side: [Vec3; 2]) -> Self {
        let edge_len = v_len(v_sub(dir_side[0], dir_side[1]));
        EdgeSlideVert { co_orig, dir_side, edge_len }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct EdgeSlideParams {
    pub perc: f32,
    pub use_even: bool,
    pub flipped: bool,
    pub use_clamp: bool,
    pub curr_side_unclamp: usize,
}
impl Default for EdgeSlideParams {
    fn default() -> Self {
        EdgeSlideParams { perc: 0.0, use_even: false, flipped: false,
                          use_clamp: true, curr_side_unclamp: 0 }
    }
}
/// Interpolate through the original point: t in 0..1 maps
/// a -> orig (t<0.5) -> b, matching piecewise line interpolation.
pub fn interp_line_3(co_a: Vec3, co_mid: Vec3, co_b: Vec3, t: f32) -> Vec3 {
    if t < 0.5 {
        v_lerp(co_a, co_mid, t * 2.0)
    } else {
        v_lerp(co_mid, co_b, (t - 0.5) * 2.0)
    }
}
/// Per-vertex slide. `curr_length_fac` is the even-mode target length
/// derived from the active vertex.
pub fn edge_slide_apply_elem(sv: &EdgeSlideVert, fac: f32, curr_length_fac: f32,
                             params: &EdgeSlideParams) -> Vec3 {
    if !params.use_even {
        if params.use_clamp {
            let side = if fac < 0.0 { 1 } else { 0 };
            v_add(sv.co_orig, v_scale(sv.dir_side[side], fac.abs()))
        } else {
            let mut side = params.curr_side_unclamp;
            if v_len(sv.dir_side[side]) == 0.0 { side = 1 - side; }
            let sign = if (side == 1) == (fac < 0.0) { 1.0 } else { -1.0 };
            v_add(sv.co_orig, v_scale(sv.dir_side[side], sign * fac.abs()))
        }
    } else if sv.edge_len > f32::EPSILON {
        let fac_final = curr_length_fac.min(sv.edge_len) / sv.edge_len;
        let co_a = v_add(sv.co_orig, sv.dir_side[0]);
        let co_b = v_add(sv.co_orig, sv.dir_side[1]);
        if params.flipped {
            interp_line_3(co_b, sv.co_orig, co_a, fac_final)
        } else {
            interp_line_3(co_a, sv.co_orig, co_b, fac_final)
        }
    } else {
        sv.co_orig
    }
}
/// Whole-loop slide; perc is clamped to -1..=1 when clamped and not
/// typed. Returns the header text.
pub fn apply_edge_slide(state: &TransState, verts: &[EdgeSlideVert],
                        active_index: usize, params: &mut EdgeSlideParams,
                        out: &mut [Vec3]) -> String {
    let mut perc = state.final_scalar();
    if params.use_clamp && !state.has_num_input() {
        perc = clampf(perc, -1.0, 1.0);
    }
    params.perc = perc;
    let curr_length_fac = if params.use_even {
        let active = verts.get(active_index);
        match active {
            Some(sv) => sv.edge_len
                * (((if params.flipped { perc } else { -perc }) + 1.0) / 2.0),
            None => 0.0,
        }
    } else {
        if params.use_clamp {
            params.curr_side_unclamp = if perc < 0.0 { 1 } else { 0 };
        }
        0.0
    };
    for (sv, o) in verts.iter().zip(out.iter_mut()) {
        *o = edge_slide_apply_elem(sv, perc, curr_length_fac, params);
    }
    format!("Edge Slide: {:.4}", perc)
}
/// Snap: convert a snapped point back to a slide factor. `t_mid` is
/// the original point's factor along the a-b line.
pub fn edge_slide_snap_perc(snap_point: Vec3, sv: &EdgeSlideVert, side: usize,
                            params: &EdgeSlideParams) -> f32 {
    let dest = v_add(sv.co_orig, sv.dir_side[side]);
    let seg = v_sub(dest, sv.co_orig);
    let denom = v_dot(seg, seg);
    let mut perc = if denom == 0.0 { 0.0 }
                   else { v_dot(v_sub(snap_point, sv.co_orig), seg) / denom };
    if !params.use_even {
        if side == 1 { perc = -perc; }
    } else {
        let co_a = v_add(sv.co_orig, sv.dir_side[0]);
        let co_b = v_add(sv.co_orig, sv.dir_side[1]);
        let ab = v_sub(co_b, co_a);
        let ab_denom = v_dot(ab, ab);
        let t_mid = if ab_denom == 0.0 { 0.5 }
                    else { v_dot(v_sub(sv.co_orig, co_a), ab) / ab_denom };
        perc = if side == 0 { (1.0 - perc) * t_mid }
               else { perc * (1.0 - t_mid) + t_mid };
        if params.flipped { perc = 1.0 - perc; }
        perc = 2.0 * perc - 1.0;
        if !params.flipped { perc = -perc; }
    }
    perc
}
#[cfg(test)]
mod tests {
    use super::*;
    fn vert() -> EdgeSlideVert {
        EdgeSlideVert::new([0.0,0.0,0.0], [[1.0,0.0,0.0], [-2.0,0.0,0.0]])
    }
    #[test]
    fn clamped_slide_both_sides() {
        let verts = vec![vert()];
        let mut out = vec![[0.0;3]];
        let mut p = EdgeSlideParams::default();
        apply_edge_slide(&TransState::scalar(0.5), &verts, 0, &mut p, &mut out);
        assert_vec_close(out[0], [0.5,0.0,0.0]);
        apply_edge_slide(&TransState::scalar(-0.5), &verts, 0, &mut p, &mut out);
        assert_vec_close(out[0], [-1.0,0.0,0.0]);
        apply_edge_slide(&TransState::scalar(5.0), &verts, 0, &mut p, &mut out);
        assert_vec_close(out[0], [1.0,0.0,0.0]);
    }
    #[test]
    fn even_mode_uses_edge_length() {
        let verts = vec![vert()];
        let mut out = vec![[0.0;3]];
        let mut p = EdgeSlideParams { use_even: true, ..Default::default() };
        apply_edge_slide(&TransState::scalar(0.0), &verts, 0, &mut p, &mut out);
        // Half of the 3-unit span from co_a=(1,0,0) through orig toward co_b.
        assert_vec_close(out[0], [0.0,0.0,0.0]);
    }
    #[test]
    fn snap_perc_roundtrip() {
        let sv = vert();
        let p = EdgeSlideParams::default();
        assert_close(edge_slide_snap_perc([0.5,0.0,0.0], &sv, 0, &p), 0.5);
        assert_close(edge_slide_snap_perc([-1.0,0.0,0.0], &sv, 1, &p), -0.5);
    }
}
