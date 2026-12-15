
#![allow(dead_code)]
//! Sequence slide: moves strips in frame/channel space with overlap modes.
//!
//! Self-contained Rust equivalent over local stand-in types: the mode's
//! configuration, value computation and per-element application are real;
//! Blender context, RNA, drawing and the snap/modal event machinery that
//! feed these values in the full editor are represented by plain inputs.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_mode_edge_seq_slide.cc";
pub const ORIGINAL_LINES: u32 = 275;
pub const STATUS: &str = "written-partial: sequencer clamp/overlap resolution represented by inputs";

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

pub const TFM_SEQ_SLIDE: i32 = 32;
// eSeqOverlapMode (DNA_scene_types.h).
pub const SEQ_OVERLAP_RIPPLE: i32 = 0;
pub const SEQ_OVERLAP_OVERWRITE: i32 = 1;
pub const SEQ_OVERLAP_SHUFFLE: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeqOverlapMode { Ripple, Overwrite, Shuffle }
impl SeqOverlapMode {
    pub fn from_dna(v: i32) -> Self {
        match v { SEQ_OVERLAP_RIPPLE => Self::Ripple,
                  SEQ_OVERLAP_OVERWRITE => Self::Overwrite,
                  _ => Self::Shuffle }
    }
    pub fn name(self) -> &'static str {
        match self { Self::Ripple => "Ripple",
                     Self::Overwrite => "Overwrite",
                     Self::Shuffle => "Shuffle" }
    }
}
pub fn init_seq_slide(fps: f32) -> ModeConfig {
    ModeConfig { mode: TFM_SEQ_SLIDE, flags: 0,
        mouse_input: MouseInput::Vector, idx_max: 1,
        increment: fps.floor().max(1.0), increment_precision: 10.0 / fps.floor().max(1.0),
        has_transform_matrix_fn: false, has_handle_event_fn: true, has_snap_fns: true }
}
/// Final slide delta: numeric input along a constraint axis, else the
/// modal values; always rounded to whole frames/channels.
pub fn seq_slide_values(state: &TransState, constraint_axis: Option<usize>) -> [f32; 2] {
    let mut v = if state.has_num_input() {
        let n = state.final_values();
        match constraint_axis {
            Some(0) => [n[0], 0.0],
            Some(1) => [0.0, n[0]],
            _ => [n[0], n[1]],
        }
    } else {
        [state.values[0] + state.modal_offset[0],
         state.values[1] + state.modal_offset[1]]
    };
    v[0] = v[0].round();
    v[1] = v[1].round();
    v
}
/// loc.xy = iloc.xy + delta * factor (frame, channel).
pub fn apply_seq_slide(state: &TransState, constraint_axis: Option<usize>,
                       overlap: SeqOverlapMode, data: &mut [TransData]) -> String {
    let delta = seq_slide_values(state, constraint_axis);
    for td in data.iter_mut() {
        if td.skip { continue; }
        td.loc[0] = td.iloc[0] + delta[0] * td.factor;
        td.loc[1] = td.iloc[1] + delta[1] * td.factor;
    }
    format!("Sequence Slide: {:.0} {:.0} ({})", delta[0], delta[1], overlap.name())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rounds_to_frames_and_channels() {
        let mut s = TransState::default();
        s.values = [10.4, 1.6, 0.0, 0.0];
        let mut d = vec![TransData::new([100.0, 3.0, 0.0])];
        apply_seq_slide(&s, None, SeqOverlapMode::Shuffle, &mut d);
        assert_close(d[0].loc[0], 110.0);
        assert_close(d[0].loc[1], 5.0);
    }
    #[test]
    fn overlap_mode_mapping() {
        assert_eq!(SeqOverlapMode::from_dna(0), SeqOverlapMode::Ripple);
        assert_eq!(SeqOverlapMode::from_dna(99), SeqOverlapMode::Shuffle);
        let mut s = TransState::scalar(7.0);
        s.num_input = Some([7.0,0.0,0.0,0.0]);
        assert_eq!(seq_slide_values(&s, Some(1)), [0.0, 7.0]);
    }
}
