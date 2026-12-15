//! NDOF (3D mouse) navigation operators.
//!
//! Self-contained Rust equivalent over local stand-in types: operator
//! definition tables mirror the upstream registration, and the navigation
//! math is implemented directly. Window-manager, depsgraph and GPU
//! integration are represented by the stand-ins named in `STATUS`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_navigate_view_ndof.cc";
pub const ORIGINAL_LINES: u32 = 1107;
pub const STATUS: &str = "written-partial: NDOF device events, depth-buffer orbit-center picking and camera-view pan omitted (motion math provided)";


/// Minimal 3-vector used in place of the upstream math library types.
pub type Vec3 = [f32; 3];
/// Minimal quaternion in `(w, x, y, z)` order.
pub type Quat = [f32; 4];

pub fn v_add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn v_sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn v_scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn v_dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn v_cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn v_len(a: Vec3) -> f32 { v_dot(a, a).sqrt() }
pub fn v_norm(a: Vec3) -> Vec3 {
    let l = v_len(a);
    if l > 1e-12 { v_scale(a, 1.0 / l) } else { [0.0; 3] }
}
pub fn v_lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 { v_add(a, v_scale(v_sub(b, a), t)) }

pub fn q_norm(q: Quat) -> Quat {
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if l > 1e-12 { [q[0] / l, q[1] / l, q[2] / l, q[3] / l] } else { [1.0, 0.0, 0.0, 0.0] }
}
pub fn q_mul(a: Quat, b: Quat) -> Quat {
    q_norm([
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ])
}
pub fn q_axis_angle(axis: Vec3, angle: f32) -> Quat {
    let a = v_norm(axis);
    let s = (angle * 0.5).sin();
    q_norm([ (angle * 0.5).cos(), a[0] * s, a[1] * s, a[2] * s ])
}
/// Rotate `v` by unit quaternion `q`.
pub fn q_rotate(q: Quat, v: Vec3) -> Vec3 {
    let u = [q[1], q[2], q[3]];
    let t = v_scale(v_cross(u, v), 2.0);
    v_add(v_add(v, v_scale(t, q[0])), v_cross(u, t))
}
/// Spherical interpolation between unit quaternions.
pub fn q_slerp(a: Quat, b: Quat, t: f32) -> Quat {
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let mut bb = b;
    if dot < 0.0 { dot = -dot; bb = [-b[0], -b[1], -b[2], -b[3]]; }
    if dot > 0.9995 {
        return q_norm([
            a[0] + (bb[0] - a[0]) * t, a[1] + (bb[1] - a[1]) * t,
            a[2] + (bb[2] - a[2]) * t, a[3] + (bb[3] - a[3]) * t,
        ]);
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let s = theta.sin();
    let wa = ((1.0 - t) * theta).sin() / s;
    let wb = (t * theta).sin() / s;
    [a[0] * wa + bb[0] * wb, a[1] * wa + bb[1] * wb,
     a[2] * wa + bb[2] * wb, a[3] * wa + bb[3] * wb]
}

/// Perspective mode values verified against DNA `eRegionView3D_Persp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum Persp { Ortho = 0, Persp = 1, CamOb = 2 }

/// Axis-view values verified against DNA `eRegionView3D_View`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum ViewAxis {
    User = 0, Front = 1, Back = 2, Left = 3, Right = 4, Top = 5, Bottom = 6, Camera = 8,
}
impl ViewAxis {
    pub fn is_axis(self) -> bool { matches!(self, Self::Front | Self::Back | Self::Left | Self::Right | Self::Top | Self::Bottom) }
}

/// Stand-in for the region view state the navigation operators mutate.
#[derive(Clone, Copy, Debug)]
pub struct RegionView3d {
    pub ofs: Vec3,
    pub dist: f32,
    pub viewquat: Quat,
    pub persp: Persp,
    pub view: ViewAxis,
    pub camdx: f32,
    pub camdy: f32,
    pub camzoom: f32,
    pub lens: f32,
    pub clip_start: f32,
    pub clip_end: f32,
}
impl Default for RegionView3d {
    fn default() -> Self {
        Self { ofs: [0.0; 3], dist: 10.0, viewquat: [1.0, 0.0, 0.0, 0.0],
               persp: Persp::Persp, view: ViewAxis::User,
               camdx: 0.0, camdy: 0.0, camzoom: 0.0, lens: 50.0,
               clip_start: 0.1, clip_end: 1000.0 }
    }
}
impl RegionView3d {
    /// Camera location implied by offset, distance and orientation.
    pub fn eye(&self) -> Vec3 {
        v_add(self.ofs, q_rotate(self.viewquat, [0.0, 0.0, self.dist]))
    }
    pub fn forward(&self) -> Vec3 { q_rotate(self.viewquat, [0.0, 0.0, -1.0]) }
    pub fn right(&self) -> Vec3 { q_rotate(self.viewquat, [1.0, 0.0, 0.0]) }
    pub fn up(&self) -> Vec3 { q_rotate(self.viewquat, [0.0, 1.0, 0.0]) }
}

/// One enum item of an operator property (value, identifier, label).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem { pub value: i32, pub identifier: &'static str, pub label: &'static str }

/// One RNA-style operator property definition.
#[derive(Clone, Copy, Debug)]
pub struct PropertyDef {
    pub identifier: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub items: &'static [EnumItem],
    pub skip_save: bool,
    pub hidden: bool,
}
impl PropertyDef {
    pub const fn simple(identifier: &'static str, label: &'static str, kind: &'static str) -> Self {
        Self { identifier, label, kind, items: &[], skip_save: false, hidden: false }
    }
}

/// Operator registration table entry, mirroring the upstream type fields.
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub flags: &'static [&'static str],
    pub properties: &'static [PropertyDef],
    pub modal_items: &'static [EnumItem],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, RunningModal, PassThrough }

pub const WITH_INPUT_NDOF: bool = true;

pub fn ndof_orbit_operator_def() -> OperatorDef {
    OperatorDef { name: "NDOF Orbit View", idname: "VIEW3D_OT_ndof_orbit",
                  description: "Orbit the view using the 3D mouse",
                  poll: "ED_operator_view3d_active", flags: &[], properties: &[], modal_items: &[] }
}
pub fn ndof_orbit_zoom_operator_def() -> OperatorDef {
    OperatorDef { name: "NDOF Orbit View with Zoom", idname: "VIEW3D_OT_ndof_orbit_zoom",
                  description: "Orbit and zoom the view using the 3D mouse",
                  poll: "ED_operator_view3d_active", flags: &[], properties: &[], modal_items: &[] }
}
pub fn ndof_pan_operator_def() -> OperatorDef {
    OperatorDef { name: "NDOF Pan View", idname: "VIEW3D_OT_ndof_pan",
                  description: "Pan the view with the 3D mouse",
                  poll: "ED_operator_view3d_active", flags: &[], properties: &[], modal_items: &[] }
}
pub fn ndof_all_operator_def() -> OperatorDef {
    OperatorDef { name: "NDOF Transform View", idname: "VIEW3D_OT_ndof_all",
                  description: "Pan and rotate the view with the 3D mouse",
                  poll: "ED_operator_view3d_active", flags: &[], properties: &[], modal_items: &[] }
}

/// One NDOF motion sample: translation and rotation in device space.
#[derive(Clone, Copy, Debug, Default)]
pub struct NdofMotion {
    pub translate: Vec3,
    pub rotate: Vec3,
    pub dt: f32,
}
impl NdofMotion {
    pub fn has_translate(&self) -> bool { v_len(self.translate) > 1e-7 }
    pub fn has_translate_pan(&self) -> bool {
        self.translate[0].abs() > 1e-7 || self.translate[1].abs() > 1e-7
    }
    pub fn has_rotate(&self) -> bool { v_len(self.rotate) > 1e-7 }
}

/// User sensitivity settings for NDOF navigation.
#[derive(Clone, Copy, Debug)]
pub struct NdofSettings {
    pub sensitivity: f32,
    pub orbit_sensitivity: f32,
    pub invert_y_pan: bool,
    pub invert_y_zoom: bool,
    pub invert_y_rotate: bool,
    pub use_zoom_direction: bool,
    pub lock_horizon: bool,
}
impl Default for NdofSettings {
    fn default() -> Self {
        Self { sensitivity: 1.0, orbit_sensitivity: 1.0, invert_y_pan: false,
               invert_y_zoom: false, invert_y_rotate: false,
               use_zoom_direction: false, lock_horizon: false }
    }
}

/// Pan speed grows with distance so motion feels constant on screen.
pub fn pan_speed_from_dist(dist: f32, settings: &NdofSettings) -> f32 {
    dist.max(0.01) * settings.sensitivity
}

/// Apply pan + zoom (no rotation).
pub fn ndof_pan_zoom(view: &mut RegionView3d, motion: &NdofMotion,
                     settings: &NdofSettings, precision: bool) {
    let f = if precision { 0.1 } else { 1.0 } * motion.dt.max(0.0);
    let speed = pan_speed_from_dist(view.dist, settings) * f;
    let mut t = motion.translate;
    if settings.invert_y_pan { t[1] = -t[1]; }
    let delta = v_add(v_scale(view.right(), -t[0] * speed),
                      v_scale(view.up(), -t[1] * speed));
    view.ofs = v_add(view.ofs, delta);
    let zoom = if settings.invert_y_zoom { -t[2] } else { t[2] };
    view.dist = (view.dist * (1.0 + zoom * f * settings.sensitivity)).clamp(1e-4, 1.0e6);
}

/// Orbit around `center` (selection/depth center when available).
pub fn ndof_orbit(view: &mut RegionView3d, motion: &NdofMotion,
                  settings: &NdofSettings, center: Option<Vec3>, precision: bool) {
    let f = if precision { 0.1 } else { 1.0 } * motion.dt.max(0.0)
        * settings.orbit_sensitivity;
    let mut r = motion.rotate;
    if settings.invert_y_rotate { r[1] = -r[1]; }
    let angle = v_len(r) * f;
    if angle < 1e-9 { return; }
    let axis_world = q_rotate(view.viewquat, v_norm(r));
    let dq = q_axis_angle(axis_world, angle);
    let old_quat = view.viewquat;
    view.viewquat = q_mul(dq, view.viewquat);
    if settings.lock_horizon {
        view.viewquat = horizon_correct(view.viewquat);
    }
    if let Some(c) = center {
        let rel = v_sub(view.ofs, c);
        let inv_old = [old_quat[0], -old_quat[1], -old_quat[2], -old_quat[3]];
        view.ofs = v_add(c, q_rotate(view.viewquat, q_rotate(inv_old, rel)));
    }
    view.view = ViewAxis::User;
}

/// Remove roll so the view up stays as close to world Z as possible.
pub fn horizon_correct(quat: Quat) -> Quat {
    let forward = q_rotate(quat, [0.0, 0.0, -1.0]);
    let right = v_norm(v_cross(forward, [0.0, 0.0, 1.0]));
    if v_len(right) < 1e-6 { return quat; }
    let up = v_cross(right, forward);
    // Rebuild a quaternion from the corrected basis via axis extraction:
    // rotate identity basis vectors onto (right, up, -forward).
    basis_to_quat(right, up, v_scale(forward, -1.0))
}

pub fn basis_to_quat(x: Vec3, y: Vec3, z: Vec3) -> Quat {
    let (m00, m10, m20) = (x[0], x[1], x[2]);
    let (m01, m11, m21) = (y[0], y[1], y[2]);
    let (m02, m12, m22) = (z[0], z[1], z[2]);
    let trace = m00 + m11 + m22;
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [s / 4.0, (m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s]
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        [(m21 - m12) / s, s / 4.0, (m01 + m10) / s, (m02 + m20) / s]
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        [(m02 - m20) / s, (m01 + m10) / s, s / 4.0, (m12 + m21) / s]
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        [(m10 - m01) / s, (m02 + m20) / s, (m12 + m21) / s, s / 4.0]
    };
    q_norm(q)
}

/// Whether an orbit center is usable: inside the clip range from the eye.
pub fn orbit_center_is_valid(view: &RegionView3d, center: Vec3) -> bool {
    let d = v_len(v_sub(center, view.eye()));
    d >= view.clip_start && d <= view.clip_end
}

/// Combined transform (pan + rotate + zoom) for `VIEW3D_OT_ndof_all`.
pub fn ndof_all(view: &mut RegionView3d, motion: &NdofMotion,
                settings: &NdofSettings, center: Option<Vec3>, precision: bool) -> (bool, bool) {
    let has_t = motion.has_translate();
    let has_r = motion.has_rotate();
    if has_r { ndof_orbit(view, motion, settings, center, precision); }
    if has_t { ndof_pan_zoom(view, motion, settings, precision); }
    (has_t, has_r)
}

/// Fly-style NDOF: translation moves the eye, rotation re-aims it.
pub fn ndof_fly(view: &mut RegionView3d, motion: &NdofMotion,
                settings: &NdofSettings, precision: bool) -> (bool, bool) {
    ndof_all(view, motion, settings, None, precision)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pan_moves_offset() {
        let mut view = RegionView3d::default();
        let motion = NdofMotion { translate: [1.0, 0.0, 0.0], rotate: [0.0; 3], dt: 0.1 };
        ndof_pan_zoom(&mut view, &motion, &NdofSettings::default(), false);
        assert!(view.ofs[0] < 0.0);
    }
    #[test]
    fn orbit_changes_orientation() {
        let mut view = RegionView3d::default();
        let motion = NdofMotion { translate: [0.0; 3], rotate: [0.0, 1.0, 0.0], dt: 0.1 };
        ndof_orbit(&mut view, &motion, &NdofSettings::default(), None, false);
        assert!(view.viewquat[2].abs() > 0.01);
    }
    #[test]
    fn operator_idnames() {
        assert_eq!(ndof_all_operator_def().idname, "VIEW3D_OT_ndof_all");
    }
}
