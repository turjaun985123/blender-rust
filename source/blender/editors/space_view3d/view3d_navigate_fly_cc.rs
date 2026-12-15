//! Fly navigation operator (`VIEW3D_OT_fly`).
//!
//! Self-contained Rust equivalent over local stand-in types: operator
//! definition tables mirror the upstream registration, and the navigation
//! math is implemented directly. Window-manager, depsgraph and GPU
//! integration are represented by the stand-ins named in `STATUS`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_navigate_fly.cc";
pub const ORIGINAL_LINES: u32 = 1240;
pub const STATUS: &str = "written-partial: modal event loop, NDOF device input, status-bar drawing and camera-object undo integration omitted (stand-in state machine provided)";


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
    EnumItem { value: 0, identifier: "CONFIRM", label: "Confirm" },
    EnumItem { value: 1, identifier: "CANCEL", label: "Cancel" },
    EnumItem { value: 2, identifier: "FORWARD", label: "Forward" },
    EnumItem { value: 3, identifier: "BACKWARD", label: "Backward" },
    EnumItem { value: 4, identifier: "LEFT", label: "Left" },
    EnumItem { value: 5, identifier: "RIGHT", label: "Right" },
    EnumItem { value: 6, identifier: "UP", label: "Up" },
    EnumItem { value: 7, identifier: "DOWN", label: "Down" },
    EnumItem { value: 8, identifier: "PAN_ENABLE", label: "Pan Enable" },
    EnumItem { value: 9, identifier: "PAN_DISABLE", label: "Pan Disable" },
    EnumItem { value: 10, identifier: "ACCELERATE", label: "Accelerate" },
    EnumItem { value: 11, identifier: "DECELERATE", label: "Decelerate" },
    EnumItem { value: 12, identifier: "AXIS_LOCK_X", label: "Axis Lock X" },
    EnumItem { value: 13, identifier: "AXIS_LOCK_Z", label: "Axis Lock Z" },
    EnumItem { value: 14, identifier: "PRECISION_ENABLE", label: "Precision Enable" },
    EnumItem { value: 15, identifier: "PRECISION_DISABLE", label: "Precision Disable" },
    EnumItem { value: 16, identifier: "FREELOOK_ENABLE", label: "Freelook Enable" },
    EnumItem { value: 17, identifier: "FREELOOK_DISABLE", label: "Freelook Disable" },
];

pub fn operator_def() -> OperatorDef {
    OperatorDef {
        name: "Fly Navigation", idname: "VIEW3D_OT_fly",
        description: "Interactively fly around the scene",
        poll: "ED_operator_region_view3d_active",
        flags: &["OPTYPE_BLOCKING"], properties: &[], modal_items: MODAL_ITEMS,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlyPanState { None, Pan, Freelook }

/// Direction keys currently held, as bit flags.
pub mod dir {
    pub const FORWARD: u32 = 1 << 0;
    pub const BACKWARD: u32 = 1 << 1;
    pub const LEFT: u32 = 1 << 2;
    pub const RIGHT: u32 = 1 << 3;
    pub const UP: u32 = 1 << 4;
    pub const DOWN: u32 = 1 << 5;
}

/// State of one fly-navigation session.
#[derive(Clone, Copy, Debug)]
pub struct FlyInfo {
    pub view: RegionView3d,
    pub orig: RegionView3d,
    pub directions: u32,
    pub pan_state: FlyPanState,
    pub speed: f32,
    pub precision: bool,
    pub axis_lock_x: bool,
    pub axis_lock_z: bool,
    pub mouse_xy: [i32; 2],
    pub prev_mouse_xy: [i32; 2],
}

impl FlyInfo {
    pub fn new(view: RegionView3d, mouse_xy: [i32; 2]) -> Self {
        Self { view, orig: view, directions: 0, pan_state: FlyPanState::None,
               speed: 1.0, precision: false, axis_lock_x: false, axis_lock_z: false,
               mouse_xy, prev_mouse_xy: mouse_xy }
    }

    /// Handle one modal keymap identifier; returns the operator status.
    pub fn event(&mut self, identifier: &str) -> OpStatus {
        match identifier {
            "CONFIRM" => OpStatus::Finished,
            "CANCEL" => { self.view = self.orig; OpStatus::Cancelled }
            "FORWARD" => { self.directions |= dir::FORWARD; OpStatus::RunningModal }
            "BACKWARD" => { self.directions |= dir::BACKWARD; OpStatus::RunningModal }
            "LEFT" => { self.directions |= dir::LEFT; OpStatus::RunningModal }
            "RIGHT" => { self.directions |= dir::RIGHT; OpStatus::RunningModal }
            "UP" => { self.directions |= dir::UP; OpStatus::RunningModal }
            "DOWN" => { self.directions |= dir::DOWN; OpStatus::RunningModal }
            "PAN_ENABLE" => { self.pan_state = FlyPanState::Pan; OpStatus::RunningModal }
            "PAN_DISABLE" => { self.pan_state = FlyPanState::None; OpStatus::RunningModal }
            "FREELOOK_ENABLE" => { self.pan_state = FlyPanState::Freelook; OpStatus::RunningModal }
            "FREELOOK_DISABLE" => { self.pan_state = FlyPanState::None; OpStatus::RunningModal }
            "ACCELERATE" => { self.speed = (self.speed * 1.2).min(100.0); OpStatus::RunningModal }
            "DECELERATE" => { self.speed = (self.speed / 1.2).max(0.01); OpStatus::RunningModal }
            "AXIS_LOCK_X" => { self.axis_lock_x = !self.axis_lock_x; OpStatus::RunningModal }
            "AXIS_LOCK_Z" => { self.axis_lock_z = !self.axis_lock_z; OpStatus::RunningModal }
            "PRECISION_ENABLE" => { self.precision = true; OpStatus::RunningModal }
            "PRECISION_DISABLE" => { self.precision = false; OpStatus::RunningModal }
            _ => OpStatus::PassThrough,
        }
    }

    pub fn release_direction(&mut self, flag: u32) { self.directions &= !flag; }

    /// Advance the camera for `dt` seconds under the held directions.
    /// Movement is in view space, scaled by distance so far views move faster.
    pub fn apply(&mut self, dt: f32) {
        let mut local = [0.0f32; 3];
        if self.directions & dir::FORWARD != 0 { local[2] -= 1.0; }
        if self.directions & dir::BACKWARD != 0 { local[2] += 1.0; }
        if self.directions & dir::LEFT != 0 { local[0] -= 1.0; }
        if self.directions & dir::RIGHT != 0 { local[0] += 1.0; }
        if self.directions & dir::UP != 0 { local[1] += 1.0; }
        if self.directions & dir::DOWN != 0 { local[1] -= 1.0; }
        if self.axis_lock_x { local[1] = 0.0; local[2] = 0.0; }
        if self.axis_lock_z { local[0] = 0.0; local[1] = 0.0; }
        if v_len(local) < 1e-9 { return; }
        let precision_factor = if self.precision { 0.1 } else { 1.0 };
        let step = self.speed * precision_factor * self.view.dist.max(0.1) * dt;
        let delta = q_rotate(self.view.viewquat, v_scale(v_norm(local), step));
        self.view.ofs = v_add(self.view.ofs, delta);
    }

    /// Mouse motion: pan translates, freelook rotates around the eye.
    pub fn mouse_move(&mut self, xy: [i32; 2], region_size: [f32; 2]) {
        let dx = (xy[0] - self.prev_mouse_xy[0]) as f32;
        let dy = (xy[1] - self.prev_mouse_xy[1]) as f32;
        self.prev_mouse_xy = xy;
        self.mouse_xy = xy;
        match self.pan_state {
            FlyPanState::None => {}
            FlyPanState::Pan => {
                let scale = self.view.dist / region_size[1].max(1.0);
                let delta = v_add(v_scale(self.view.right(), -dx * scale),
                                  v_scale(self.view.up(), -dy * scale));
                self.view.ofs = v_add(self.view.ofs, delta);
            }
            FlyPanState::Freelook => {
                let yaw = q_axis_angle([0.0, 0.0, 1.0], -dx * 0.005);
                let pitch = q_axis_angle(self.view.right(), -dy * 0.005);
                self.view.viewquat = q_mul(pitch, q_mul(yaw, self.view.viewquat));
            }
        }
    }

    /// NDOF-style input: translation and rotation deltas in view space.
    pub fn apply_ndof(&mut self, translate: Vec3, rotate: Vec3, precision: bool) {
        let f = if precision { 0.1 } else { 1.0 };
        let delta = q_rotate(self.view.viewquat, v_scale(translate, f * self.view.dist));
        self.view.ofs = v_add(self.view.ofs, delta);
        let angle = v_len(rotate);
        if angle > 1e-9 {
            let axis = q_rotate(self.view.viewquat, v_norm(rotate));
            self.view.viewquat = q_mul(q_axis_angle(axis, angle * f), self.view.viewquat);
        }
    }

    pub fn status_text(&self) -> String {
        format!("Fly: speed {:.2}{}", self.speed, if self.precision { " (precision)" } else { "" })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forward_moves_offset() {
        let mut fly = FlyInfo::new(RegionView3d::default(), [0, 0]);
        fly.event("FORWARD");
        fly.apply(0.1);
        assert!(fly.view.ofs[2] < 0.0);
    }
    #[test]
    fn cancel_restores() {
        let mut fly = FlyInfo::new(RegionView3d::default(), [0, 0]);
        fly.view.ofs = [5.0, 0.0, 0.0];
        assert_eq!(fly.event("CANCEL"), OpStatus::Cancelled);
        assert_eq!(fly.view.ofs, [0.0; 3]);
    }
    #[test]
    fn operator_idname() { assert_eq!(operator_def().idname, "VIEW3D_OT_fly"); }
}
