//! Knife Topology Tool (`MESH_OT_knife_tool`), mirroring
//! `editmesh_knife.cc` (the largest editor file): click points snap to
//! verts/edges/faces, segments between them become cut edges, angle
//! snapping (screen/relative) and measurements guide placement, Enter
//! finalises the cuts into the mesh. Implemented here: the knife
//! vert/edge graph, snapping math, angle snapping, measurement,
//! undo frames, modal state machine, ray-triangle hit, and the
//! point-in-polygon utility used by knife-project. Omitted (named in
//! STATUS): BVH raycast over looptris, viewport drawing, and the
//! final BMesh cut application.

pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_knife.cc";
pub const ORIGINAL_LINES: u32 = 4927;
pub const STATUS: &str = "written-partial: BVH raycast/looptri cage handling, viewport drawing (lines/angles/distances), and final BMesh cut application omitted; graph, snapping, angle-snap, measurement, undo and modal logic implemented";

pub const KMAXDIST: f32 = 10.0; // * UI_SCALE_FAC
pub const KNIFE_FLT_EPS: f32 = 0.00001;
pub const KNIFE_FLT_EPS_SQUARED: f32 = KNIFE_FLT_EPS * KNIFE_FLT_EPS;
pub const KNIFE_FLT_EPSBIG: f32 = 0.0005;
pub const KNIFE_FLT_EPS_PX_VERT: f32 = 0.5;
pub const KNIFE_FLT_EPS_PX_EDGE: f32 = 0.05;
pub const KNIFE_FLT_EPS_PX_FACE: f32 = 0.05;
pub const KNIFE_DEFAULT_ANGLE_SNAPPING_INCREMENT: f32 = 30.0; // degrees
pub const KNIFE_MIN_ANGLE_SNAPPING_INCREMENT: f32 = 0.0;
pub const KNIFE_MAX_ANGLE_SNAPPING_INCREMENT: f32 = 180.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled, RunningModal }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KnifeMode { #[default] Idle, Dragging, Connect, Panning }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Measurement { #[default] None, Both, Distance, Angle }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AngleSnapping { #[default] None, Screen, Relative }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KnifeProps {
    pub use_occlude_geometry: bool, pub only_selected: bool, pub xray: bool,
    pub visible_measurements: Measurement, pub angle_snapping: AngleSnapping,
    pub angle_snapping_increment: f32, // radians
    pub wait_for_input: bool,
}
impl Default for KnifeProps {
    fn default() -> Self { Self { use_occlude_geometry: true,
        only_selected: false, xray: true,
        visible_measurements: Measurement::None,
        angle_snapping: AngleSnapping::None,
        angle_snapping_increment:
            KNIFE_DEFAULT_ANGLE_SNAPPING_INCREMENT.to_radians(),
        wait_for_input: true } }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub fn add(self, o: Self) -> Self {
        Self([self.0[0] + o.0[0], self.0[1] + o.0[1], self.0[2] + o.0[2]])
    }
    pub fn sub(self, o: Self) -> Self {
        Self([self.0[0] - o.0[0], self.0[1] - o.0[1], self.0[2] - o.0[2]])
    }
    pub fn scale(self, s: f32) -> Self { Self([self.0[0] * s, self.0[1] * s, self.0[2] * s]) }
    pub fn dot(self, o: Self) -> f32 { self.0.iter().zip(o.0).map(|(a, b)| a * b).sum() }
    pub fn cross(self, o: Self) -> Self {
        Self([self.0[1] * o.0[2] - self.0[2] * o.0[1],
              self.0[2] * o.0[0] - self.0[0] * o.0[2],
              self.0[0] * o.0[1] - self.0[1] * o.0[0]])
    }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.len(); if l > 0.0 { self.scale(1.0 / l) } else { self }
    }
    pub fn lerp(self, o: Self, t: f32) -> Self { self.add(o.sub(self).scale(t)) }
    pub fn dist(self, o: Self) -> f32 { self.sub(o).len() }
}

/// What a knife vert is bound to in the source mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KnifeBinding {
    Free,                 // inside a face, unbound
    Vert(usize),          // snapped to a mesh vert
    Edge(usize, f32),     // snapped to a mesh edge at factor
    Face(usize),          // on a face
}

#[derive(Clone, Debug)]
pub struct KnifeVert {
    pub co: Vec3, pub binding: KnifeBinding,
    pub is_dragging: bool, pub edges: Vec<usize>,
}
#[derive(Clone, Debug)]
pub struct KnifeEdge { pub v1: usize, pub v2: usize, pub is_cut: bool }

#[derive(Clone, Copy, Debug)]
pub struct KnifeLineHit {
    pub dist_px: f32, pub binding: KnifeBinding, pub co: Vec3,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct KnifeMeasureData {
    pub distance: f32, pub angle_deg: f32, pub show_distance: bool,
    pub show_angle: bool,
}

/// Snapshot for Ctrl-Z inside the modal (`KnifeUndoFrame`).
#[derive(Clone, Debug, Default)]
pub struct KnifeUndoFrame {
    pub verts_len: usize, pub edges_len: usize, pub mode: KnifeMode,
}

#[derive(Clone, Debug, Default)]
pub struct KnifeToolOpData {
    pub props: KnifeProps, pub mode: KnifeMode,
    pub verts: Vec<KnifeVert>, pub edges: Vec<KnifeEdge>,
    pub undo_stack: Vec<KnifeUndoFrame>,
    pub curr_vert: Option<usize>, pub prev_vert: Option<usize>,
    pub mouse_co: Vec3, pub mouse_binding: KnifeBinding,
    pub angle_snapping_active: bool, pub constrain_angle: bool,
    pub ignore_vert_snapping: bool, pub is_cut_through: bool,
    pub is_angle_snapping: bool, pub is_orientation_locking: bool,
    pub num_input: Option<f32>, pub header: String,
}
impl Default for KnifeBinding { fn default() -> Self { KnifeBinding::Free } }

impl KnifeToolOpData {
    pub fn new(props: KnifeProps) -> Self {
        Self { props, ..Default::default() }
    }
    fn push_undo(&mut self) {
        self.undo_stack.push(KnifeUndoFrame {
            verts_len: self.verts.len(), edges_len: self.edges.len(),
            mode: self.mode });
    }
    /// Undo one placed point/segment.
    pub fn undo(&mut self) -> bool {
        let Some(frame) = self.undo_stack.pop() else { return false };
        self.verts.truncate(frame.verts_len);
        self.edges.truncate(frame.edges_len);
        self.mode = frame.mode;
        self.curr_vert = self.verts.len().checked_sub(1);
        self.prev_vert = self.verts.len().checked_sub(2);
        true
    }
    fn add_vert(&mut self, co: Vec3, binding: KnifeBinding) -> usize {
        self.verts.push(KnifeVert { co, binding, is_dragging: false, edges: Vec::new() });
        self.verts.len() - 1
    }
    fn add_edge(&mut self, v1: usize, v2: usize) -> usize {
        self.edges.push(KnifeEdge { v1, v2, is_cut: true });
        let e = self.edges.len() - 1;
        self.verts[v1].edges.push(e);
        self.verts[v2].edges.push(e);
        e
    }
    /// Place a cut point: connects to the previous point. Returns the
    /// new vert index; duplicate points (within eps) are merged.
    pub fn place_point(&mut self, co: Vec3, binding: KnifeBinding) -> usize {
        if let Some(prev) = self.curr_vert {
            if self.verts[prev].co.dist(co) < KNIFE_FLT_EPSBIG {
                return prev;
            }
        }
        self.push_undo();
        let v = self.add_vert(co, binding);
        if let Some(prev) = self.curr_vert {
            if self.mode != KnifeMode::Idle || !self.edges.is_empty() {
                self.add_edge(prev, v);
            }
        }
        self.prev_vert = self.curr_vert;
        self.curr_vert = Some(v);
        self.mode = KnifeMode::Dragging;
        v
    }
    /// Close the cut loop back to the first point (connect mode).
    pub fn connect_to_first(&mut self) -> bool {
        if self.verts.len() < 3 { return false; }
        let (first, last) = (0, self.verts.len() - 1);
        if self.edges.iter().any(|e| (e.v1 == first && e.v2 == last)
            || (e.v1 == last && e.v2 == first)) { return false; }
        self.push_undo();
        self.add_edge(last, first);
        self.mode = KnifeMode::Connect;
        true
    }
    pub fn total_cut_length(&self) -> f32 {
        self.edges.iter().map(|e| self.verts[e.v1].co.dist(self.verts[e.v2].co)).sum()
    }
    /// Measurement for the segment being dragged (prev -> mouse).
    pub fn measure(&self) -> KnifeMeasureData {
        let show_distance = matches!(self.props.visible_measurements,
            Measurement::Both | Measurement::Distance);
        let show_angle = matches!(self.props.visible_measurements,
            Measurement::Both | Measurement::Angle);
        let Some(curr) = self.curr_vert else {
            return KnifeMeasureData { show_distance, show_angle, ..Default::default() };
        };
        let a = self.verts[curr].co;
        let distance = a.dist(self.mouse_co);
        let angle_deg = match self.prev_vert {
            Some(prev) => angle_between(self.verts[prev].co.sub(a),
                self.mouse_co.sub(a)).to_degrees(),
            None => 0.0,
        };
        KnifeMeasureData { distance, angle_deg, show_distance, show_angle }
    }
    pub fn update_header(&mut self) {
        let m = self.measure();
        self.header = format!(
            "Knife: Enter confirm, Esc cancel, Ctrl snap invert, C cut-through {}, \
             A angle snap {}, distance {:.4}, angle {:.1}°",
            on_off(self.is_cut_through), on_off(self.is_angle_snapping),
            m.distance, m.angle_deg);
    }
}
fn on_off(b: bool) -> &'static str { if b { "On" } else { "Off" } }

pub fn angle_between(a: Vec3, b: Vec3) -> f32 {
    let (la, lb) = (a.len(), b.len());
    if la == 0.0 || lb == 0.0 { return 0.0; }
    (a.dot(b) / (la * lb)).clamp(-1.0, 1.0).acos()
}

/// Snap a screen-space direction to the nearest increment multiple
/// (screen angle snapping); increment <= 0 disables.
pub fn snap_angle_screen(dir: [f32; 2], increment_rad: f32) -> [f32; 2] {
    let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
    if len == 0.0 || increment_rad <= 0.0 { return dir; }
    let ang = dir[1].atan2(dir[0]);
    let snapped = (ang / increment_rad).round() * increment_rad;
    [len * snapped.cos(), len * snapped.sin()]
}

/// Relative angle snapping: rotate `dir` (in the plane with normal
/// `n`) so its angle to `reference` is an increment multiple.
pub fn snap_angle_relative(reference: Vec3, dir: Vec3, normal: Vec3,
    increment_rad: f32) -> Vec3 {
    let len = dir.len();
    if len == 0.0 || increment_rad <= 0.0 { return dir; }
    let r = reference.normalized();
    let n = normal.normalized();
    let side = n.cross(r).normalized();
    let x = dir.dot(r);
    let y = dir.dot(side);
    let ang = y.atan2(x);
    let snapped = (ang / increment_rad).round() * increment_rad;
    r.scale(len * snapped.cos()).add(side.scale(len * snapped.sin()))
        .add(n.scale(dir.dot(n)))
}

/// Closest point on segment a-b to p, with factor.
pub fn closest_on_segment(p: Vec3, a: Vec3, b: Vec3) -> (Vec3, f32) {
    let ab = b.sub(a);
    let denom = ab.dot(ab);
    if denom == 0.0 { return (a, 0.0); }
    let t = (p.sub(a).dot(ab) / denom).clamp(0.0, 1.0);
    (a.lerp(b, t), t)
}

/// Snapping decision from screen-space distances (pixels): verts win
/// over edges over faces, each within its epsilon band scaled by
/// KMAXDIST; Ctrl (`ignore_vert_snapping`) skips vert snapping.
pub fn resolve_snap(vert_hit: Option<KnifeLineHit>, edge_hit: Option<KnifeLineHit>,
    face_hit: Option<KnifeLineHit>, ignore_vert_snapping: bool,
    ui_scale: f32) -> Option<KnifeLineHit> {
    let max_dist = KMAXDIST * ui_scale;
    if !ignore_vert_snapping {
        if let Some(h) = vert_hit {
            if h.dist_px <= max_dist { return Some(h); }
        }
    }
    if let Some(h) = edge_hit {
        if h.dist_px <= max_dist { return Some(h); }
    }
    face_hit
}

/// Möller–Trumbore ray/triangle; returns (t, barycentric u, v).
pub fn ray_triangle(origin: Vec3, dir: Vec3, tri: [Vec3; 3])
    -> Option<(f32, f32, f32)> {
    let e1 = tri[1].sub(tri[0]);
    let e2 = tri[2].sub(tri[0]);
    let p = dir.cross(e2);
    let det = e1.dot(p);
    if det.abs() < KNIFE_FLT_EPS { return None; }
    let inv = 1.0 / det;
    let tvec = origin.sub(tri[0]);
    let u = tvec.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) { return None; }
    let q = tvec.cross(e1);
    let v = dir.dot(q) * inv;
    if v < 0.0 || u + v > 1.0 { return None; }
    let t = e2.dot(q) * inv;
    if t < KNIFE_FLT_EPS { return None; }
    Some((t, u, v))
}

/// `edbm_mesh_knife_point_isect`: even-odd crossings of screen polys.
pub fn knife_point_isect(polys: &[Vec<[f32; 2]>], cent_ss: [f32; 2]) -> bool {
    let mut isect = 0;
    for poly in polys {
        let n = poly.len();
        if n < 2 { continue; }
        let mut j = n - 1;
        for i in 0..n {
            let (xi, yi) = (poly[i][0], poly[i][1]);
            let (xj, yj) = (poly[j][0], poly[j][1]);
            if (yi > cent_ss[1]) != (yj > cent_ss[1]) {
                let x = xi + (cent_ss[1] - yi) / (yj - yi) * (xj - xi);
                if cent_ss[0] < x { isect += 1; }
            }
            j = i;
        }
    }
    isect % 2 == 1
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KnifeEvent {
    MouseMove(Vec3, KnifeBinding),
    PlacePoint,          // LMB
    Confirm,             // Enter / Space
    Cancel,              // Esc / RMB with no points
    UndoPoint,           // Ctrl-Z / RMB with points
    ToggleCutThrough,    // C
    ToggleAngleSnap,     // A
    ToggleOrientationLock, // S? (axis locking in upstream keymap)
    Connect,             // double-click / close loop
    Pan(bool),
}

pub fn knifetool_modal(data: &mut KnifeToolOpData, event: KnifeEvent)
    -> OperatorStatus {
    match event {
        KnifeEvent::MouseMove(co, binding) => {
            data.mouse_co = co;
            data.mouse_binding = binding;
            data.update_header();
            OperatorStatus::RunningModal
        }
        KnifeEvent::PlacePoint => {
            data.place_point(data.mouse_co, data.mouse_binding);
            data.update_header();
            OperatorStatus::RunningModal
        }
        KnifeEvent::Confirm => {
            if data.edges.is_empty() { OperatorStatus::Cancelled }
            else { OperatorStatus::Finished }
        }
        KnifeEvent::Cancel => OperatorStatus::Cancelled,
        KnifeEvent::UndoPoint => {
            if data.undo() { OperatorStatus::RunningModal }
            else { OperatorStatus::Cancelled }
        }
        KnifeEvent::ToggleCutThrough => {
            data.is_cut_through = !data.is_cut_through;
            data.update_header();
            OperatorStatus::RunningModal
        }
        KnifeEvent::ToggleAngleSnap => {
            data.is_angle_snapping = !data.is_angle_snapping;
            data.angle_snapping_active = data.is_angle_snapping;
            data.update_header();
            OperatorStatus::RunningModal
        }
        KnifeEvent::ToggleOrientationLock => {
            data.is_orientation_locking = !data.is_orientation_locking;
            OperatorStatus::RunningModal
        }
        KnifeEvent::Connect => {
            data.connect_to_first();
            OperatorStatus::RunningModal
        }
        KnifeEvent::Pan(active) => {
            data.mode = if active { KnifeMode::Panning } else { KnifeMode::Dragging };
            OperatorStatus::RunningModal
        }
    }
}

/// Modal keymap items (`Knife Tool Modal Map`), name -> action.
pub const KNIFE_MODAL_KEYMAP: &[(&str, &str)] = &[
    ("Confirm", "RET / SPACE / LMB double-click"),
    ("Cancel", "ESC"),
    ("Undo", "CTRL+Z / RMB"),
    ("Cut Through Toggle", "C"),
    ("Angle Snapping Toggle", "A"),
    ("Orientation Locking", "S"),
    ("Snap Invert", "CTRL (hold)"),
    ("Pan View", "MMB"),
    ("New Cut", "E"),
];

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef { pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub poll: &'static str, pub flags: &'static str,
    pub props: &'static str }
pub const MESH_OT_KNIFE_TOOL: OperatorDef = OperatorDef {
    name: "Knife Topology Tool", idname: "MESH_OT_knife_tool",
    description: "Cut new topology", poll: "ED_operator_editmesh_view3d",
    flags: "REGISTER|UNDO|BLOCKING",
    props: "use_occlude_geometry bool default true; only_selected bool; xray bool default true; visible_measurements NONE/BOTH/DISTANCE/ANGLE default NONE; angle_snapping NONE/SCREEN/RELATIVE default NONE; angle_snapping_increment angle default 30deg range 0..180deg; wait_for_input bool hidden skip_save default true" };

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn place_connect_undo() {
        let mut d = KnifeToolOpData::new(KnifeProps::default());
        d.place_point(Vec3([0.0, 0.0, 0.0]), KnifeBinding::Vert(0));
        d.place_point(Vec3([1.0, 0.0, 0.0]), KnifeBinding::Free);
        d.place_point(Vec3([1.0, 1.0, 0.0]), KnifeBinding::Edge(3, 0.5));
        assert_eq!(d.edges.len(), 2);
        assert!(d.connect_to_first());
        assert_eq!(d.edges.len(), 3);
        assert!(d.undo());
        assert_eq!(d.edges.len(), 2);
        // Duplicate point merges.
        let v = d.place_point(Vec3([1.0, 1.0, 0.0]), KnifeBinding::Free);
        assert_eq!(v, 2);
    }
    #[test]
    fn angle_snapping_math() {
        let inc = 30.0f32.to_radians();
        let s = snap_angle_screen([1.0, 0.2], inc);
        assert!((s[1].atan2(s[0]) - 0.0).abs() < 1e-5);
        let r = snap_angle_relative(Vec3([1.0, 0.0, 0.0]),
            Vec3([0.9, 0.44, 0.0]), Vec3([0.0, 0.0, 1.0]), inc);
        let ang = angle_between(Vec3([1.0, 0.0, 0.0]), r).to_degrees();
        assert!((ang - 30.0).abs() < 0.1, "ang={ang}");
    }
    #[test]
    fn snap_priority_and_ray() {
        let hit = |d: f32, b: KnifeBinding| Some(KnifeLineHit {
            dist_px: d, binding: b, co: Vec3::default() });
        let r = resolve_snap(hit(5.0, KnifeBinding::Vert(1)),
            hit(1.0, KnifeBinding::Edge(2, 0.5)), None, false, 1.0).unwrap();
        assert_eq!(r.binding, KnifeBinding::Vert(1));
        let r = resolve_snap(hit(5.0, KnifeBinding::Vert(1)),
            hit(1.0, KnifeBinding::Edge(2, 0.5)), None, true, 1.0).unwrap();
        assert_eq!(r.binding, KnifeBinding::Edge(2, 0.5));
        let tri = [Vec3([0.0, 0.0, 0.0]), Vec3([1.0, 0.0, 0.0]), Vec3([0.0, 1.0, 0.0])];
        assert!(ray_triangle(Vec3([0.25, 0.25, 1.0]), Vec3([0.0, 0.0, -1.0]), tri).is_some());
        assert!(ray_triangle(Vec3([2.0, 2.0, 1.0]), Vec3([0.0, 0.0, -1.0]), tri).is_none());
        assert!(knife_point_isect(
            &[vec![[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]]], [1.0, 1.0]));
    }
    #[test]
    fn modal_confirm_needs_edges() {
        let mut d = KnifeToolOpData::new(KnifeProps::default());
        assert_eq!(knifetool_modal(&mut d, KnifeEvent::Confirm),
            OperatorStatus::Cancelled);
        knifetool_modal(&mut d, KnifeEvent::MouseMove(Vec3::default(), KnifeBinding::Free));
        knifetool_modal(&mut d, KnifeEvent::PlacePoint);
        knifetool_modal(&mut d, KnifeEvent::MouseMove(Vec3([1.0, 0.0, 0.0]), KnifeBinding::Free));
        knifetool_modal(&mut d, KnifeEvent::PlacePoint);
        assert_eq!(knifetool_modal(&mut d, KnifeEvent::Confirm),
            OperatorStatus::Finished);
    }
}
