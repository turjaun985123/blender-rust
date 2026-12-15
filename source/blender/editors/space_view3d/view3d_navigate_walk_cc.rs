//! Walk navigation operator (`VIEW3D_OT_walk`).
//!
//! Self-contained Rust equivalent over local stand-in types: operator
//! definition tables mirror the upstream registration, and the navigation
//! math is implemented directly. Window-manager, depsgraph and GPU
//! integration are represented by the stand-ins named in `STATUS`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_navigate_walk.cc";
pub const ORIGINAL_LINES: u32 = 1685;
pub const STATUS: &str = "written-partial: modal event loop, scene ray-cast collision/gravity ground detection, teleport picking and status drawing omitted (movement state machine provided)";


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
    EnumItem { value: 8, identifier: "LOCAL_UP", label: "Local Up" },
    EnumItem { value: 9, identifier: "LOCAL_DOWN", label: "Local Down" },
    EnumItem { value: 10, identifier: "FORWARD_STOP", label: "Forward Stop" },
    EnumItem { value: 11, identifier: "BACKWARD_STOP", label: "Backward Stop" },
    EnumItem { value: 12, identifier: "LEFT_STOP", label: "Left Stop" },
    EnumItem { value: 13, identifier: "RIGHT_STOP", label: "Right Stop" },
    EnumItem { value: 14, identifier: "UP_STOP", label: "Up Stop" },
    EnumItem { value: 15, identifier: "DOWN_STOP", label: "Down Stop" },
    EnumItem { value: 16, identifier: "LOCAL_UP_STOP", label: "Local Up Stop" },
    EnumItem { value: 17, identifier: "LOCAL_DOWN_STOP", label: "Local Down Stop" },
    EnumItem { value: 18, identifier: "TELEPORT", label: "Teleport" },
    EnumItem { value: 19, identifier: "ACCELERATE", label: "Accelerate" },
    EnumItem { value: 20, identifier: "DECELERATE", label: "Decelerate" },
    EnumItem { value: 21, identifier: "JUMP", label: "Jump" },
    EnumItem { value: 22, identifier: "GRAVITY_TOGGLE", label: "Gravity Toggle" },
];

pub fn operator_def() -> OperatorDef {
    OperatorDef { name: "Walk Navigation", idname: "VIEW3D_OT_walk",
                  description: "Interactively walk around the scene",
                  poll: "ED_operator_region_view3d_active", flags: &[],
                  properties: &[], modal_items: MODAL_ITEMS }
}

pub mod dir {
    pub const FORWARD: u32 = 1 << 0;
    pub const BACKWARD: u32 = 1 << 1;
    pub const LEFT: u32 = 1 << 2;
    pub const RIGHT: u32 = 1 << 3;
    pub const UP: u32 = 1 << 4;
    pub const DOWN: u32 = 1 << 5;
    pub const LOCAL_UP: u32 = 1 << 6;
    pub const LOCAL_DOWN: u32 = 1 << 7;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalkMethod { Walk, Fly }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GravityState { Off, On, Falling }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeleportState { None, Pending, Done }

/// User walk-navigation preferences.
#[derive(Clone, Copy, Debug)]
pub struct WalkSettings {
    pub walk_speed: f32,
    pub walk_speed_factor: f32,
    pub view_height: f32,
    pub jump_height: f32,
    pub teleport_time: f32,
    pub mouse_speed: f32,
    pub use_gravity: bool,
}
impl Default for WalkSettings {
    fn default() -> Self {
        Self { walk_speed: 5.0, walk_speed_factor: 5.0, view_height: 1.6,
               jump_height: 1.0, teleport_time: 0.5, mouse_speed: 0.15,
               use_gravity: false }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WalkInfo {
    pub view: RegionView3d,
    pub orig: RegionView3d,
    pub directions: u32,
    pub method: WalkMethod,
    pub gravity: GravityState,
    pub teleport: TeleportState,
    pub teleport_target: Vec3,
    pub velocity_z: f32,
    pub speed_factor: f32,
    pub settings: WalkSettings,
    pub prev_mouse_xy: [i32; 2],
}

impl WalkInfo {
    pub fn new(view: RegionView3d, settings: WalkSettings, mouse_xy: [i32; 2]) -> Self {
        Self { view, orig: view, directions: 0, method: WalkMethod::Walk,
               gravity: if settings.use_gravity { GravityState::On } else { GravityState::Off },
               teleport: TeleportState::None, teleport_target: [0.0; 3],
               velocity_z: 0.0, speed_factor: 1.0, settings, prev_mouse_xy: mouse_xy }
    }

    pub fn event(&mut self, identifier: &str) -> OpStatus {
        let (flag, stop) = match identifier {
            "FORWARD" => (dir::FORWARD, false),
            "BACKWARD" => (dir::BACKWARD, false),
            "LEFT" => (dir::LEFT, false),
            "RIGHT" => (dir::RIGHT, false),
            "UP" => (dir::UP, false),
            "DOWN" => (dir::DOWN, false),
            "LOCAL_UP" => (dir::LOCAL_UP, false),
            "LOCAL_DOWN" => (dir::LOCAL_DOWN, false),
            "FORWARD_STOP" => (dir::FORWARD, true),
            "BACKWARD_STOP" => (dir::BACKWARD, true),
            "LEFT_STOP" => (dir::LEFT, true),
            "RIGHT_STOP" => (dir::RIGHT, true),
            "UP_STOP" => (dir::UP, true),
            "DOWN_STOP" => (dir::DOWN, true),
            "LOCAL_UP_STOP" => (dir::LOCAL_UP, true),
            "LOCAL_DOWN_STOP" => (dir::LOCAL_DOWN, true),
            _ => (0, false),
        };
        if flag != 0 {
            if stop { self.directions &= !flag; } else { self.directions |= flag; }
            return OpStatus::RunningModal;
        }
        match identifier {
            "CONFIRM" => OpStatus::Finished,
            "CANCEL" => { self.view = self.orig; OpStatus::Cancelled }
            "ACCELERATE" => { self.speed_factor = (self.speed_factor * 1.2).min(50.0); OpStatus::RunningModal }
            "DECELERATE" => { self.speed_factor = (self.speed_factor / 1.2).max(0.02); OpStatus::RunningModal }
            "TELEPORT" => { self.teleport = TeleportState::Pending; OpStatus::RunningModal }
            "JUMP" => {
                if self.gravity == GravityState::On {
                    // v = sqrt(2 g h) reaches jump_height.
                    self.velocity_z = (2.0 * 9.81 * self.settings.jump_height).sqrt();
                    self.gravity = GravityState::Falling;
                }
                OpStatus::RunningModal
            }
            "GRAVITY_TOGGLE" => {
                self.gravity = match self.gravity {
                    GravityState::Off => GravityState::On,
                    _ => GravityState::Off,
                };
                OpStatus::RunningModal
            }
            _ => OpStatus::PassThrough,
        }
    }

    /// Horizontal forward/right flattened onto the ground plane (walk mode).
    fn ground_basis(&self) -> (Vec3, Vec3) {
        let f = self.view.forward();
        let flat = v_norm([f[0], f[1], 0.0]);
        let forward = if v_len(flat) < 1e-6 { [0.0, 1.0, 0.0] } else { flat };
        let right = v_norm(v_cross(forward, [0.0, 0.0, 1.0]));
        (forward, right)
    }

    /// Advance movement for `dt` seconds. `floor_z` is the ground height
    /// under the eye when known (ray-cast result supplied by the caller).
    pub fn apply(&mut self, dt: f32, floor_z: Option<f32>) {
        let (forward, right) = match self.method {
            WalkMethod::Walk => self.ground_basis(),
            WalkMethod::Fly => (self.view.forward(), self.view.right()),
        };
        let mut delta = [0.0f32; 3];
        if self.directions & dir::FORWARD != 0 { delta = v_add(delta, forward); }
        if self.directions & dir::BACKWARD != 0 { delta = v_sub(delta, forward); }
        if self.directions & dir::RIGHT != 0 { delta = v_add(delta, right); }
        if self.directions & dir::LEFT != 0 { delta = v_sub(delta, right); }
        if self.directions & dir::UP != 0 { delta[2] += 1.0; }
        if self.directions & dir::DOWN != 0 { delta[2] -= 1.0; }
        if self.directions & dir::LOCAL_UP != 0 { delta = v_add(delta, self.view.up()); }
        if self.directions & dir::LOCAL_DOWN != 0 { delta = v_sub(delta, self.view.up()); }
        if v_len(delta) > 1e-9 {
            let speed = self.settings.walk_speed * self.speed_factor;
            self.view.ofs = v_add(self.view.ofs, v_scale(v_norm(delta), speed * dt));
        }
        // Gravity / jump integration with a floor clamp at view height.
        if self.gravity != GravityState::Off {
            self.velocity_z -= 9.81 * dt;
            self.view.ofs[2] += self.velocity_z * dt;
            if let Some(floor) = floor_z {
                let eye_floor = floor + self.settings.view_height;
                if self.view.ofs[2] <= eye_floor {
                    self.view.ofs[2] = eye_floor;
                    self.velocity_z = 0.0;
                    self.gravity = GravityState::On;
                } else if self.velocity_z < 0.0 {
                    self.gravity = GravityState::Falling;
                }
            }
        }
        if self.teleport == TeleportState::Pending {
            self.view.ofs = self.teleport_target;
            self.teleport = TeleportState::Done;
        }
    }

    /// Mouse look: yaw around world Z, pitch around the view right axis.
    pub fn mouse_move(&mut self, xy: [i32; 2]) {
        let dx = (xy[0] - self.prev_mouse_xy[0]) as f32;
        let dy = (xy[1] - self.prev_mouse_xy[1]) as f32;
        self.prev_mouse_xy = xy;
        let s = self.settings.mouse_speed * 0.01;
        let yaw = q_axis_angle([0.0, 0.0, 1.0], -dx * s);
        let pitch = q_axis_angle(self.view.right(), -dy * s);
        self.view.viewquat = q_mul(pitch, q_mul(yaw, self.view.viewquat));
    }

    pub fn status_text(&self) -> String {
        format!("Walk: speed x{:.2}", self.speed_factor)
    }
}

/// Time for a free fall of `distance` under gravity.
pub fn free_fall_time(distance: f32) -> f32 {
    if distance <= 0.0 { 0.0 } else { (2.0 * distance / 9.81).sqrt() }
}
/// Distance fallen in `time` seconds from rest.
pub fn free_fall_distance(time: f32) -> f32 { 0.5 * 9.81 * time * time }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forward_moves_on_ground_plane() {
        let mut walk = WalkInfo::new(RegionView3d::default(), WalkSettings::default(), [0, 0]);
        walk.event("FORWARD");
        walk.apply(1.0, None);
        assert!(v_len(walk.view.ofs) > 1.0);
        assert!(walk.view.ofs[2].abs() < 1e-6);
    }
    #[test]
    fn gravity_clamps_to_floor() {
        let mut settings = WalkSettings::default();
        settings.use_gravity = true;
        let mut view = RegionView3d::default();
        view.ofs = [0.0, 0.0, 10.0];
        let mut walk = WalkInfo::new(view, settings, [0, 0]);
        for _ in 0..200 { walk.apply(0.05, Some(0.0)); }
        assert!((walk.view.ofs[2] - settings.view_height).abs() < 1e-4);
    }
    #[test]
    fn stop_clears_direction() {
        let mut walk = WalkInfo::new(RegionView3d::default(), WalkSettings::default(), [0, 0]);
        walk.event("LEFT");
        walk.event("LEFT_STOP");
        assert_eq!(walk.directions, 0);
    }
}
