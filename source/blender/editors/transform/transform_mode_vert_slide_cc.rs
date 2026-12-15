
#![allow(dead_code)]
//! Vertex slide: slides vertices along their connected edges.
//!
//! Self-contained Rust equivalent over local stand-in types: the mode's
//! configuration, value computation and per-element application are real;
//! Blender context, RNA, drawing and the snap/modal event machinery that
//! feed these values in the full editor are represented by plain inputs.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_mode_vert_slide.cc";
pub const ORIGINAL_LINES: u32 = 772;
pub const STATUS: &str = "written-partial: screen-space edge picking, drawing and snap apply omitted";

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

pub const TFM_VERT_SLIDE: i32 = 31;
pub fn init_vert_slide() -> ModeConfig {
    ModeConfig { mode: TFM_VERT_SLIDE, flags: T_NO_CONSTRAINT,
        mouse_input: MouseInput::CustomRatio, idx_max: 0,
        increment: 0.1, increment_precision: 0.1,
        has_transform_matrix_fn: true, has_handle_event_fn: true, has_snap_fns: true }
}
/// One sliding vertex with its candidate destination points (the
/// connected vertices it can slide toward).
#[derive(Clone, Debug)]
pub struct VertSlideVert {
    pub co_orig: Vec3,
    pub co_link: Vec<Vec3>,
    pub active_link: usize,
}
impl VertSlideVert {
    pub fn dest(&self) -> Vec3 {
        self.co_link.get(self.active_link).copied().unwrap_or(self.co_orig)
    }
    /// Pick the link whose direction best matches the mouse direction
    /// (largest normalized dot product).
    pub fn update_active_edge(&mut self, dir: Vec3) {
        let dir_n = v_normalize(dir);
        let mut best = f32::NEG_INFINITY;
        for (j, dst) in self.co_link.iter().enumerate() {
            let tdir = v_normalize(v_sub(*dst, self.co_orig));
            let dot = v_dot(dir_n, tdir);
            if dot > best {
                best = dot;
                self.active_link = j;
            }
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct VertSlideParams {
    pub perc: f32,
    pub use_even: bool,
    pub flipped: bool,
    pub use_clamp: bool,
}
impl Default for VertSlideParams {
    fn default() -> Self {
        VertSlideParams { perc: 0.0, use_even: false, flipped: false, use_clamp: true }
    }
}
/// Slide one vertex: plain interpolation toward the destination, or
/// even mode where perc is an absolute distance along the edge
/// (measured from the destination when flipped).
pub fn vert_slide_apply_elem(co_orig: Vec3, co_dest: Vec3, perc: f32,
                             use_even: bool, flipped: bool) -> Vec3 {
    if !use_even {
        v_lerp(co_orig, co_dest, perc)
    } else {
        let dir_full = v_sub(co_dest, co_orig);
        let edge_len = v_len(dir_full);
        if edge_len == 0.0 { return co_orig; }
        let dir = v_scale(dir_full, 1.0 / edge_len);
        if flipped {
            v_add(co_dest, v_scale(dir, -perc))
        } else {
            v_add(co_orig, v_scale(dir, perc))
        }
    }
}
pub fn apply_vert_slide(state: &TransState, verts: &[VertSlideVert],
                        params: &mut VertSlideParams, out: &mut [Vec3]) -> String {
    let mut perc = state.final_scalar();
    if params.use_clamp && !params.use_even && !state.has_num_input() {
        perc = clampf(perc, -1.0, 1.0);
    }
    params.perc = perc;
    for (sv, o) in verts.iter().zip(out.iter_mut()) {
        *o = vert_slide_apply_elem(sv.co_orig, sv.dest(), perc,
                                   params.use_even, params.flipped);
    }
    format!("Vertex Slide: {:.4}", perc)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slides_toward_destination() {
        let verts = vec![VertSlideVert { co_orig: [0.0;3],
            co_link: vec![[2.0,0.0,0.0], [0.0,3.0,0.0]], active_link: 0 }];
        let mut out = vec![[0.0;3]];
        let mut p = VertSlideParams::default();
        apply_vert_slide(&TransState::scalar(0.25), &verts, &mut p, &mut out);
        assert_vec_close(out[0], [0.5,0.0,0.0]);
    }
    #[test]
    fn active_edge_follows_direction() {
        let mut sv = VertSlideVert { co_orig: [0.0;3],
            co_link: vec![[2.0,0.0,0.0], [0.0,3.0,0.0]], active_link: 0 };
        sv.update_active_edge([0.1, 1.0, 0.0]);
        assert_eq!(sv.active_link, 1);
    }
    #[test]
    fn even_mode_absolute_distance() {
        let co = vert_slide_apply_elem([0.0;3], [0.0,4.0,0.0], 1.5, true, false);
        assert_vec_close(co, [0.0,1.5,0.0]);
        let co = vert_slide_apply_elem([0.0;3], [0.0,4.0,0.0], 1.5, true, true);
        assert_vec_close(co, [0.0,2.5,0.0]);
    }
}
