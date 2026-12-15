//! Frame All / Frame Selected operators.
//!
//! Self-contained Rust equivalent over local stand-in types: operator
//! definition tables mirror the upstream registration, and the navigation
//! math is implemented directly. Window-manager, depsgraph and GPU
//! integration are represented by the stand-ins named in `STATUS`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_navigate_view_all.cc";
pub const ORIGINAL_LINES: u32 = 575;
pub const STATUS: &str = "written-partial: depsgraph object iteration, edit-mode bounds and multi-region dispatch omitted (bounds/framing math provided)";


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

pub const USE_ALL_REGIONS: PropertyDef = PropertyDef {
    identifier: "use_all_regions", label: "All Regions", kind: "bool",
    items: &[], skip_save: true, hidden: false,
};
pub const CENTER_PROP: PropertyDef = PropertyDef::simple("center", "Center", "bool");

pub fn view_all_operator_def() -> OperatorDef {
    OperatorDef { name: "Frame All", idname: "VIEW3D_OT_view_all",
                  description: "View all objects in scene",
                  poll: "ED_operator_region_view3d_active", flags: &[],
                  properties: &[USE_ALL_REGIONS, CENTER_PROP], modal_items: &[] }
}
pub fn view_selected_operator_def() -> OperatorDef {
    OperatorDef { name: "Frame Selected", idname: "VIEW3D_OT_view_selected",
                  description: "Move the view to the selection center",
                  poll: "view3d_zoom_or_dolly_poll", flags: &[],
                  properties: &[USE_ALL_REGIONS], modal_items: &[] }
}

/// Axis-aligned bounds accumulated from object corner points.
#[derive(Clone, Copy, Debug)]
pub struct Bounds { pub min: Vec3, pub max: Vec3 }
impl Bounds {
    pub fn from_point(p: Vec3) -> Self { Self { min: p, max: p } }
    pub fn include(&mut self, p: Vec3) {
        for i in 0..3 {
            self.min[i] = self.min[i].min(p[i]);
            self.max[i] = self.max[i].max(p[i]);
        }
    }
    pub fn include_bounds(&mut self, other: Bounds) {
        self.include(other.min);
        self.include(other.max);
    }
    pub fn center(&self) -> Vec3 { v_scale(v_add(self.min, self.max), 0.5) }
    pub fn size(&self) -> Vec3 { v_sub(self.max, self.min) }
    pub fn radius(&self) -> f32 { v_len(self.size()) * 0.5 }
    pub fn contains(&self, p: Vec3, margin: f32) -> bool {
        (0..3).all(|i| p[i] >= self.min[i] - margin && p[i] <= self.max[i] + margin)
    }
}

/// One scene object reduced to what framing needs.
#[derive(Clone, Copy, Debug)]
pub struct FrameObject {
    pub bounds: Bounds,
    pub selected: bool,
    pub visible: bool,
    /// Cameras/lights with no geometry are skipped unless selected.
    pub has_geometry: bool,
}

pub fn object_skip_minmax(obj: &FrameObject, only_selected: bool) -> bool {
    if !obj.visible { return true; }
    if only_selected && !obj.selected { return true; }
    !obj.has_geometry && !obj.selected
}

pub fn calc_minmax(objects: &[FrameObject], only_selected: bool) -> Option<Bounds> {
    let mut acc: Option<Bounds> = None;
    for obj in objects {
        if object_skip_minmax(obj, only_selected) { continue; }
        match &mut acc {
            None => acc = Some(obj.bounds),
            Some(b) => b.include_bounds(obj.bounds),
        }
    }
    acc
}

/// Frame `bounds`: move the offset to its center and fit the distance to
/// the bounding sphere for the given vertical field of view (radians).
pub fn view_from_minmax(view: &mut RegionView3d, bounds: Bounds, do_zoom: bool, fov_y: f32) {
    view.ofs = bounds.center();
    if do_zoom {
        let radius = bounds.radius().max(1e-4);
        let half = (fov_y * 0.5).clamp(1e-4, 1.5);
        view.dist = (radius / half.sin()).clamp(0.01, 1.0e6);
    }
    if view.view.is_axis() { view.view = ViewAxis::User; }
}

/// Frame All: every visible object; `center` keeps the current distance.
pub fn view_all_exec(view: &mut RegionView3d, objects: &[FrameObject], center: bool, fov_y: f32) -> OpStatus {
    match calc_minmax(objects, false) {
        Some(bounds) => { view_from_minmax(view, bounds, !center, fov_y); OpStatus::Finished }
        None => OpStatus::Finished,
    }
}

/// Frame Selected: selected objects only; no selection is a no-op finish.
pub fn view_selected_exec(view: &mut RegionView3d, objects: &[FrameObject], fov_y: f32) -> OpStatus {
    match calc_minmax(objects, true) {
        Some(bounds) => { view_from_minmax(view, bounds, true, fov_y); OpStatus::Finished }
        None => OpStatus::Finished,
    }
}

/// Whether `point` lies inside the selected bounds grown by `scale_margin`.
pub fn point_in_selected_bounds(objects: &[FrameObject], point: Vec3, scale_margin: f32) -> bool {
    match calc_minmax(objects, true) {
        Some(b) => b.contains(point, b.radius() * scale_margin),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn obj(min: Vec3, max: Vec3, selected: bool) -> FrameObject {
        FrameObject { bounds: Bounds { min, max }, selected, visible: true, has_geometry: true }
    }
    #[test]
    fn frames_selection_center() {
        let objs = [obj([0.0; 3], [2.0; 3], true), obj([100.0; 3], [102.0; 3], false)];
        let mut view = RegionView3d::default();
        view_selected_exec(&mut view, &objs, 1.0);
        assert_eq!(view.ofs, [1.0; 3]);
        assert!(view.dist > 1.0);
    }
    #[test]
    fn empty_scene_is_noop() {
        let mut view = RegionView3d::default();
        assert_eq!(view_all_exec(&mut view, &[], false, 1.0), OpStatus::Finished);
        assert_eq!(view.ofs, [0.0; 3]);
    }
}
