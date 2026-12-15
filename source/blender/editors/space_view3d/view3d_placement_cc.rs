//! Interactive primitive placement (`VIEW3D_OT_interactive_add`) and placement gizmo group.
//!
//! Self-contained Rust equivalent over local stand-in types: operator
//! definition tables mirror the upstream registration, and the navigation
//! math is implemented directly. Window-manager, depsgraph and GPU
//! integration are represented by the stand-ins named in `STATUS`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_placement.cc";
pub const ORIGINAL_LINES: u32 = 1449;
pub const STATUS: &str = "written-partial: modal event loop, GPU preview drawing, scene snapping queries and primitive creation operators omitted (placement geometry/state provided)";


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
    EnumItem { value: 0, identifier: "SNAP_ON", label: "Snap On" },
    EnumItem { value: 1, identifier: "SNAP_OFF", label: "Snap Off" },
    EnumItem { value: 2, identifier: "FIXED_ASPECT_ON", label: "Fixed Aspect On" },
    EnumItem { value: 3, identifier: "FIXED_ASPECT_OFF", label: "Fixed Aspect Off" },
    EnumItem { value: 4, identifier: "PIVOT_CENTER_ON", label: "Pivot Center On" },
    EnumItem { value: 5, identifier: "PIVOT_CENTER_OFF", label: "Pivot Center Off" },
];
pub const PRIMITIVE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "CUBE", label: "Cube" },
    EnumItem { value: 1, identifier: "CYLINDER", label: "Cylinder" },
    EnumItem { value: 2, identifier: "CONE", label: "Cone" },
    EnumItem { value: 3, identifier: "SPHERE_UV", label: "UV Sphere" },
    EnumItem { value: 4, identifier: "SPHERE_ICO", label: "ICO Sphere" },
    EnumItem { value: 5, identifier: "SPHERE_QUAD", label: "Quad Sphere" },
];
pub const ORIGIN_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "EDGE", label: "Edge" },
    EnumItem { value: 1, identifier: "CENTER", label: "Center" },
];
pub const ASPECT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "FREE", label: "Free" },
    EnumItem { value: 1, identifier: "FIXED", label: "Fixed" },
];
pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef { identifier: "primitive_type", label: "Primitive", kind: "enum",
                  items: PRIMITIVE_ITEMS, skip_save: true, hidden: false },
    PropertyDef { identifier: "plane_origin_base", label: "Origin", kind: "enum",
                  items: ORIGIN_ITEMS, skip_save: true, hidden: false },
    PropertyDef { identifier: "plane_origin_depth", label: "Origin", kind: "enum",
                  items: ORIGIN_ITEMS, skip_save: true, hidden: false },
    PropertyDef { identifier: "plane_aspect_base", label: "Aspect", kind: "enum",
                  items: ASPECT_ITEMS, skip_save: true, hidden: false },
    PropertyDef { identifier: "plane_aspect_depth", label: "Aspect", kind: "enum",
                  items: ASPECT_ITEMS, skip_save: true, hidden: false },
    PropertyDef { identifier: "wait_for_input", label: "Wait for Input", kind: "bool",
                  items: &[], skip_save: true, hidden: true },
];

pub fn operator_def() -> OperatorDef {
    OperatorDef { name: "Add Primitive Object", idname: "VIEW3D_OT_interactive_add",
                  description: "Interactively add an object",
                  poll: "view3d_interactive_add_poll", flags: &[],
                  properties: PROPERTIES, modal_items: MODAL_ITEMS }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimType { Cube, Cylinder, Cone, SphereUv, SphereIco, SphereQuad }
impl PrimType {
    pub fn from_identifier(id: &str) -> Option<Self> {
        match id {
            "CUBE" => Some(Self::Cube), "CYLINDER" => Some(Self::Cylinder),
            "CONE" => Some(Self::Cone), "SPHERE_UV" => Some(Self::SphereUv),
            "SPHERE_ICO" => Some(Self::SphereIco), "SPHERE_QUAD" => Some(Self::SphereQuad),
            _ => None,
        }
    }
    pub fn is_sphere(self) -> bool {
        matches!(self, Self::SphereUv | Self::SphereIco | Self::SphereQuad)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceOrigin { Edge, Center }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceAspect { Free, Fixed }
/// Placement proceeds in two steps: base plane, then depth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepIndex { Base, Depth }

/// One placement step's rectangle corners in world space.
#[derive(Clone, Copy, Debug)]
pub struct PlaceStep {
    pub co_src: Vec3,
    pub co_dst: Vec3,
    pub quad: [Vec3; 4],
}

/// Interactive placement session state.
#[derive(Clone, Copy, Debug)]
pub struct InteractivePlaceData {
    pub prim_type: PrimType,
    pub origin: [PlaceOrigin; 2],
    pub aspect: [PlaceAspect; 2],
    pub step: StepIndex,
    pub snap: bool,
    pub fixed_aspect: bool,
    pub pivot_center: bool,
    /// Orientation basis columns (x, y, z axes of the placement plane).
    pub matrix_orient: [Vec3; 3],
    pub steps: [PlaceStep; 2],
    pub is_snap_found: bool,
    pub snap_point: Vec3,
}

impl InteractivePlaceData {
    pub fn new(prim_type: PrimType) -> Self {
        let empty = PlaceStep { co_src: [0.0; 3], co_dst: [0.0; 3], quad: [[0.0; 3]; 4] };
        Self { prim_type, origin: [PlaceOrigin::Edge; 2], aspect: [PlaceAspect::Free; 2],
               step: StepIndex::Base, snap: false, fixed_aspect: false,
               pivot_center: false,
               matrix_orient: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
               steps: [empty; 2], is_snap_found: false, snap_point: [0.0; 3] }
    }

    fn step_index(&self) -> usize {
        match self.step { StepIndex::Base => 0, StepIndex::Depth => 1 }
    }

    /// Begin a step at `co` (already snapped/projected by the caller).
    pub fn begin_step(&mut self, co: Vec3) {
        let i = self.step_index();
        self.steps[i].co_src = co;
        self.steps[i].co_dst = co;
        self.update_quad();
    }

    /// Update the current step's drag point, applying aspect/snap rules.
    pub fn update_step(&mut self, co: Vec3, snap_increment: Option<f32>) {
        let i = self.step_index();
        let mut dst = co;
        if self.snap {
            if let Some(inc) = snap_increment {
                dst = snap_to_increment(dst, self.steps[i].co_src, inc);
            }
        }
        if self.fixed_aspect || self.aspect[i] == PlaceAspect::Fixed {
            dst = fix_aspect(self.steps[i].co_src, dst, self.matrix_orient);
        }
        self.steps[i].co_dst = dst;
        self.update_quad();
    }

    fn update_quad(&mut self) {
        let i = self.step_index();
        let src = self.steps[i].co_src;
        let dst = self.steps[i].co_dst;
        let (a, b) = if self.origin[i] == PlaceOrigin::Center || self.pivot_center {
            (v_sub(src, v_sub(dst, src)), dst)
        } else { (src, dst) };
        // Rectangle spanned in the orientation plane through a..b.
        let d = v_sub(b, a);
        let du = v_scale(self.matrix_orient[0], v_dot(d, self.matrix_orient[0]));
        let dv = v_scale(self.matrix_orient[1], v_dot(d, self.matrix_orient[1]));
        self.steps[i].quad = [a, v_add(a, du), v_add(a, v_add(du, dv)), v_add(a, dv)];
    }

    /// Confirm the current step; returns true when placement is complete.
    pub fn confirm_step(&mut self) -> bool {
        match self.step {
            StepIndex::Base => {
                self.step = StepIndex::Depth;
                let base = self.steps[0].co_dst;
                self.begin_step(base);
                false
            }
            StepIndex::Depth => true,
        }
    }

    /// Resulting primitive transform: center and signed extents.
    pub fn result(&self) -> (Vec3, Vec3) {
        let base = self.steps[0];
        let center_xy = v_scale(v_add(base.quad[0], base.quad[2]), 0.5);
        let depth = v_dot(v_sub(self.steps[1].co_dst, self.steps[1].co_src),
                          self.matrix_orient[2]);
        let center = v_add(center_xy, v_scale(self.matrix_orient[2], depth * 0.5));
        let size = [
            v_dot(v_sub(base.quad[1], base.quad[0]), self.matrix_orient[0]).abs(),
            v_dot(v_sub(base.quad[3], base.quad[0]), self.matrix_orient[1]).abs(),
            depth.abs(),
        ];
        (center, size)
    }

    pub fn modal(&mut self, identifier: &str) -> OpStatus {
        match identifier {
            "SNAP_ON" => { self.snap = true; OpStatus::RunningModal }
            "SNAP_OFF" => { self.snap = false; OpStatus::RunningModal }
            "FIXED_ASPECT_ON" => { self.fixed_aspect = true; OpStatus::RunningModal }
            "FIXED_ASPECT_OFF" => { self.fixed_aspect = false; OpStatus::RunningModal }
            "PIVOT_CENTER_ON" => { self.pivot_center = true; OpStatus::RunningModal }
            "PIVOT_CENTER_OFF" => { self.pivot_center = false; OpStatus::RunningModal }
            _ => OpStatus::PassThrough,
        }
    }

    pub fn status_text(&self) -> String {
        let (_, size) = self.result();
        format!("Size: {:.3} x {:.3} x {:.3}", size[0], size[1], size[2])
    }
}

/// Snap `co` relative to `origin` onto a multiple of `increment`.
pub fn snap_to_increment(co: Vec3, origin: Vec3, increment: f32) -> Vec3 {
    if increment <= 0.0 { return co; }
    let rel = v_sub(co, origin);
    let snapped = [
        (rel[0] / increment).round() * increment,
        (rel[1] / increment).round() * increment,
        (rel[2] / increment).round() * increment,
    ];
    v_add(origin, snapped)
}

/// Force the in-plane extents of `dst` to a 1:1 aspect around `src`.
pub fn fix_aspect(src: Vec3, dst: Vec3, orient: [Vec3; 3]) -> Vec3 {
    let d = v_sub(dst, src);
    let u = v_dot(d, orient[0]);
    let v = v_dot(d, orient[1]);
    let m = u.abs().max(v.abs());
    let su = if u < 0.0 { -m } else { m };
    let sv = if v < 0.0 { -m } else { m };
    v_add(src, v_add(v_add(v_scale(orient[0], su), v_scale(orient[1], sv)),
                     v_scale(orient[2], v_dot(d, orient[2]))))
}

/// Poll: object or edit-mesh mode with an active view.
pub fn interactive_add_poll(mode: &str, has_view: bool) -> bool {
    has_view && matches!(mode, "OBJECT" | "EDIT_MESH")
}

/// Placement gizmo group registration.
pub const GIZMO_GROUP_IDNAME: &str = "VIEW3D_GGT_placement";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_step_placement() {
        let mut data = InteractivePlaceData::new(PrimType::Cube);
        data.begin_step([0.0, 0.0, 0.0]);
        data.update_step([2.0, 3.0, 0.0], None);
        assert!(!data.confirm_step());
        data.update_step([2.0, 3.0, 4.0], None);
        assert!(data.confirm_step());
        let (center, size) = data.result();
        assert!((size[0] - 2.0).abs() < 1e-5);
        assert!((size[2] - 4.0).abs() < 1e-5);
        assert!((center[0] - 1.0).abs() < 1e-5);
    }
    #[test]
    fn snap_rounds_to_increment() {
        let p = snap_to_increment([1.24, 0.0, 0.0], [0.0; 3], 0.5);
        assert!((p[0] - 1.0).abs() < 1e-6);
    }
}
