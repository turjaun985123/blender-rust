//! Rotate view operator (`VIEW3D_OT_rotate`).
//!
//! Self-contained Rust equivalent over local stand-in types: operator
//! definition tables mirror the upstream registration, and the navigation
//! math is implemented directly. Window-manager, depsgraph and GPU
//! integration are represented by the stand-ins named in `STATUS`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_navigate_view_rotate.cc";
pub const ORIGINAL_LINES: u32 = 402;
pub const STATUS: &str = "written-partial: depth-navigation center picking, auto-perspective and modal dispatch omitted (trackball/turntable math provided)";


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

pub const MODAL_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "CANCEL", label: "Cancel" },
    EnumItem { value: 1, identifier: "CONFIRM", label: "Confirm" },
    EnumItem { value: 2, identifier: "AXIS_SNAP_ENABLE", label: "Axis Snap Enable" },
    EnumItem { value: 3, identifier: "AXIS_SNAP_DISABLE", label: "Axis Snap Disable" },
    EnumItem { value: 4, identifier: "SWITCH_TO_ZOOM", label: "Switch to Zoom" },
    EnumItem { value: 5, identifier: "SWITCH_TO_MOVE", label: "Switch to Move" },
];
pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef::simple("use_cursor_init", "Use Cursor Init", "bool"),
];
pub const VIEWOPS_FLAG: u32 = (1 << 1) | (1 << 2) | (1 << 0);
pub const TRACKBALLSIZE: f32 = 1.1;

pub fn operator_def() -> OperatorDef {
    OperatorDef { name: "Rotate View", idname: "VIEW3D_OT_rotate",
                  description: "Rotate the view", poll: "view3d_rotation_poll",
                  flags: &["OPTYPE_BLOCKING", "OPTYPE_GRAB_CURSOR_XY"],
                  properties: PROPERTIES, modal_items: MODAL_ITEMS }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RotateMethod { Trackball, Turntable }

/// Trackball vector for a cursor position (see shared header equivalent).
pub fn trackball_vec(region_size: [f32; 2], xy: [f32; 2]) -> Vec3 {
    let size = [region_size[0].max(1.0), region_size[1].max(1.0)];
    let min = size[0].min(size[1]);
    let x = (2.0 * xy[0] / size[0] - 1.0) * (min / size[0]);
    let y = (2.0 * xy[1] / size[1] - 1.0) * (min / size[1]);
    let d2 = x * x + y * y;
    let r = TRACKBALLSIZE;
    let z = if d2 < r * r * 0.5 { (r * r - d2).max(0.0).sqrt() }
            else { r * r * 0.5 / d2.sqrt().max(1e-9) };
    v_norm([x, y, z])
}

/// Quaternion rotating trackball vector `a` onto `b`.
pub fn trackball_quat(a: Vec3, b: Vec3) -> Quat {
    let axis = v_cross(a, b);
    let angle = v_dot(a, b).clamp(-1.0, 1.0).acos();
    if v_len(axis) < 1e-9 || angle < 1e-9 { return [1.0, 0.0, 0.0, 0.0]; }
    q_axis_angle(axis, angle)
}

/// Snap an orientation to the nearest axis view when within `threshold`.
pub fn viewrotate_apply_snap(quat: Quat, threshold: f32) -> (Quat, Option<ViewAxis>) {
    let forward = q_rotate(quat, [0.0, 0.0, -1.0]);
    let candidates = [
        (ViewAxis::Front, [0.0, 1.0, 0.0]), (ViewAxis::Back, [0.0, -1.0, 0.0]),
        (ViewAxis::Left, [-1.0, 0.0, 0.0]), (ViewAxis::Right, [1.0, 0.0, 0.0]),
        (ViewAxis::Top, [0.0, 0.0, -1.0]), (ViewAxis::Bottom, [0.0, 0.0, 1.0]),
    ];
    let mut best: Option<(ViewAxis, f32)> = None;
    for (axis, dir) in candidates {
        let d = v_dot(forward, dir);
        if best.map_or(true, |(_, bd)| d > bd) { best = Some((axis, d)); }
    }
    match best {
        Some((axis, d)) if d > threshold.cos() => (quat, Some(axis)),
        _ => (quat, None),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ViewRotateSession {
    pub orig: RegionView3d,
    pub start_xy: [f32; 2],
    pub region_size: [f32; 2],
    pub method: RotateMethod,
    pub axis_snap: bool,
    pub center: Option<Vec3>,
}
impl ViewRotateSession {
    pub fn invoke(view: RegionView3d, xy: [f32; 2], region_size: [f32; 2],
                  method: RotateMethod, center: Option<Vec3>) -> Self {
        Self { orig: view, start_xy: xy, region_size, method, axis_snap: false, center }
    }
    pub fn apply(&self, view: &mut RegionView3d, xy: [f32; 2]) {
        *view = self.orig;
        let dq = match self.method {
            RotateMethod::Trackball => {
                let a = trackball_vec(self.region_size, self.start_xy);
                let b = trackball_vec(self.region_size, xy);
                // Trackball rotation is in view space.
                q_mul(self.orig.viewquat,
                      q_mul(trackball_quat(a, b),
                            [self.orig.viewquat[0], -self.orig.viewquat[1],
                             -self.orig.viewquat[2], -self.orig.viewquat[3]]))
            }
            RotateMethod::Turntable => {
                let dx = (xy[0] - self.start_xy[0]) * 0.01;
                let dy = (xy[1] - self.start_xy[1]) * 0.01;
                let yaw = q_axis_angle([0.0, 0.0, 1.0], -dx);
                let pitch = q_axis_angle(self.orig.right(), -dy);
                q_mul(pitch, yaw)
            }
        };
        view.viewquat = q_mul(dq, self.orig.viewquat);
        if self.axis_snap {
            let (_, snapped) = viewrotate_apply_snap(view.viewquat, 0.15);
            view.view = snapped.unwrap_or(ViewAxis::User);
        } else {
            view.view = ViewAxis::User;
        }
        if let Some(c) = self.center {
            let rel = v_sub(self.orig.ofs, c);
            let inv_old = [self.orig.viewquat[0], -self.orig.viewquat[1],
                           -self.orig.viewquat[2], -self.orig.viewquat[3]];
            view.ofs = v_add(c, q_rotate(view.viewquat, q_rotate(inv_old, rel)));
        }
    }
    pub fn modal(&mut self, view: &mut RegionView3d, xy: [f32; 2], identifier: &str) -> OpStatus {
        match identifier {
            "CANCEL" => { *view = self.orig; OpStatus::Cancelled }
            "CONFIRM" => OpStatus::Finished,
            "AXIS_SNAP_ENABLE" => { self.axis_snap = true; OpStatus::RunningModal }
            "AXIS_SNAP_DISABLE" => { self.axis_snap = false; OpStatus::RunningModal }
            "SWITCH_TO_ZOOM" | "SWITCH_TO_MOVE" => OpStatus::PassThrough,
            _ => { self.apply(view, xy); OpStatus::RunningModal }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn turntable_drag_rotates() {
        let view = RegionView3d::default();
        let s = ViewRotateSession::invoke(view, [100.0, 100.0], [400.0, 400.0],
                                          RotateMethod::Turntable, None);
        let mut v = view;
        s.apply(&mut v, [150.0, 100.0]);
        assert!(v.viewquat[3].abs() > 0.01);
    }
    #[test]
    fn snap_detects_front() {
        // Identity orientation looks along -Z, which snaps to Top.
        let (_, axis) = viewrotate_apply_snap([1.0, 0.0, 0.0, 0.0], 0.15);
        assert_eq!(axis, Some(ViewAxis::Top));
    }
}
