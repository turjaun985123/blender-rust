//! Shared declarations for 3D-view navigation operators.
//!
//! Self-contained Rust equivalent over local stand-in types: operator
//! definition tables mirror the upstream registration, and the navigation
//! math is implemented directly. Window-manager, depsgraph and GPU
//! integration are represented by the stand-ins named in `STATUS`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_navigate.hh";
pub const ORIGINAL_LINES: u32 = 521;
pub const STATUS: &str = "written-partial: declarations whose bodies live in sibling files are typed signatures/stand-ins; context, timer and dial integration omitted";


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

pub const V3D_OP_TRACKBALLSIZE: f32 = 1.1;

/// Property-group flags for `view3d_operator_properties_common`.
pub mod op_prop {
    pub const MOUSE_CO: u32 = 1 << 0;
    pub const DELTA: u32 = 1 << 1;
    pub const USE_ALL_REGIONS: u32 = 1 << 2;
    pub const USE_MOUSE_INIT: u32 = 1 << 3;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum OpEvent { Pass = 0, Apply = 1, Confirm = 2, Cancel = 3 }

/// Modal keymap values; saved in keymap files, so values are frozen.
pub mod modal {
    pub const VIEW_MODAL_CANCEL: i32 = 0;
    pub const VIEW_MODAL_CONFIRM: i32 = 1;
    pub const VIEWROT_MODAL_AXIS_SNAP_ENABLE: i32 = 2;
    pub const VIEWROT_MODAL_AXIS_SNAP_DISABLE: i32 = 3;
    pub const VIEWROT_MODAL_SWITCH_ZOOM: i32 = 4;
    pub const VIEWROT_MODAL_SWITCH_MOVE: i32 = 5;
    pub const VIEWROT_MODAL_SWITCH_ROTATE: i32 = 6;
}

pub mod viewops_flag {
    pub const NONE: u32 = 0;
    pub const ORBIT_SELECT: u32 = 1 << 0;
    pub const DEPTH_NAVIGATE: u32 = 1 << 1;
    pub const PERSP_ENSURE: u32 = 1 << 2;
    pub const ZOOM_TO_MOUSE: u32 = 1 << 3;
    pub const INIT_ZFAC: u32 = 1 << 4;
}

/// Static description of one navigation operator family member.
#[derive(Clone, Copy, Debug)]
pub struct ViewOpsType {
    pub flag: u32,
    pub idname: &'static str,
    pub poll_fn: Option<&'static str>,
    pub init_fn: Option<&'static str>,
    pub apply_fn: Option<&'static str>,
}

/// Viewport state captured when a navigation operator starts.
#[derive(Clone, Copy, Debug)]
pub struct ViewOpsInit {
    pub ofs: Vec3,
    pub ofs_lock: [f32; 2],
    pub camdx: f32,
    pub camdy: f32,
    pub camzoom: f32,
    pub camroll: f32,
    pub cam_flip_x: bool,
    pub dist: f32,
    pub quat: Quat,
    pub persp: Persp,
    pub view: ViewAxis,
    pub view_axis_roll: i8,
    pub persp_with_auto_persp_applied: Persp,
    pub event_xy: [i32; 2],
    pub event_xy_offset: [i32; 2],
    pub event_type: i32,
    pub zfac: f32,
    pub trackvec: Vec3,
    pub mousevec: Vec3,
}

/// Generic custom data shared by the modal navigation operators.
#[derive(Clone, Copy, Debug)]
pub struct ViewOpsData {
    pub view: RegionView3d,
    pub init: ViewOpsInit,
    pub prev_event_xy: [i32; 2],
    pub prev_time: f64,
    pub curr_viewquat: Quat,
    pub nav_type: ViewOpsType,
    pub viewops_flag: u32,
    pub reverse: f32,
    pub axis_snap: bool,
    pub dyn_ofs: Vec3,
    pub use_dyn_ofs: bool,
    pub use_dyn_ofs_ortho_correction: bool,
}

impl ViewOpsData {
    pub fn new(view: RegionView3d, nav_type: ViewOpsType, event_xy: [i32; 2]) -> Self {
        let init = ViewOpsInit {
            ofs: view.ofs, ofs_lock: [0.0; 2], camdx: view.camdx, camdy: view.camdy,
            camzoom: view.camzoom, camroll: 0.0, cam_flip_x: false, dist: view.dist,
            quat: view.viewquat, persp: view.persp, view: view.view, view_axis_roll: 0,
            persp_with_auto_persp_applied: view.persp, event_xy,
            event_xy_offset: [0, 0], event_type: 0, zfac: 1.0,
            trackvec: [0.0; 3], mousevec: [0.0; 3],
        };
        Self { view, init, prev_event_xy: event_xy, prev_time: 0.0,
               curr_viewquat: view.viewquat, nav_type, viewops_flag: nav_type.flag,
               reverse: 1.0, axis_snap: false, dyn_ofs: [0.0; 3],
               use_dyn_ofs: false, use_dyn_ofs_ortho_correction: false }
    }
    /// Restore the captured state (operator cancel path).
    pub fn state_restore(&mut self) {
        self.view.ofs = self.init.ofs;
        self.view.dist = self.init.dist;
        self.view.viewquat = self.init.quat;
        self.view.persp = self.init.persp;
        self.view.view = self.init.view;
        self.view.camdx = self.init.camdx;
        self.view.camdy = self.init.camdy;
        self.view.camzoom = self.init.camzoom;
        self.curr_viewquat = self.init.quat;
    }
    pub fn state_backup(&mut self) {
        self.init.ofs = self.view.ofs;
        self.init.dist = self.view.dist;
        self.init.quat = self.view.viewquat;
        self.init.persp = self.view.persp;
        self.init.view = self.view.view;
    }
}

/// Poll predicates over stand-in context facts.
#[derive(Clone, Copy, Debug, Default)]
pub struct PollContext {
    pub has_view3d: bool,
    pub has_region: bool,
    pub location_locked: bool,
    pub rotation_locked: bool,
    pub zoom_locked: bool,
}
pub fn view3d_location_poll(c: &PollContext) -> bool {
    c.has_view3d && c.has_region && !c.location_locked
}
pub fn view3d_rotation_poll(c: &PollContext) -> bool {
    c.has_view3d && c.has_region && !c.rotation_locked
}
pub fn view3d_zoom_or_dolly_poll(c: &PollContext) -> bool {
    c.has_view3d && c.has_region && !c.zoom_locked
}
pub fn view3d_zoom_or_dolly_or_rotation_poll(c: &PollContext) -> bool {
    view3d_zoom_or_dolly_poll(c) || view3d_rotation_poll(c)
}

/// Trackball direction for a cursor position inside `rect` (x, y, w, h).
pub fn calctrackballvec(rect: [f32; 4], event_xy: [f32; 2]) -> Vec3 {
    let radius = V3D_OP_TRACKBALLSIZE;
    let t = radius / std::f32::consts::SQRT_2;
    let size = [rect[2].max(1.0), rect[3].max(1.0)];
    let size_min = size[0].min(size[1]);
    let aspect = [size_min / size[0], size_min / size[1]];
    let mut x = (2.0 * (event_xy[0] - rect[0]) / size[0] - 1.0) * aspect[0];
    let mut y = (2.0 * (event_xy[1] - rect[1]) / size[1] - 1.0) * aspect[1];
    let d = (x * x + y * y).sqrt();
    if d > radius { x *= radius / d; y *= radius / d; }
    let z = if d < t { (radius * radius - d * d).max(0.0).sqrt() } else { t * t / d.max(1e-9) };
    v_norm([x, y, z])
}

/// Offset correction so orbiting keeps `dyn_ofs` fixed on screen.
pub fn view3d_orbit_apply_dyn_ofs(ofs_old: Vec3, quat_old: Quat, quat_new: Quat, dyn_ofs: Vec3) -> Vec3 {
    let rel = v_sub(ofs_old, dyn_ofs);
    let inv_old = [quat_old[0], -quat_old[1], -quat_old[2], -quat_old[3]];
    let local = q_rotate(inv_old, rel);
    v_add(dyn_ofs, q_rotate(quat_new, local))
}

/// Property definitions produced by the common-properties helper.
pub fn view3d_operator_properties_common(flag: u32) -> Vec<PropertyDef> {
    let mut props = Vec::new();
    if flag & op_prop::MOUSE_CO != 0 {
        props.push(PropertyDef { identifier: "mx", label: "Region Position X", kind: "int",
                                 items: &[], skip_save: false, hidden: true });
        props.push(PropertyDef { identifier: "my", label: "Region Position Y", kind: "int",
                                 items: &[], skip_save: false, hidden: true });
    }
    if flag & op_prop::DELTA != 0 {
        props.push(PropertyDef::simple("delta", "Delta", "int"));
    }
    if flag & op_prop::USE_ALL_REGIONS != 0 {
        props.push(PropertyDef { identifier: "use_all_regions", label: "All Regions",
                                 kind: "bool", items: &[], skip_save: true, hidden: false });
    }
    if flag & op_prop::USE_MOUSE_INIT != 0 {
        props.push(PropertyDef::simple("use_cursor_init", "Use Cursor Init", "bool"));
    }
    props
}

/// Parameters for a smooth-view transition (pointer fields become options).
#[derive(Clone, Copy, Debug, Default)]
pub struct SmoothParams {
    pub camera_old: Option<u64>,
    pub camera: Option<u64>,
    pub ofs: Option<Vec3>,
    pub quat: Option<Quat>,
    pub dist: Option<f32>,
    pub lens: Option<f32>,
    pub dyn_ofs: Option<Vec3>,
    pub undo_str: Option<&'static str>,
    pub undo_grouped: bool,
}

/// Operator idnames declared by this header, in declaration order.
pub const DECLARED_OPERATORS: &[&str] = &[
    "VIEW3D_OT_dolly", "VIEW3D_OT_fly", "VIEW3D_OT_move",
    "VIEW3D_OT_ndof_orbit", "VIEW3D_OT_ndof_orbit_zoom", "VIEW3D_OT_ndof_pan",
    "VIEW3D_OT_ndof_all", "VIEW3D_OT_view_roll", "VIEW3D_OT_rotate",
    "VIEW3D_OT_smoothview", "VIEW3D_OT_view_all", "VIEW3D_OT_view_selected",
    "VIEW3D_OT_view_axis", "VIEW3D_OT_view_camera", "VIEW3D_OT_view_orbit",
    "VIEW3D_OT_view_pan", "VIEW3D_OT_zoom", "VIEW3D_OT_walk",
    "VIEW3D_OT_zoom_border", "VIEW3D_OT_view_center_cursor",
    "VIEW3D_OT_view_center_pick",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trackball_center_faces_viewer() {
        let v = calctrackballvec([0.0, 0.0, 100.0, 100.0], [50.0, 50.0]);
        assert!(v[2] > 0.99);
    }
    #[test]
    fn common_props_follow_flags() {
        let p = view3d_operator_properties_common(op_prop::MOUSE_CO | op_prop::DELTA);
        assert_eq!(p.len(), 3);
        assert_eq!(p[2].identifier, "delta");
    }
    #[test]
    fn restore_round_trip() {
        let nav = ViewOpsType { flag: 0, idname: "VIEW3D_OT_move", poll_fn: None,
                                init_fn: None, apply_fn: None };
        let mut vod = ViewOpsData::new(RegionView3d::default(), nav, [1, 2]);
        vod.view.ofs = [9.0; 3];
        vod.state_restore();
        assert_eq!(vod.view.ofs, [0.0; 3]);
    }
}
