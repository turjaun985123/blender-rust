//! Dolly view operator (`VIEW3D_OT_dolly`).
//!
//! Self-contained Rust equivalent over local stand-in types: operator
//! definition tables mirror the upstream registration, and the navigation
//! math is implemented directly. Window-manager, depsgraph and GPU
//! integration are represented by the stand-ins named in `STATUS`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_navigate_view_dolly.cc";
pub const ORIGINAL_LINES: u32 = 363;
pub const STATUS: &str = "written-partial: depth-buffer zoom-to-mouse pick and modal event dispatch omitted (dolly math provided)";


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
    EnumItem { value: 6, identifier: "SWITCH_TO_ROTATE", label: "Switch to Rotate" },
    EnumItem { value: 5, identifier: "SWITCH_TO_MOVE", label: "Switch to Move" },
];
pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef { identifier: "mx", label: "Region Position X", kind: "int", items: &[], skip_save: false, hidden: true },
    PropertyDef { identifier: "my", label: "Region Position Y", kind: "int", items: &[], skip_save: false, hidden: true },
    PropertyDef::simple("delta", "Delta", "int"),
    PropertyDef::simple("use_cursor_init", "Use Cursor Init", "bool"),
];
pub const VIEWOPS_FLAG: u32 = (1 << 1) | (1 << 3); // DEPTH_NAVIGATE | ZOOM_TO_MOUSE

pub fn operator_def() -> OperatorDef {
    OperatorDef { name: "Dolly View", idname: "VIEW3D_OT_dolly",
                  description: "Dolly in/out in the view",
                  poll: "view3d_zoom_or_dolly_or_rotation_poll",
                  flags: &["OPTYPE_BLOCKING", "OPTYPE_GRAB_CURSOR_XY", "OPTYPE_DEPENDS_ON_CURSOR"],
                  properties: PROPERTIES, modal_items: MODAL_ITEMS }
}

/// Dolly factor for a mouse delta: exponential so equal drags scale evenly.
pub fn dolly_factor(delta_px: f32, region_height: f32) -> f32 {
    (-delta_px / region_height.max(1.0) * 2.0).exp()
}

/// Move the offset along the view direction toward/away from the eye,
/// keeping the eye fixed: distance scales, offset follows.
pub fn viewdolly_apply(view: &mut RegionView3d, factor: f32, lock_offset: bool) {
    let eye = view.eye();
    let new_dist = (view.dist * factor).clamp(1e-4, 1.0e6);
    if lock_offset {
        view.dist = new_dist;
    } else {
        // Offset slides along the forward axis so framing is preserved.
        let forward = view.forward();
        view.ofs = v_add(eye, v_scale(forward, new_dist));
        view.dist = new_dist;
    }
    if view.persp == Persp::Ortho {
        // Dollying an orthographic view switches to perspective upstream
        // when auto-perspective is enabled; represented by the caller flag
        // in `viewdolly_exec`.
    }
}

/// Exec form driven by the `delta` property (wheel steps).
pub fn viewdolly_exec(view: &mut RegionView3d, delta: i32, auto_perspective: bool) -> OpStatus {
    if delta == 0 { return OpStatus::Finished; }
    let factor = if delta > 0 { 0.9 } else { 1.0 / 0.9 };
    viewdolly_apply(view, factor, false);
    if auto_perspective && view.persp == Persp::Ortho {
        view.persp = Persp::Persp;
        view.view = ViewAxis::User;
    }
    OpStatus::Finished
}

/// Modal drag form: vertical mouse movement dollies.
pub fn viewdolly_modal(view: &mut RegionView3d, orig_dist: f32, dy_px: f32,
                       region_height: f32, identifier: &str) -> OpStatus {
    match identifier {
        "CANCEL" => { view.dist = orig_dist; OpStatus::Cancelled }
        "CONFIRM" => OpStatus::Finished,
        "SWITCH_TO_ROTATE" | "SWITCH_TO_MOVE" => OpStatus::PassThrough,
        _ => {
            let target = orig_dist * dolly_factor(dy_px, region_height);
            let factor = target / view.dist.max(1e-6);
            viewdolly_apply(view, factor, false);
            OpStatus::RunningModal
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wheel_in_reduces_dist() {
        let mut view = RegionView3d::default();
        viewdolly_exec(&mut view, 1, false);
        assert!(view.dist < 10.0);
    }
    #[test]
    fn factor_is_reciprocal() {
        let a = dolly_factor(100.0, 500.0);
        let b = dolly_factor(-100.0, 500.0);
        assert!((a * b - 1.0).abs() < 1e-5);
    }
}
