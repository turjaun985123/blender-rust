
#![allow(dead_code)]
//! Shared transform-mode core: dispatch, protected bits, element rotation/resize, headers.
//!
//! Self-contained Rust equivalent over local stand-in types: the mode's
//! configuration, value computation and per-element application are real;
//! Blender context, RNA, drawing and the snap/modal event machinery that
//! feed these values in the full editor are represented by plain inputs.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_mode.cc";
pub const ORIGINAL_LINES: u32 = 1287;
pub const STATUS: &str = "written-partial: constraint stack evaluation and pose-bone matrix paths represented by inputs";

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
pub const TFM_ROTATION: i32 = 2;
pub const TFM_RESIZE: i32 = 3;
pub const TFM_SKIN_RESIZE: i32 = 4;
pub const TFM_TOSPHERE: i32 = 5;
pub const TFM_SHEAR: i32 = 6;
pub const TFM_BEND: i32 = 9;
pub const TFM_SHRINKFATTEN: i32 = 8;
pub const TFM_TILT: i32 = 9;
pub const TFM_TRACKBALL: i32 = 10;
pub const TFM_PUSHPULL: i32 = 11;
pub const TFM_EDGE_CREASE: i32 = 12;
pub const TFM_VERT_CREASE: i32 = 13;
pub const TFM_MIRROR: i32 = 14;
pub const TFM_BONESIZE: i32 = 15;
pub const TFM_BONE_ENVELOPE: i32 = 16;
pub const TFM_CURVE_SHRINKFATTEN: i32 = 17;
pub const TFM_MASK_SHRINKFATTEN: i32 = 18;
pub const TFM_BONE_ROLL: i32 = 19;
pub const TFM_TIME_TRANSLATE: i32 = 20;
pub const TFM_TIME_SLIDE: i32 = 21;
pub const TFM_TIME_SCALE: i32 = 22;
pub const TFM_TIME_EXTEND: i32 = 23;
pub const TFM_BWEIGHT: i32 = 28;
pub const TFM_ALIGN: i32 = 29;
pub const TFM_EDGE_SLIDE: i32 = 30;
pub const TFM_VERT_SLIDE: i32 = 31;
pub const TFM_SEQ_SLIDE: i32 = 32;
pub const TFM_BONE_ENVELOPE_DIST: i32 = 33;
pub const TFM_NORMAL_ROTATION: i32 = 34;
pub const TFM_GPENCIL_OPACITY: i32 = 35;

// eObject_ProtectFlag (DNA_object_types.h).
pub const OB_LOCK_LOCX: u16 = 1 << 0;
pub const OB_LOCK_LOCY: u16 = 1 << 1;
pub const OB_LOCK_LOCZ: u16 = 1 << 2;
pub const OB_LOCK_ROTX: u16 = 1 << 3;
pub const OB_LOCK_ROTY: u16 = 1 << 4;
pub const OB_LOCK_ROTZ: u16 = 1 << 5;
pub const OB_LOCK_SCALEX: u16 = 1 << 6;
pub const OB_LOCK_SCALEY: u16 = 1 << 7;
pub const OB_LOCK_SCALEZ: u16 = 1 << 8;
pub const OB_LOCK_ROTW: u16 = 1 << 9;
pub const OB_LOCK_ROT4D: u16 = 1 << 10;

pub const V3D_AROUND_CURSOR: i32 = 1;
pub const V3D_AROUND_LOCAL_ORIGINS: i32 = 2;

/// B-Bone resize on a non-armature active object degrades to Resize.
pub fn transform_mode_really_used(mode: i32, active_is_armature: bool) -> i32 {
    if mode == TFM_BONESIZE && !active_is_armature { TFM_RESIZE } else { mode }
}
/// Modes the user can switch between mid-modal with G/R/S style keys.
pub fn transform_mode_is_changeable(mode: i32) -> bool {
    matches!(mode, TFM_ROTATION | TFM_RESIZE | TFM_TRACKBALL | TFM_TRANSLATION
             | TFM_EDGE_SLIDE | TFM_VERT_SLIDE | TFM_NORMAL_ROTATION)
}
#[derive(Clone, Copy, Debug, Default)]
pub struct LocalCenterQuery {
    pub around: i32,
    pub object_or_pose: bool,
    pub edit_type_supports_local: bool,
    pub graph_editor: bool,
    pub clip_mask_paint_or_seq_image: bool,
}
pub fn transdata_check_local_center(q: &LocalCenterQuery) -> bool {
    q.around == V3D_AROUND_LOCAL_ORIGINS
        && (q.object_or_pose || q.edit_type_supports_local
            || q.graph_editor || q.clip_mask_paint_or_seq_image)
}
pub fn transform_mode_affect_only_locations(align_flag: bool, object_ctx: bool,
                                            pivot: i32, selected_editable: usize) -> bool {
    align_flag && object_ctx && pivot != V3D_AROUND_CURSOR && selected_editable == 1
}

/// Zero locked location components of a translation delta.
pub fn protected_trans_bits(protectflag: u16, vec: &mut Vec3) {
    if protectflag & OB_LOCK_LOCX != 0 { vec[0] = 0.0; }
    if protectflag & OB_LOCK_LOCY != 0 { vec[1] = 0.0; }
    if protectflag & OB_LOCK_LOCZ != 0 { vec[2] = 0.0; }
}
/// Reset locked scale components to 1.
pub fn protected_scale_bits(protectflag: u16, scale: &mut Vec3) {
    if protectflag & OB_LOCK_SCALEX != 0 { scale[0] = 1.0; }
    if protectflag & OB_LOCK_SCALEY != 0 { scale[1] = 1.0; }
    if protectflag & OB_LOCK_SCALEZ != 0 { scale[2] = 1.0; }
}
/// Restore locked euler components from the initial rotation.
pub fn protected_rotate_bits(protectflag: u16, eul: &mut Vec3, old_eul: Vec3) {
    if protectflag & OB_LOCK_ROTX != 0 { eul[0] = old_eul[0]; }
    if protectflag & OB_LOCK_ROTY != 0 { eul[1] = old_eul[1]; }
    if protectflag & OB_LOCK_ROTZ != 0 { eul[2] = old_eul[2]; }
}
pub fn quat_normalize(q: [f32; 4]) -> ([f32; 4], f32) {
    let len = (q[0]*q[0] + q[1]*q[1] + q[2]*q[2] + q[3]*q[3]).sqrt();
    if len == 0.0 { ([1.0,0.0,0.0,0.0], 0.0) }
    else { ([q[0]/len, q[1]/len, q[2]/len, q[3]/len], len) }
}
pub fn quat_to_mat3(q: [f32; 4]) -> Mat3 {
    let (q, _) = quat_normalize(q);
    let (w, x, y, z) = (q[0], q[1], q[2], q[3]);
    [
        [1.0-2.0*(y*y+z*z), 2.0*(x*y-z*w),     2.0*(x*z+y*w)],
        [2.0*(x*y+z*w),     1.0-2.0*(x*x+z*z), 2.0*(y*z-x*w)],
        [2.0*(x*z-y*w),     2.0*(y*z+x*w),     1.0-2.0*(x*x+y*y)],
    ]
}
/// 4D lock mode restores locked quaternion components verbatim;
/// otherwise locking goes through euler angles. Sign is kept
/// consistent with the input so rotations accumulate.
pub fn protected_quaternion_bits(protectflag: u16, quat: &mut [f32; 4],
                                 old_quat: [f32; 4]) {
    if protectflag & (OB_LOCK_ROTX | OB_LOCK_ROTY | OB_LOCK_ROTZ | OB_LOCK_ROTW) == 0 {
        return;
    }
    if protectflag & OB_LOCK_ROT4D != 0 {
        if protectflag & OB_LOCK_ROTW != 0 { quat[0] = old_quat[0]; }
        if protectflag & OB_LOCK_ROTX != 0 { quat[1] = old_quat[1]; }
        if protectflag & OB_LOCK_ROTY != 0 { quat[2] = old_quat[2]; }
        if protectflag & OB_LOCK_ROTZ != 0 { quat[3] = old_quat[3]; }
        return;
    }
    let (nquat, qlen) = quat_normalize(*quat);
    let (nold, _) = quat_normalize(old_quat);
    let mut eul = mat3_to_euler_xyz(&quat_to_mat3(nquat));
    let old_eul = mat3_to_euler_xyz(&quat_to_mat3(nold));
    protected_rotate_bits(protectflag, &mut eul, old_eul);
    let mut out = euler_xyz_to_quat(eul);
    for c in out.iter_mut() { *c *= qlen; }
    if (nquat[0] < 0.0 && out[0] > 0.0) || (nquat[0] > 0.0 && out[0] < 0.0) {
        for c in out.iter_mut() { *c = -*c; }
    }
    *quat = out;
}
pub fn euler_xyz_to_mat3(eul: Vec3) -> Mat3 {
    let mx = axis_angle_to_mat3([1.0,0.0,0.0], eul[0]);
    let my = axis_angle_to_mat3([0.0,1.0,0.0], eul[1]);
    let mz = axis_angle_to_mat3([0.0,0.0,1.0], eul[2]);
    mat_mul(&mz, &mat_mul(&my, &mx))
}
pub fn euler_xyz_to_quat(eul: Vec3) -> [f32; 4] {
    let (cx, sx) = ((eul[0]/2.0).cos(), (eul[0]/2.0).sin());
    let (cy, sy) = ((eul[1]/2.0).cos(), (eul[1]/2.0).sin());
    let (cz, sz) = ((eul[2]/2.0).cos(), (eul[2]/2.0).sin());
    [cz*cy*cx + sz*sy*sx, cz*cy*sx - sz*sy*cx,
     cz*sy*cx + sz*cy*sx, sz*cy*cx - cz*sy*sx]
}
pub fn mat3_to_euler_xyz(m: &Mat3) -> Vec3 {
    let sy = clampf(-m[2][0], -1.0, 1.0);
    let y = sy.asin();
    if m[2][0].abs() < 0.99999 {
        [m[2][1].atan2(m[2][2]), y, m[1][0].atan2(m[0][0])]
    } else {
        [(-m[1][2]).atan2(m[1][1]), y, 0.0]
    }
}

/// Limit-constraint stand-ins: clamp a location / rotation / scale
/// component-wise between optional bounds.
#[derive(Clone, Copy, Debug, Default)]
pub struct LimitRange { pub min: [f32; 3], pub max: [f32; 3],
                        pub use_min: [bool; 3], pub use_max: [bool; 3] }
pub fn apply_limit_range(value: &mut Vec3, lim: &LimitRange) {
    for i in 0..3 {
        if lim.use_min[i] && value[i] < lim.min[i] { value[i] = lim.min[i]; }
        if lim.use_max[i] && value[i] > lim.max[i] { value[i] = lim.max[i]; }
    }
}
/// Distance limit: keep the point within [min, max] distance of a target.
pub fn apply_distance_limit(loc: &mut Vec3, target: Vec3, min_d: f32, max_d: f32) {
    let rel = v_sub(*loc, target);
    let len = v_len(rel);
    if len == 0.0 { return; }
    let clamped = clampf(len, min_d, max_d);
    if clamped != len {
        *loc = v_add(target, v_scale(rel, clamped / len));
    }
}

pub fn header_rotation(angle: f32, proptext: &str) -> String {
    header_degrees("Rot", angle, proptext)
}
pub fn header_resize(vec: Vec3, proptext: &str) -> String {
    if proptext.is_empty() {
        format!("Scale: {:.4} {:.4} {:.4}", vec[0], vec[1], vec[2])
    } else {
        format!("Scale: {:.4} {:.4} {:.4} {}", vec[0], vec[1], vec[2], proptext)
    }
}
/// Rotate one element about a center; factor blends toward the
/// rotated position, protected axes are stripped from the delta.
pub fn element_rotation(td: &mut TransData, mat: &Mat3, center: Vec3) {
    let rotated = v_add(center, mat_vec(mat, v_sub(td.iloc, center)));
    let mut delta = v_scale(v_sub(rotated, td.iloc), td.factor);
    protected_trans_bits(td.protectflag, &mut delta);
    td.loc = v_add(td.iloc, delta);
}
/// Size carried by a transform matrix relative to a space matrix.
pub fn trans_mat3_to_size(mat: &Mat3, smat: &Mat3) -> Vec3 {
    mat3_to_size(&mat_mul(smat, mat))
}
/// Resize one element about a center (grease-pencil thickness in
/// `val` scales by |ratio| with a 0.001 floor when present).
pub fn element_resize(td: &mut TransData, mat: &Mat3, center: Vec3,
                      gp_falloff: Option<f32>, ratio: f32) {
    let scaled = v_add(center, mat_vec(mat, v_sub(td.iloc, center)));
    let weight = td.factor * gp_falloff.unwrap_or(1.0);
    let mut delta = v_scale(v_sub(scaled, td.iloc), weight);
    protected_trans_bits(td.protectflag, &mut delta);
    td.loc = v_add(td.iloc, delta);
    if td.has_val {
        if let Some(falloff) = gp_falloff {
            let transformed = td.ival * ratio.abs();
            td.val = lerp(td.ival, transformed, falloff).max(0.001);
        }
    }
}

/// Mode dispatch table: mode -> mode-info name. Time-extend resolves
/// to translation in graph/NLA editors, time-translate elsewhere.
pub fn mode_info_name(mode: i32, graph_or_nla_editor: bool) -> Option<&'static str> {
    Some(match mode {
        TFM_TRANSLATION => "translate",
        TFM_ROTATION => "rotate",
        TFM_RESIZE => "resize",
        TFM_SKIN_RESIZE => "skinresize",
        TFM_TOSPHERE => "tosphere",
        TFM_SHEAR => "shear",
        TFM_BEND => "bend",
        TFM_SHRINKFATTEN => "shrinkfatten",
        TFM_TILT => "tilt",
        TFM_CURVE_SHRINKFATTEN => "curveshrinkfatten",
        TFM_MASK_SHRINKFATTEN => "maskshrinkfatten",
        TFM_TRACKBALL => "trackball",
        TFM_PUSHPULL => "pushpull",
        TFM_EDGE_CREASE => "edgecrease",
        TFM_VERT_CREASE => "vertcrease",
        TFM_BONESIZE => "bboneresize",
        TFM_BONE_ENVELOPE | TFM_BONE_ENVELOPE_DIST => "boneenvelope",
        TFM_EDGE_SLIDE => "edgeslide",
        TFM_VERT_SLIDE => "vertslide",
        TFM_BONE_ROLL => "boneroll",
        TFM_TIME_TRANSLATE => "timetranslate",
        TFM_TIME_SLIDE => "timeslide",
        TFM_TIME_SCALE => "timescale",
        TFM_TIME_EXTEND => if graph_or_nla_editor { "translate" } else { "timetranslate" },
        TFM_MIRROR => "mirror",
        TFM_BWEIGHT => "bevelweight",
        TFM_ALIGN => "align",
        TFM_SEQ_SLIDE => "seqslide",
        TFM_NORMAL_ROTATION => "rotatenormal",
        TFM_GPENCIL_OPACITY => "gpopacity",
        _ => return None,
    })
}
/// Rotation axis: constraint axis when applied, else the orientation
/// axis, flipped for unconstrained rotation in 3D/UV editors so the
/// direction matches mouse movement.
pub fn rotation_axis(constraint_axis: Option<Vec3>, spacemtx: &Mat3,
                     orient_axis: usize, mode: i32, view_or_uv_editor: bool) -> Vec3 {
    if let Some(axis) = constraint_axis { return axis; }
    let mut axis = spacemtx[orient_axis.min(2)];
    if mode == TFM_ROTATION && view_or_uv_editor {
        axis = v_scale(axis, -1.0);
    }
    axis
}
pub fn axis_pointing_to_screen(axis: Vec3, view_vector: Vec3) -> bool {
    v_dot(axis, view_vector) > 0.0
}
/// First container carrying custom mode data.
pub fn container_first_ok(has_custom_data: &[bool]) -> Option<usize> {
    has_custom_data.iter().position(|h| *h)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dispatch_and_changeable() {
        assert_eq!(mode_info_name(TFM_TIME_EXTEND, true), Some("translate"));
        assert_eq!(mode_info_name(TFM_TIME_EXTEND, false), Some("timetranslate"));
        assert_eq!(mode_info_name(TFM_DUMMY, false), None);
        assert!(transform_mode_is_changeable(TFM_EDGE_SLIDE));
        assert!(!transform_mode_is_changeable(TFM_TILT));
        assert_eq!(transform_mode_really_used(TFM_BONESIZE, false), TFM_RESIZE);
        assert_eq!(transform_mode_really_used(TFM_BONESIZE, true), TFM_BONESIZE);
    }
    #[test]
    fn protected_bits() {
        let mut v = [1.0, 2.0, 3.0];
        protected_trans_bits(OB_LOCK_LOCY, &mut v);
        assert_vec_close(v, [1.0, 0.0, 3.0]);
        let mut s = [2.0, 2.0, 2.0];
        protected_scale_bits(OB_LOCK_SCALEX | OB_LOCK_SCALEZ, &mut s);
        assert_vec_close(s, [1.0, 2.0, 1.0]);
        let mut q = [0.5, 0.5, 0.5, 0.5];
        protected_quaternion_bits(OB_LOCK_ROT4D | OB_LOCK_ROTX, &mut q,
                                  [1.0, 0.0, 0.0, 0.0]);
        assert_close(q[1], 0.0);
    }
    #[test]
    fn element_rotation_and_resize() {
        let m = axis_angle_to_mat3([0.0,0.0,1.0], std::f32::consts::FRAC_PI_2);
        let mut td = TransData::new([1.0,0.0,0.0]);
        element_rotation(&mut td, &m, [0.0;3]);
        assert_vec_close(td.loc, [0.0,1.0,0.0]);
        let mut td = TransData::new([1.0,1.0,0.0]).with_val(0.2);
        element_resize(&mut td, &mat_diag([2.0,1.0,1.0]), [0.0;3], Some(1.0), 2.0);
        assert_vec_close(td.loc, [2.0,1.0,0.0]);
        assert_close(td.val, 0.4);
    }
    #[test]
    fn limits() {
        let mut loc = [10.0, 0.0, 0.0];
        apply_distance_limit(&mut loc, [0.0;3], 0.0, 4.0);
        assert_vec_close(loc, [4.0,0.0,0.0]);
        let lim = LimitRange { min: [0.0;3], max: [1.0;3],
            use_min: [true;3], use_max: [true;3] };
        let mut v = [-1.0, 0.5, 2.0];
        apply_limit_range(&mut v, &lim);
        assert_vec_close(v, [0.0, 0.5, 1.0]);
        assert_eq!(container_first_ok(&[false, true]), Some(1));
    }
}
