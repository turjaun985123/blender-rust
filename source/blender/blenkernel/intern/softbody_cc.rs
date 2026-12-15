//! Soft-body dynamics: body points joined by edge/bend/shear/handle
//! springs, goal springs, gravity and media friction, ball self
//! collision, and force-field style deflection against cached collider
//! meshes, integrated with an adaptive Heun (RK2) stepper.
//!
//! Self-contained conversion: object/scene/depsgraph/point-cache access
//! is replaced by caller-supplied geometry, transforms and per-point
//! effector samples; all simulation state is owned by [`SoftBodySim`].

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/softbody.cc";
pub const ORIGINAL_LINES: usize = 3534;
pub const STATUS: &str = "written-partial: depsgraph/scene/object lookup, point-cache read/write/bake and collection collider gathering replaced by caller-supplied geometry and colliders; effector field evaluation replaced by precomputed per-point force/speed samples; vertex-group name lookup replaced by caller-resolved weight arrays; vcloud_estimate_transform_v3 replaced by a polar-decomposition estimate; threading replaced by serial loops; baked-key storage dropped (ownership)";

// Object softbody flags (DNA_object_force_types.h, eSoftBody_Flag).
pub const OB_SB_ENABLE: i32 = 1 << 0;
pub const OB_SB_GOAL: i32 = 1 << 1;
pub const OB_SB_EDGES: i32 = 1 << 2;
pub const OB_SB_QUADS: i32 = 1 << 3;
pub const OB_SB_POSTDEF: i32 = 1 << 4;
pub const OB_SB_SELF: i32 = 1 << 9;
pub const OB_SB_FACECOLL: i32 = 1 << 10;
pub const OB_SB_EDGECOLL: i32 = 1 << 11;
pub const OB_SB_AERO_ANGLE: i32 = 1 << 14;
// Solver flags (eSoftBody_SolverFlag).
pub const SBSO_MONITOR: u8 = 1 << 0;
pub const SBSO_OLDERR: u8 = 1 << 1;
pub const SBSO_ESTIMATEIPO: u8 = 1 << 2;
// Collision-ball sizing modes (eSoftBody_Mode).
pub const SBC_MODE_MANUAL: i32 = 0;
pub const SBC_MODE_AVG: i32 = 1;
pub const SBC_MODE_MIN: i32 = 2;
pub const SBC_MODE_MAX: i32 = 3;
pub const SBC_MODE_AVGMINMAX: i32 = 4;

const MID_PRESERVE: i32 = 1;
const SOFTGOALSNAP: f32 = 0.999;
const HEUNWARNLIMIT: i32 = 1;
const BSF_INTERSECT: i16 = 1;
const SBF_DOFUZZY: i16 = 1;
const SBF_OUTOFCOLLISION: i16 = 2;
const BFF_INTERSECT: i16 = 1;
const BFF_CLOSEVERT: i16 = 2;
const CCD_SAFETY: i32 = 190561;

pub type Vec3 = [f32; 3];
pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn madd(a: Vec3, b: Vec3, s: f32) -> Vec3 { add(a, scale(b, s)) }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn normalize(a: Vec3) -> (Vec3, f32) {
    let l = len(a);
    if l > 0.0 { (scale(a, 1.0 / l), l) } else { ([0.0; 3], 0.0) }
}
fn mid(a: Vec3, b: Vec3) -> Vec3 { scale(add(a, b), 0.5) }
pub fn mat4_mul_point(m: &Mat4, p: Vec3) -> Vec3 {
    let mut r = [0.0; 3];
    for i in 0..3 {
        r[i] = m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2] + m[i][3];
    }
    r
}
fn aabb_overlap(amin: Vec3, amax: Vec3, bmin: Vec3, bmax: Vec3) -> bool {
    !(amax[0] < bmin[0] || amax[1] < bmin[1] || amax[2] < bmin[2]
        || amin[0] > bmax[0] || amin[1] > bmax[1] || amin[2] > bmax[2])
}
fn tri_aabb(v: [Vec3; 3]) -> (Vec3, Vec3) {
    let mut mn = v[0];
    let mut mx = v[0];
    for p in &v[1..] {
        for i in 0..3 {
            mn[i] = mn[i].min(p[i]);
            mx[i] = mx[i].max(p[i]);
        }
    }
    (mn, mx)
}
/// Point-in-triangular-prism test (projection inside the triangle).
fn point_in_tri_prism(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> bool {
    let n = cross(sub(b, a), sub(c, a));
    let s1 = dot(cross(sub(b, a), sub(p, a)), n);
    let s2 = dot(cross(sub(c, b), sub(p, b)), n);
    let s3 = dot(cross(sub(a, c), sub(p, c)), n);
    (s1 >= 0.0 && s2 >= 0.0 && s3 >= 0.0) || (s1 <= 0.0 && s2 <= 0.0 && s3 <= 0.0)
}
/// Segment/triangle intersection; returns the segment parameter.
fn segment_tri(p0: Vec3, p1: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let dir = sub(p1, p0);
    let e1 = sub(b, a);
    let e2 = sub(c, a);
    let pv = cross(dir, e2);
    let det = dot(e1, pv);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let tv = sub(p0, a);
    let u = dot(tv, pv) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let qv = cross(tv, e1);
    let v = dot(dir, qv) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = dot(e2, qv) * inv;
    if (0.0..=1.0).contains(&t) { Some(t) } else { None }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SpringType {
    Edge = 1,
    Bend = 2,
    StiffQuad = 3,
    Handle = 4,
}

#[derive(Clone, Copy, Debug)]
pub struct BodySpring {
    pub v1: usize,
    pub v2: usize,
    pub len: f32,
    pub cf: f32,
    pub load: f32,
    pub ext_force: Vec3,
    pub spring_type: SpringType,
    pub flag: i16,
}
impl BodySpring {
    fn new(v1: usize, v2: usize, spring_type: SpringType) -> Self {
        Self { v1, v2, len: 0.0, cf: 0.0, load: 0.0, ext_force: [0.0; 3], spring_type, flag: 0 }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BodyFace {
    pub v1: usize,
    pub v2: usize,
    pub v3: usize,
    pub ext_force: Vec3,
    pub flag: i16,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ReferenceVert {
    pub pos: Vec3,
    pub mass: f32,
}

#[derive(Clone, Debug, Default)]
pub struct ReferenceState {
    pub com: Vec3,
    pub ivert: Vec<ReferenceVert>,
}

#[derive(Clone, Debug)]
pub struct BodyPoint {
    pub orig_s: Vec3,
    pub orig_e: Vec3,
    pub orig_t: Vec3,
    pub pos: Vec3,
    pub vec: Vec3,
    pub force: Vec3,
    pub goal: f32,
    pub prev_pos: Vec3,
    pub prev_vec: Vec3,
    pub prev_dx: Vec3,
    pub prev_dv: Vec3,
    pub imp_dv: Vec3,
    pub imp_dx: Vec3,
    pub springs: Vec<usize>,
    pub choke: f32,
    pub choke2: f32,
    pub frozen: f32,
    pub colball: f32,
    pub loc_flag: i16,
    pub mass: f32,
    pub spring_weight: f32,
}
impl Default for BodyPoint {
    fn default() -> Self {
        Self {
            orig_s: [0.0; 3],
            orig_e: [0.0; 3],
            orig_t: [0.0; 3],
            pos: [0.0; 3],
            vec: [0.0; 3],
            force: [0.0; 3],
            goal: 0.0,
            prev_pos: [0.0; 3],
            prev_vec: [0.0; 3],
            prev_dx: [0.0; 3],
            prev_dv: [0.0; 3],
            imp_dv: [0.0; 3],
            imp_dx: [0.0; 3],
            springs: Vec::new(),
            choke: 0.0,
            choke2: 0.0,
            frozen: 1.0,
            colball: 0.0,
            loc_flag: 0,
            mass: 1.0,
            spring_weight: 1.0,
        }
    }
}

/// User settings (DNA SoftBody fields that drive the solver).
#[derive(Clone, Debug)]
pub struct SoftBodySettings {
    pub nodemass: f32,
    pub grav: f32,
    pub mediafrict: f32,
    pub rklimit: f32,
    pub physics_speed: f32,
    pub goalspring: f32,
    pub goalfrict: f32,
    pub mingoal: f32,
    pub maxgoal: f32,
    pub defgoal: f32,
    pub vertgroup: i16,
    pub fuzzyness: i16,
    pub inspring: f32,
    pub infrict: f32,
    pub inpush: f32,
    pub secondspring: f32,
    pub colball: f32,
    pub balldamp: f32,
    pub ballstiff: f32,
    pub sbc_mode: i32,
    pub aeroedge: i16,
    pub minloops: i16,
    pub maxloops: i16,
    pub choke: i16,
    pub solver_id: i16,
    pub plastic: i16,
    pub springpreload: i16,
    pub shearstiff: f32,
    pub solverflags: u8,
    pub local: bool,
}
impl Default for SoftBodySettings {
    /// The sbNew() defaults.
    fn default() -> Self {
        Self {
            nodemass: 1.0,
            grav: 9.8,
            mediafrict: 0.5,
            rklimit: 0.1,
            physics_speed: 1.0,
            goalspring: 0.5,
            goalfrict: 0.0,
            mingoal: 0.0,
            maxgoal: 1.0,
            defgoal: 0.7,
            vertgroup: 0,
            fuzzyness: 1,
            inspring: 0.5,
            infrict: 0.5,
            inpush: 0.5,
            secondspring: 0.0,
            colball: 0.49,
            balldamp: 0.5,
            ballstiff: 1.0,
            sbc_mode: SBC_MODE_AVG,
            aeroedge: 0,
            minloops: 10,
            maxloops: 300,
            choke: 3,
            solver_id: 0,
            plastic: 0,
            springpreload: 0,
            shearstiff: 1.0,
            solverflags: SBSO_OLDERR,
            local: false,
        }
    }
}

fn grav_force_scale() -> f32 { 0.001 }
fn fric_force_scale() -> f32 { 0.01 }

/// Deflection parameters of one collider object (PartDeflect subset).
#[derive(Clone, Copy, Debug)]
pub struct DeflectParams {
    pub deflect: bool,
    pub sb_damp: f32,
    pub sb_inner_thickness: f32,
    pub sb_outer_thickness: f32,
}
impl Default for DeflectParams {
    fn default() -> Self {
        Self { deflect: true, sb_damp: 0.0, sb_inner_thickness: 0.0, sb_outer_thickness: 0.0 }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MinMax {
    pub min: Vec3,
    pub max: Vec3,
}

/// Cached collider mesh with per-triangle AABBs padded by the larger
/// face thickness, plus the previous frame's positions.
#[derive(Clone, Debug)]
pub struct CcdMesh {
    pub id: u64,
    pub params: DeflectParams,
    pub positions: Vec<Vec3>,
    pub positions_prev: Option<Vec<Vec3>>,
    pub tris: Vec<[usize; 3]>,
    pub safety: i32,
    pub mima: Vec<MinMax>,
    pub bbmin: Vec3,
    pub bbmax: Vec3,
}

impl CcdMesh {
    pub fn make(
        id: u64,
        params: DeflectParams,
        positions: Vec<Vec3>,
        tris: Vec<[usize; 3]>,
    ) -> Option<Self> {
        if positions.is_empty() || tris.is_empty() {
            return None;
        }
        let mut mesh = Self {
            id,
            params,
            positions,
            positions_prev: None,
            tris,
            safety: CCD_SAFETY,
            mima: Vec::new(),
            bbmin: [1e30; 3],
            bbmax: [-1e30; 3],
        };
        mesh.recompute_bounds();
        Some(mesh)
    }

    fn hull(&self) -> f32 {
        self.params.sb_inner_thickness.max(self.params.sb_outer_thickness)
    }

    fn recompute_bounds(&mut self) {
        let hull = self.hull();
        self.bbmin = [1e30; 3];
        self.bbmax = [-1e30; 3];
        let mut grow = |bbmin: &mut Vec3, bbmax: &mut Vec3, p: Vec3| {
            for i in 0..3 {
                bbmin[i] = bbmin[i].min(p[i] - hull);
                bbmax[i] = bbmax[i].max(p[i] + hull);
            }
        };
        for &p in &self.positions {
            grow(&mut self.bbmin, &mut self.bbmax, p);
        }
        if let Some(prev) = &self.positions_prev {
            for &p in prev {
                grow(&mut self.bbmin, &mut self.bbmax, p);
            }
        }
        self.mima = self
            .tris
            .iter()
            .map(|tri| {
                let mut mm = MinMax { min: [1e30; 3], max: [-1e30; 3] };
                for &vi in tri {
                    grow(&mut mm.min, &mut mm.max, self.positions[vi]);
                    if let Some(prev) = &self.positions_prev {
                        grow(&mut mm.min, &mut mm.max, prev[vi]);
                    }
                }
                mm
            })
            .collect();
    }

    /// Rotate current positions to previous and install new ones;
    /// topology changes are ignored, as upstream.
    pub fn update(&mut self, positions: Vec<Vec3>, tris_len: usize) {
        if positions.len() != self.positions.len() || tris_len != self.tris.len() {
            return;
        }
        self.positions_prev = Some(std::mem::replace(&mut self.positions, positions));
        self.recompute_bounds();
    }

    fn vert_at(&self, index: usize, time: f32) -> Vec3 {
        match &self.positions_prev {
            Some(prev) => madd(scale(self.positions[index], time), prev[index], 1.0 - time),
            None => self.positions[index],
        }
    }
    fn tri_at(&self, tri: [usize; 3], time: f32) -> [Vec3; 3] {
        [self.vert_at(tri[0], time), self.vert_at(tri[1], time), self.vert_at(tri[2], time)]
    }
}

/// Scratch state kept only while the simulation is alive.
#[derive(Clone, Debug)]
pub struct Scratch {
    pub colliders: Vec<CcdMesh>,
    pub needs_to_build_collider: bool,
    pub flag: i16,
    pub body_faces: Vec<BodyFace>,
    pub aabbmin: Vec3,
    pub aabbmax: Vec3,
    pub reference: ReferenceState,
}
impl Default for Scratch {
    fn default() -> Self {
        Self {
            colliders: Vec::new(),
            needs_to_build_collider: false,
            flag: 0,
            body_faces: Vec::new(),
            aabbmin: [-1.0e30; 3],
            aabbmax: [1.0e30; 3],
            reference: ReferenceState::default(),
        }
    }
}

/// Environment samples for one force evaluation.
#[derive(Clone, Debug, Default)]
pub struct ForceEnv {
    /// Scene gravity vector when global gravity is on.
    pub gravity: Option<Vec3>,
    pub global_gravity_weight: f32,
    /// Precomputed effector force and medium speed per body point.
    pub effector_force: Option<Vec<Vec3>>,
    pub effector_speed: Option<Vec<Vec3>>,
    /// Wind medium speed sampled at spring midpoints (aero edges).
    pub spring_wind_speed: Option<Vec<Vec3>>,
}

/// One soft-body object: settings, points, springs and scratch.
#[derive(Clone, Debug)]
pub struct SoftBodySim {
    pub settings: SoftBodySettings,
    pub softflag: i32,
    pub points: Vec<BodyPoint>,
    pub springs: Vec<BodySpring>,
    pub scratch: Scratch,
    pub lcom: Vec3,
    pub lrot: [[f32; 3]; 3],
    pub lscale: [[f32; 3]; 3],
    pub last_frame: i32,
    pub interrupt: bool,
}

impl Default for SoftBodySim {
    fn default() -> Self {
        Self::new()
    }
}

impl SoftBodySim {
    /// sbNew(): settings with upstream defaults, empty simulation.
    pub fn new() -> Self {
        Self {
            settings: SoftBodySettings::default(),
            softflag: 0,
            points: Vec::new(),
            springs: Vec::new(),
            scratch: Scratch::default(),
            lcom: [0.0; 3],
            lrot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            lscale: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            last_frame: -1,
            interrupt: false,
        }
    }

    fn time_scale(&self) -> f32 { self.settings.physics_speed }

    /// Goal strength after the mingoal/maxgoal remap and quartic curve;
    /// zero when goals are off or the painted goal is negative.
    pub fn final_goal(&self, bp: &BodyPoint) -> f32 {
        if self.softflag & OB_SB_GOAL == 0 {
            return 0.0;
        }
        if bp.goal < 0.0 {
            return 0.0;
        }
        let f = self.settings.mingoal
            + bp.goal * (self.settings.maxgoal - self.settings.mingoal).abs();
        f.powi(4)
    }
    pub fn final_mass(&self, bp: &BodyPoint) -> f32 { bp.mass * self.settings.nodemass }

    /// Drop points/springs/scratch/baked data, keep settings.
    pub fn free_intern(&mut self) {
        self.points.clear();
        self.springs.clear();
        self.scratch = Scratch::default();
    }
    pub fn free_simulation(&mut self) { self.free_intern(); }
    pub fn object_to_softbody(&mut self) { self.free_intern(); }

    /// Copy with or without the simulated caches (sbCopy).
    pub fn copy(&self, with_caches: bool) -> Self {
        let mut out = self.clone();
        if !with_caches {
            out.points.clear();
            out.springs.clear();
        }
        out.scratch = Scratch::default();
        out
    }

    /// Fresh point/spring arrays with per-point defaults.
    fn renew(&mut self, totpoint: usize, totspring: usize) {
        self.free_intern();
        self.points = (0..totpoint)
            .map(|_| {
                let mut bp = BodyPoint::default();
                bp.goal = if self.softflag & OB_SB_GOAL != 0 {
                    self.settings.defgoal
                } else {
                    0.0
                };
                bp
            })
            .collect();
        self.springs = vec![BodySpring::new(0, 0, SpringType::Edge); totspring];
    }

    fn build_spring_lists(&mut self) {
        for bp in self.points.iter_mut() {
            bp.springs.clear();
        }
        for (i, bs) in self.springs.iter().enumerate() {
            if bs.v1 < self.points.len() {
                self.points[bs.v1].springs.push(i);
            }
            if bs.v2 < self.points.len() && bs.v2 != bs.v1 {
                self.points[bs.v2].springs.push(i);
            }
        }
    }

    fn calculate_collision_balls(&mut self) {
        let springs = self.springs.clone();
        let (mode, colball) = (self.settings.sbc_mode, self.settings.colball);
        for bp in self.points.iter_mut() {
            let mut akku = 0.0f32;
            let mut count = 0usize;
            let mut min = 1e22f32;
            let mut max = -1e22f32;
            for &si in &bp.springs {
                let bs = &springs[si];
                if bs.spring_type == SpringType::Edge {
                    akku += bs.len;
                    count += 1;
                    min = min.min(bs.len);
                    max = max.max(bs.len);
                }
            }
            bp.colball = if count == 0 {
                0.0
            } else {
                match mode {
                    SBC_MODE_MANUAL => colball,
                    SBC_MODE_AVG => akku / count as f32 * colball,
                    SBC_MODE_MIN => min * colball,
                    SBC_MODE_MAX => max * colball,
                    SBC_MODE_AVGMINMAX => (min + max) / 2.0 * colball,
                    _ => 0.0,
                }
            };
        }
    }

    fn add_quad_diag_springs(&mut self, faces: &[Vec<usize>]) {
        for face in faces {
            if face.len() == 4 {
                self.springs.push(BodySpring::new(face[0], face[2], SpringType::StiffQuad));
                self.springs.push(BodySpring::new(face[1], face[3], SpringType::StiffQuad));
            }
        }
    }

    /// Second-order (bend) springs: connect points two hops apart,
    /// counting duplicates the same way the upstream roller does.
    fn add_2nd_order_springs(&mut self) {
        if self.springs.is_empty() {
            return;
        }
        let springs = self.springs.clone();
        let lists: Vec<Vec<usize>> = self.points.iter().map(|bp| bp.springs.clone()).collect();
        let mut added: Vec<BodySpring> = Vec::new();
        for v0 in 0..self.points.len() {
            for &si in &lists[v0] {
                let bs = &springs[si];
                let other = if v0 == bs.v1 {
                    bs.v2
                } else if v0 == bs.v2 {
                    bs.v1
                } else {
                    continue;
                };
                for &si2 in &lists[other] {
                    let bs2 = &springs[si2];
                    if bs2.v1 != other && bs2.v1 > v0 {
                        added.push(BodySpring::new(v0, bs2.v1, SpringType::Bend));
                    }
                    if bs2.v2 != other && bs2.v2 > v0 {
                        added.push(BodySpring::new(v0, bs2.v2, SpringType::Bend));
                    }
                }
            }
        }
        self.springs.extend(added);
    }

    fn springs_from_positions(&mut self, positions: &[Vec3], object_to_world: &Mat4) {
        let world: Vec<Vec3> =
            positions.iter().map(|&p| mat4_mul_point(object_to_world, p)).collect();
        for (i, bp) in self.points.iter_mut().enumerate() {
            if i < world.len() {
                bp.orig_s = world[i];
            }
        }
        let scale = if self.settings.springpreload != 0 {
            self.settings.springpreload as f32 / 100.0
        } else {
            1.0
        };
        for bs in self.springs.iter_mut() {
            bs.len = scale * len(sub(world[bs.v1], world[bs.v2]));
        }
    }

    /// Build from mesh geometry. Weight arrays are the caller-resolved
    /// goal/mass/spring vertex-group weights (None = unpainted).
    #[allow(clippy::too_many_arguments)]
    pub fn mesh_to_softbody(
        &mut self,
        positions: &[Vec3],
        edges: &[[usize; 2]],
        faces: &[Vec<usize>],
        goal_weights: Option<&[f32]>,
        mass_weights: Option<&[f32]>,
        spring_weights: Option<&[f32]>,
        object_to_world: &Mat4,
    ) {
        let totedge = if self.softflag & OB_SB_EDGES != 0 { edges.len() } else { 0 };
        self.renew(positions.len(), totedge);
        for (i, bp) in self.points.iter_mut().enumerate() {
            if self.softflag & OB_SB_GOAL != 0 {
                if let Some(w) = goal_weights {
                    bp.goal *= w.get(i).copied().unwrap_or(0.0);
                }
            }
            if let Some(w) = mass_weights {
                bp.mass *= w.get(i).copied().unwrap_or(0.0);
            }
            if let Some(w) = spring_weights {
                bp.spring_weight *= w.get(i).copied().unwrap_or(0.0);
            }
        }
        if self.softflag & OB_SB_EDGES != 0 && !edges.is_empty() {
            for (i, e) in edges.iter().enumerate() {
                self.springs[i] = BodySpring::new(e[0], e[1], SpringType::Edge);
            }
            if self.softflag & OB_SB_QUADS != 0 {
                self.add_quad_diag_springs(faces);
            }
            self.build_spring_lists();
            if self.settings.secondspring > 0.0000001 {
                self.add_2nd_order_springs();
                self.build_spring_lists();
            }
            self.springs_from_positions(positions, object_to_world);
            if self.softflag & OB_SB_SELF != 0 {
                self.calculate_collision_balls();
            }
        }
    }

    fn mesh_faces_to_scratch(&mut self, faces: &[Vec<usize>]) {
        self.scratch.body_faces.clear();
        for face in faces {
            if face.len() >= 3 {
                for i in 1..face.len() - 1 {
                    self.scratch.body_faces.push(BodyFace {
                        v1: face[0],
                        v2: face[i],
                        v3: face[i + 1],
                        ext_force: [0.0; 3],
                        flag: 0,
                    });
                }
            }
        }
    }

    fn reference_to_scratch(&mut self) {
        let mut accu_pos = [0.0; 3];
        let mut accu_mass = 0.0f32;
        let mut ivert = Vec::with_capacity(self.points.len());
        for bp in &self.points {
            ivert.push(ReferenceVert { pos: bp.pos, mass: 0.0 });
            accu_pos = add(accu_pos, bp.pos);
            accu_mass += self.final_mass(bp);
        }
        // Upstream divides the unweighted position sum by total mass.
        self.scratch.reference.com =
            if accu_mass != 0.0 { scale(accu_pos, 1.0 / accu_mass) } else { [0.0; 3] };
        self.scratch.reference.ivert = ivert;
    }

    /// Build from a lattice grid (u fastest), with optional diagonal
    /// bend springs. `weights` are per-point goal weights.
    pub fn lattice_to_softbody(
        &mut self,
        dims: [usize; 3],
        positions: &[Vec3],
        weights: Option<&[f32]>,
        goal_weights: Option<&[f32]>,
        mass_weights: Option<&[f32]>,
        spring_weights: Option<&[f32]>,
        object_to_world: &Mat4,
    ) {
        let (pu, pv, pw) = (dims[0], dims[1], dims[2]);
        let totvert = pu * pv * pw;
        let mut totspring = 0usize;
        if self.softflag & OB_SB_EDGES != 0 {
            totspring = ((pu.saturating_sub(1)) * pv + (pv.saturating_sub(1)) * pu) * pw
                + pu * pv * pw.saturating_sub(1);
            if self.softflag & OB_SB_QUADS != 0 {
                totspring += 4 * pu.saturating_sub(1) * pv.saturating_sub(1) * pw.saturating_sub(1);
            }
        }
        self.renew(totvert, totspring);
        for i in 0..totvert.min(self.points.len()) {
            let bp = &mut self.points[i];
            if self.softflag & OB_SB_GOAL != 0 && goal_weights.is_some() {
                bp.goal *= goal_weights.unwrap().get(i).copied().unwrap_or(0.0);
            } else if let Some(w) = weights {
                bp.goal *= w.get(i).copied().unwrap_or(0.0);
            }
            if let Some(w) = mass_weights {
                bp.mass *= w.get(i).copied().unwrap_or(0.0);
            }
            if let Some(w) = spring_weights {
                bp.spring_weight *= w.get(i).copied().unwrap_or(0.0);
            }
        }
        if self.softflag & OB_SB_EDGES != 0 {
            let stiff = self.softflag & OB_SB_QUADS != 0;
            let world: Vec<Vec3> =
                positions.iter().map(|&p| mat4_mul_point(object_to_world, p)).collect();
            let glen = |a: usize, b: usize| len(sub(world[a], world[b]));
            let mut springs: Vec<BodySpring> = Vec::new();
            let (dv, dw) = (pu, pu * pv);
            for w in 0..pw {
                for v in 0..pv {
                    for u in 0..pu {
                        let bpc = w * dw + v * dv + u;
                        let mut push = |a: usize, b: usize, ty: SpringType| {
                            let mut bs = BodySpring::new(a, b, ty);
                            bs.len = glen(a, b);
                            springs.push(bs);
                        };
                        if w > 0 {
                            push(bpc, bpc - dw, SpringType::Edge);
                        }
                        if v > 0 {
                            push(bpc, bpc - dv, SpringType::Edge);
                        }
                        if u > 0 {
                            push(bpc - 1, bpc, SpringType::Edge);
                        }
                        if stiff {
                            if w > 0 {
                                if v > 0 && u > 0 {
                                    push(bpc, bpc - dw - dv - 1, SpringType::Bend);
                                }
                                if v + 1 < pv && u > 0 {
                                    push(bpc, bpc - dw + dv - 1, SpringType::Bend);
                                }
                            }
                            if w + 1 < pw {
                                if v > 0 && u > 0 {
                                    push(bpc, bpc + dw - dv - 1, SpringType::Bend);
                                }
                                if v + 1 < pv && u > 0 {
                                    push(bpc, bpc + dw + dv - 1, SpringType::Bend);
                                }
                            }
                        }
                    }
                }
            }
            self.springs = springs;
            self.build_spring_lists();
            if self.softflag & OB_SB_SELF != 0 {
                self.calculate_collision_balls();
            }
        }
    }

    /// Build from curve/surface splines. Each Bezier point expands to
    /// three body points (handle, centre, handle); handles do not
    /// collide. `is_legacy_curve` gates spring creation upstream.
    pub fn curve_surf_to_softbody(
        &mut self,
        splines: &[SplineInput],
        is_legacy_curve: bool,
        object_to_world: &Mat4,
    ) {
        let totvert: usize = splines
            .iter()
            .map(|s| match s {
                SplineInput::Bezier { weights, .. } => weights.len() * 3,
                SplineInput::Poly { weights, .. } => weights.len(),
            })
            .sum();
        let totspring = if self.softflag & OB_SB_EDGES != 0 && is_legacy_curve {
            totvert.saturating_sub(splines.len())
        } else {
            0
        };
        self.renew(totvert, totspring);
        let setgoal = self.softflag & OB_SB_GOAL != 0;
        let glen = |a: Vec3, b: Vec3| {
            len(sub(mat4_mul_point(object_to_world, a), mat4_mul_point(object_to_world, b)))
        };
        let mut springs: Vec<BodySpring> = Vec::new();
        let mut cur = 0usize;
        for spline in splines {
            match spline {
                SplineInput::Bezier { weights, vecs } => {
                    for (a, &weight) in weights.iter().enumerate() {
                        if setgoal {
                            self.points[cur].goal *= weight;
                            let g = self.points[cur].goal;
                            self.points[cur + 1].goal = g;
                            self.points[cur + 2].goal = g;
                            self.points[cur + 1].loc_flag |= SBF_OUTOFCOLLISION;
                            self.points[cur + 2].loc_flag |= SBF_OUTOFCOLLISION;
                        }
                        if totspring > 0 {
                            if a > 0 {
                                let mut bs = BodySpring::new(cur - 3, cur, SpringType::Handle);
                                bs.len = glen(vecs[a - 1][0], vecs[a][0]);
                                springs.push(bs);
                            }
                            let mut bs = BodySpring::new(cur, cur + 1, SpringType::Handle);
                            bs.len = glen(vecs[a][0], vecs[a][1]);
                            springs.push(bs);
                            let mut bs = BodySpring::new(cur + 1, cur + 2, SpringType::Handle);
                            bs.len = glen(vecs[a][1], vecs[a][2]);
                            springs.push(bs);
                        }
                        cur += 3;
                    }
                }
                SplineInput::Poly { weights, vecs } => {
                    for (a, &weight) in weights.iter().enumerate() {
                        if setgoal {
                            self.points[cur].goal *= weight;
                        }
                        if totspring > 0 && a > 0 {
                            let mut bs = BodySpring::new(cur - 1, cur, SpringType::Edge);
                            bs.len = glen(vecs[a - 1], vecs[a]);
                            springs.push(bs);
                        }
                        cur += 1;
                    }
                }
            }
        }
        if totspring > 0 {
            self.springs = springs;
            self.build_spring_lists();
            if self.softflag & OB_SB_SELF != 0 {
                self.calculate_collision_balls();
            }
        }
    }

    /// Write simulated positions back, optionally to local space.
    pub fn to_object(&mut self, vertex_cos: &mut [Vec3], world_to_object: &Mat4, local: bool) {
        if self.settings.solverflags & SBSO_ESTIMATEIPO != 0 {
            self.estimate_transform();
        }
        for (i, out) in vertex_cos.iter_mut().enumerate() {
            if i >= self.points.len() {
                break;
            }
            *out = self.points[i].pos;
            if !local {
                *out = mat4_mul_point(world_to_object, *out);
            }
        }
    }

    pub fn build_colliders(&mut self, colliders: Vec<CcdMesh>) {
        for c in colliders {
            if c.params.deflect && !self.scratch.colliders.iter().any(|x| x.id == c.id) {
                self.scratch.colliders.push(c);
            }
        }
    }
    pub fn update_colliders(&mut self, updates: &[(u64, Vec<Vec3>, usize)]) {
        for (id, positions, tris_len) in updates {
            if let Some(c) = self.scratch.colliders.iter_mut().find(|x| x.id == *id) {
                if c.params.deflect {
                    c.update(positions.clone(), *tris_len);
                }
            }
        }
    }
    fn has_external_colliders(&self) -> bool {
        self.scratch.colliders.iter().any(|c| c.params.deflect)
    }
}

pub enum SplineInput {
    Bezier { weights: Vec<f32>, vecs: Vec<[Vec3; 3]> },
    Poly { weights: Vec<f32>, vecs: Vec<Vec3> },
}

pub fn count_mesh_quads(faces: &[Vec<usize>]) -> usize {
    faces.iter().filter(|f| f.len() == 4).count()
}

// ---- Collision detection against cached collider meshes ----
// Each detector returns (deflected code, damping, accumulated force).

fn detect_aabb_collision(sim: &SoftBodySim) -> i32 {
    let (amin, amax) = (sim.scratch.aabbmin, sim.scratch.aabbmax);
    let mut deflected = 0;
    for c in &sim.scratch.colliders {
        if c.params.deflect && aabb_overlap(amin, amax, c.bbmin, c.bbmax) {
            deflected = 2;
        }
    }
    deflected
}

/// Collider vertices close to a body face repel it along its normal.
fn detect_face_point(
    face: [Vec3; 3],
    colliders: &[CcdMesh],
    time: f32,
) -> (i32, f32, Vec3) {
    let (amin, amax) = tri_aabb(face);
    let (d_nvect, _) = normalize(cross(sub(face[2], face[1]), sub(face[0], face[1])));
    let tune = 10.0f32;
    let mut damp = 0.0f32;
    let mut force = [0.0; 3];
    let mut deflected = 0;
    for c in colliders {
        if !c.params.deflect || !aabb_overlap(amin, amax, c.bbmin, c.bbmax) {
            continue;
        }
        let outer = c.params.sb_outer_thickness;
        for vi in (0..c.positions.len()).rev() {
            let nv = sub(c.vert_at(vi, time), face[1]);
            let facedist = dot(nv, d_nvect);
            if facedist.abs() < outer && point_in_tri_prism(nv, face[0], face[1], face[2]) {
                // Note: prism test uses the face-relative point, as upstream.
                let df = if facedist > 0.0 {
                    (outer - facedist) / outer
                } else {
                    (outer + facedist) / outer
                };
                damp = df * tune * c.params.sb_damp;
                let mag = 0.01 * (-100.0 * df).exp();
                force = madd(force, d_nvect, -mag);
                deflected = 3;
            }
        }
    }
    (deflected, damp, force)
}

/// Collider edges intruding through a body face push it back.
fn detect_face_collision(
    face: [Vec3; 3],
    colliders: &[CcdMesh],
    time: f32,
) -> (i32, f32, Vec3) {
    let (amin, amax) = tri_aabb(face);
    let tune = 10.0f32;
    let mut damp = 0.0f32;
    let mut force = [0.0; 3];
    let mut deflected = 0;
    for c in colliders {
        if !c.params.deflect || !aabb_overlap(amin, amax, c.bbmin, c.bbmax) {
            continue;
        }
        for (ti, tri) in c.tris.iter().enumerate() {
            let mm = &c.mima[ti];
            if !aabb_overlap(amin, amax, mm.min, mm.max) {
                continue;
            }
            let nv = c.tri_at(*tri, time);
            let (d_nvect, _) = normalize(cross(sub(nv[2], nv[1]), sub(nv[0], nv[1])));
            if segment_tri(nv[0], nv[1], face[0], face[1], face[2]).is_some()
                || segment_tri(nv[1], nv[2], face[0], face[1], face[2]).is_some()
                || segment_tri(nv[2], nv[0], face[0], face[1], face[2]).is_some()
            {
                force = madd(force, d_nvect, -0.5);
                damp = tune * c.params.sb_damp;
                deflected = 2;
            }
        }
    }
    (deflected, damp, force)
}

/// A body edge piercing a collider face gets an intrusion force.
fn detect_edge_collision(
    edge: [Vec3; 2],
    colliders: &[CcdMesh],
    time: f32,
) -> (i32, f32, Vec3) {
    let amin = [edge[0][0].min(edge[1][0]), edge[0][1].min(edge[1][1]), edge[0][2].min(edge[1][2])];
    let amax = [edge[0][0].max(edge[1][0]), edge[0][1].max(edge[1][1]), edge[0][2].max(edge[1][2])];
    let el = len(sub(edge[0], edge[1]));
    let mut damp = 0.0f32;
    let mut force = [0.0; 3];
    let mut deflected = 0;
    for c in colliders {
        if !c.params.deflect || !aabb_overlap(amin, amax, c.bbmin, c.bbmax) {
            continue;
        }
        for (ti, tri) in c.tris.iter().enumerate() {
            let mm = &c.mima[ti];
            if !aabb_overlap(amin, amax, mm.min, mm.max) {
                continue;
            }
            let nv = c.tri_at(*tri, time);
            let (d_nvect, _) = normalize(cross(sub(nv[2], nv[1]), sub(nv[0], nv[1])));
            if segment_tri(edge[0], edge[1], nv[0], nv[1], nv[2]).is_some() {
                let i1 = dot(sub(edge[0], nv[1]), d_nvect);
                let i2 = dot(sub(edge[1], nv[1]), d_nvect);
                let intrusion = -i1.min(i2) / el;
                force = madd(force, d_nvect, intrusion);
                damp = c.params.sb_damp;
                deflected = 2;
            }
        }
    }
    (deflected, damp, force)
}

fn choose_winner(pos: Vec3, a: Vec3, b: Vec3, c: Vec3, ca: Vec3, cb: Vec3, cc: Vec3) -> Vec3 {
    let mut mindist = dot(pos, a).abs();
    let mut winner = ca;
    let cp = dot(pos, b).abs();
    if mindist < cp {
        mindist = cp;
        winner = cb;
    }
    if mindist < dot(pos, c).abs() {
        winner = cc;
    }
    winner
}

pub struct VertexCollision {
    pub deflected: i32,
    pub damp: f32,
    pub force: Vec3,
    pub face_normal: Vec3,
    pub collider_vel: Vec3,
    pub intrusion: f32,
}

/// Short-range exponential force field of collider faces around a point:
/// outer hits (in front of a face) win over inner hits.
fn detect_vertex_collision(
    opco: Vec3,
    colliders: &[CcdMesh],
    time: f32,
) -> VertexCollision {
    let ee = 5.0f32;
    let ff = 0.1f32;
    let mut outer_accu = [0.0; 3];
    let mut inner_accu = [0.0; 3];
    let mut avel = [0.0; 3];
    let mut cavel = 0usize;
    let mut ci = 0usize;
    let mut intrusion = 0.0f32;
    let mut damp = 0.0f32;
    let mut deflected = 0;
    for c in colliders {
        if !c.params.deflect {
            continue;
        }
        if opco[0] < c.bbmin[0] || opco[1] < c.bbmin[1] || opco[2] < c.bbmin[2]
            || opco[0] > c.bbmax[0] || opco[1] > c.bbmax[1] || opco[2] > c.bbmax[2]
        {
            continue;
        }
        let inner = -c.params.sb_inner_thickness;
        let outer = c.params.sb_outer_thickness;
        let fa0 = ff * outer - outer;
        let fa = 1.0 / (fa0 * fa0);
        avel = [0.0; 3];
        for (ti, tri) in c.tris.iter().enumerate() {
            let mm = &c.mima[ti];
            if opco[0] < mm.min[0] || opco[0] > mm.max[0] || opco[1] < mm.min[1]
                || opco[1] > mm.max[1] || opco[2] < mm.min[2] || opco[2] > mm.max[2]
            {
                continue;
            }
            let nv = c.tri_at(*tri, time);
            let dv1 = sub(opco, nv[1]);
            let (d_nvect, _) = normalize(cross(sub(nv[2], nv[1]), sub(nv[0], nv[1])));
            let facedist = dot(dv1, d_nvect);
            if facedist > inner && facedist < outer && point_in_tri_prism(opco, nv[0], nv[1], nv[2]) {
                let mut mag = (-ee * facedist).exp();
                if facedist > outer * ff {
                    mag *= fa * (facedist - outer) * (facedist - outer);
                }
                damp = c.params.sb_damp;
                if facedist > 0.0 {
                    damp *= 1.0 - facedist / outer;
                    outer_accu = madd(outer_accu, d_nvect, mag);
                    deflected = 3;
                } else {
                    inner_accu = madd(inner_accu, d_nvect, mag);
                    deflected = deflected.max(2);
                }
                if let Some(prev) = &c.positions_prev {
                    if damp > 0.0 {
                        let vv = [
                            sub(c.positions[tri[0]], prev[tri[0]]),
                            sub(c.positions[tri[1]], prev[tri[1]]),
                            sub(c.positions[tri[2]], prev[tri[2]]),
                        ];
                        let ve = choose_winner(opco, nv[0], nv[1], nv[2], vv[0], vv[1], vv[2]);
                        avel = add(avel, ve);
                        cavel += 1;
                    }
                }
                intrusion += facedist;
                ci += 1;
            }
        }
    }
    let mut force = [0.0; 3];
    if deflected == 2 {
        force = add(force, inner_accu);
    }
    if deflected == 3 {
        force = add(force, outer_accu);
    }
    if cavel > 0 {
        avel = scale(avel, 1.0 / cavel as f32);
    }
    if ci > 0 {
        intrusion /= ci as f32;
    }
    let face_normal = if deflected != 0 { normalize(force).0 } else { [0.0; 3] };
    VertexCollision { deflected, damp, force, face_normal, collider_vel: avel, intrusion }
}

impl SoftBodySim {
    fn scan_ext_face_forces(&mut self, timenow: f32) {
        if self.scratch.body_faces.is_empty() {
            return;
        }
        let colliders = self.scratch.colliders.clone();
        let mut choke = 1.0f32;
        let faces = self.scratch.body_faces.clone();
        let mut new_faces = faces.clone();
        for (fi, bf) in faces.iter().enumerate() {
            let pos = [
                self.points[bf.v1].pos,
                self.points[bf.v2].pos,
                self.points[bf.v3].pos,
            ];
            new_faces[fi].ext_force = [0.0; 3];
            new_faces[fi].flag &= !BFF_INTERSECT;
            let (hit, damp, feedback) = detect_face_collision(pos, &colliders, timenow);
            if hit != 0 {
                for &v in &[bf.v1, bf.v2, bf.v3] {
                    self.points[v].force = madd(self.points[v].force, feedback, -10.0);
                }
                new_faces[fi].flag |= BFF_INTERSECT;
                choke = damp.max(choke).min(1.0);
            }
            if new_faces[fi].flag & BFF_INTERSECT == 0 {
                new_faces[fi].flag &= !BFF_CLOSEVERT;
                let (hit, damp, feedback) = detect_face_point(pos, &colliders, timenow);
                if hit != 0 {
                    for &v in &[bf.v1, bf.v2, bf.v3] {
                        self.points[v].force = madd(self.points[v].force, feedback, -1.0);
                    }
                    new_faces[fi].flag |= BFF_CLOSEVERT;
                    choke = damp.max(choke).min(1.0);
                }
            }
        }
        for bf in &new_faces {
            if bf.flag & (BFF_INTERSECT | BFF_CLOSEVERT) != 0 {
                for &v in &[bf.v1, bf.v2, bf.v3] {
                    self.points[v].choke2 = self.points[v].choke2.max(choke);
                }
            }
        }
        self.scratch.body_faces = new_faces;
    }

    fn scan_ext_spring_forces(&mut self, timenow: f32, env: &ForceEnv) {
        let colliders = self.scratch.colliders.clone();
        let softflag = self.softflag;
        let aeroedge = self.settings.aeroedge;
        let choke_setting = self.settings.choke;
        for si in 0..self.springs.len() {
            let bs = self.springs[si];
            self.springs[si].ext_force = [0.0; 3];
            self.springs[si].flag &= !BSF_INTERSECT;
            if bs.spring_type != SpringType::Edge {
                continue;
            }
            let (p1, p2) = (self.points[bs.v1].pos, self.points[bs.v2].pos);
            if softflag & OB_SB_EDGECOLL != 0 {
                let (hit, _damp, feedback) = detect_edge_collision([p1, p2], &colliders, timenow);
                if hit != 0 {
                    self.springs[si].ext_force = add(self.springs[si].ext_force, feedback);
                    self.springs[si].flag |= BSF_INTERSECT;
                    self.springs[si].cf = choke_setting as f32 * 0.01;
                }
            }
            if aeroedge != 0 {
                let windfactor = 0.25f32;
                let mut vel = if let Some(speeds) = &env.spring_wind_speed {
                    let mut v = mid(self.points[bs.v1].vec, self.points[bs.v2].vec);
                    if let Some(&speed) = speeds.get(si) {
                        v = add(v, scale(speed, windfactor));
                    }
                    v
                } else {
                    add(self.points[bs.v1].vec, self.points[bs.v2].vec)
                };
                let (vel_n, speed) = normalize(vel);
                vel = vel_n;
                let f = -0.0001 * speed * speed * aeroedge as f32;
                let sp = sub(p1, p2);
                // Component of velocity perpendicular to the spring.
                let proj = scale(sp, dot(vel, sp) / dot(sp, sp).max(f32::EPSILON));
                vel = normalize(sub(vel, proj)).0;
                if softflag & OB_SB_AERO_ANGLE != 0 {
                    let sp_n = normalize(sp).0;
                    self.springs[si].ext_force =
                        madd(self.springs[si].ext_force, vel, f * (1.0 - dot(vel, sp_n).abs()));
                } else {
                    self.springs[si].ext_force = madd(self.springs[si].ext_force, vel, f);
                }
            }
        }
    }
}

// ---- Force evaluation and integration ----

impl SoftBodySim {
    fn spring_force(&self, bpi: usize, bs: &BodySpring, points: &mut [BodyPoint]) {
        let (bp1i, bp2i) = if bpi == bs.v1 {
            (bs.v1, bs.v2)
        } else if bpi == bs.v2 {
            (bs.v2, bs.v1)
        } else {
            return;
        };
        let (dir, distance) = normalize(sub(points[bp1i].pos, points[bp2i].pos));
        // Stretch uses inspring, compression inpush.
        let iks = if bs.len < distance {
            1.0 / (1.0 - self.settings.inspring) - 1.0
        } else {
            1.0 / (1.0 - self.settings.inpush) - 1.0
        };
        let mut forcefactor = if bs.len > 0.0 { iks / bs.len } else { iks };
        let kw0 = (points[bp1i].spring_weight + points[bp2i].spring_weight) / 2.0;
        let kw = kw0.powi(4);
        forcefactor *= match bs.spring_type {
            SpringType::Edge | SpringType::Handle => kw,
            SpringType::Bend => self.settings.secondspring * kw,
            SpringType::StiffQuad => self.settings.shearstiff * self.settings.shearstiff * kw,
        };
        points[bp1i].force = madd(points[bp1i].force, dir, (bs.len - distance) * forcefactor);
        // Viscous term along the spring from relative velocity.
        let (dvel, absvel) = normalize(sub(points[bp1i].vec, points[bp2i].vec));
        let kd = self.settings.infrict * fric_force_scale() * absvel * dot(dir, dvel);
        points[bp1i].force = madd(points[bp1i].force, dir, -kd);
    }

    #[allow(clippy::too_many_arguments)]
    fn calc_forces_slice(
        &mut self,
        forcetime: f32,
        timenow: f32,
        range: std::ops::Range<usize>,
        env: &ForceEnv,
        do_deflector: bool,
        fieldfactor: f32,
        windfactor: f32,
    ) {
        let do_self = self.softflag & OB_SB_EDGES != 0
            && !self.springs.is_empty()
            && self.softflag & OB_SB_SELF != 0;
        let do_spring_coll = do_deflector
            && self.softflag & OB_SB_EDGES != 0
            && self.softflag & OB_SB_EDGECOLL != 0;
        let do_aero = self.settings.aeroedge != 0 && self.softflag & OB_SB_EDGES != 0;
        // Snapshots keep the slice from observing half-updated neighbours.
        let snapshot: Vec<(Vec3, Vec3, f32, Vec<usize>)> = self
            .points
            .iter()
            .map(|bp| (bp.pos, bp.vec, bp.colball, bp.springs.clone()))
            .collect();
        let springs = self.springs.clone();
        let colliders = self.scratch.colliders.clone();
        for idx in range {
            self.points[idx].force = [0.0; 3];
            if do_self {
                let bp_pos = snapshot[idx].0;
                let bp_vec = snapshot[idx].1;
                let bp_ball = snapshot[idx].2;
                let mass = self.final_mass(&self.points[idx].clone());
                for (oi, (opos, ovec, oball, osprings)) in snapshot.iter().enumerate() {
                    let _ = oi;
                    let compare = oball + bp_ball;
                    let def = sub(bp_pos, *opos);
                    if def[0].abs() > compare || def[1].abs() > compare || def[2].abs() > compare {
                        continue;
                    }
                    let (def_n, distance) = normalize(def);
                    if distance < compare && distance > 0.0 {
                        let attached = osprings.iter().any(|&si| {
                            springs[si].v1 == idx || springs[si].v2 == idx
                        });
                        if !attached {
                            let bstune = self.settings.ballstiff;
                            let f = bstune / distance
                                + bstune / (compare * compare) * distance
                                - 2.0 * bstune / compare;
                            let velcenter = mid(bp_vec, *ovec);
                            let dvel = scale(sub(velcenter, bp_vec), mass);
                            self.points[idx].force = madd(
                                self.points[idx].force,
                                def_n,
                                f * (1.0 - self.settings.balldamp),
                            );
                            self.points[idx].force =
                                madd(self.points[idx].force, dvel, self.settings.balldamp);
                        }
                    }
                }
            }
            if self.final_goal(&self.points[idx].clone()) >= SOFTGOALSNAP {
                continue;
            }
            // Goal spring + damping.
            if self.softflag & OB_SB_GOAL != 0 {
                let bp = self.points[idx].clone();
                let aux = sub(bp.pos, bp.orig_t);
                let ks = 1.0 / (1.0 - self.final_goal(&bp) * self.settings.goalspring) - 1.0;
                self.points[idx].force = madd(self.points[idx].force, aux, -ks);
                let velgoal = sub(bp.orig_s, bp.orig_e);
                let kd = self.settings.goalfrict * fric_force_scale();
                if forcetime > 0.0 {
                    let a = add(velgoal, bp.vec);
                    self.points[idx].force = madd(self.points[idx].force, a, -kd);
                } else {
                    let a = sub(velgoal, bp.vec);
                    self.points[idx].force = madd(self.points[idx].force, a, -kd);
                }
            }
            // Gravity.
            if let Some(gravity) = env.gravity {
                let mass = self.final_mass(&self.points[idx].clone());
                let g = scale(
                    gravity,
                    grav_force_scale() * mass * env.global_gravity_weight,
                );
                self.points[idx].force = add(self.points[idx].force, g);
            }
            // Effector field + media friction.
            if let Some(forces) = &env.effector_force {
                if let Some(&force) = forces.get(idx) {
                    self.points[idx].force =
                        madd(self.points[idx].force, force, fieldfactor * fric_force_scale());
                }
                let speed = env
                    .effector_speed
                    .as_ref()
                    .and_then(|s| s.get(idx).copied())
                    .unwrap_or([0.0; 3]);
                let kd = self.settings.mediafrict * fric_force_scale();
                let vec = self.points[idx].vec;
                let drag = add(vec, scale(speed, windfactor / fric_force_scale()));
                self.points[idx].force = madd(self.points[idx].force, drag, -kd);
            } else {
                let kd = self.settings.mediafrict * fric_force_scale();
                let vec = self.points[idx].vec;
                self.points[idx].force = madd(self.points[idx].force, vec, -kd);
            }
            // Collider deflection.
            self.points[idx].choke = 0.0;
            self.points[idx].choke2 = 0.0;
            self.points[idx].loc_flag &= !SBF_DOFUZZY;
            if do_deflector && self.points[idx].loc_flag & SBF_OUTOFCOLLISION == 0 {
                let hit = detect_vertex_collision(self.points[idx].pos, &colliders, timenow);
                if hit.deflected != 0 {
                    if hit.intrusion < 0.0 {
                        self.scratch.flag |= SBF_DOFUZZY;
                        self.points[idx].loc_flag |= SBF_DOFUZZY;
                        self.points[idx].choke = self.settings.choke as f32 * 0.01;
                    }
                    let cfforce = sub(self.points[idx].vec, hit.collider_vel);
                    self.points[idx].force =
                        madd(self.points[idx].force, cfforce, -hit.damp * 50.0);
                    self.points[idx].force = add(self.points[idx].force, hit.force);
                }
            }
            // Springs.
            if self.softflag & OB_SB_EDGES != 0 && !springs.is_empty() {
                let list = self.points[idx].springs.clone();
                for si in list {
                    let bs = springs[si];
                    if do_spring_coll || do_aero {
                        self.points[idx].force = add(self.points[idx].force, bs.ext_force);
                        if bs.flag & BSF_INTERSECT != 0 {
                            self.points[idx].choke = bs.cf;
                        }
                    }
                    // Split borrow: spring_force needs &self and &mut points.
                    let settings = self.settings.clone();
                    let softflag = self.softflag;
                    let tmp = SoftBodySim {
                        settings,
                        softflag,
                        points: Vec::new(),
                        springs: Vec::new(),
                        scratch: Scratch::default(),
                        lcom: [0.0; 3],
                        lrot: [[0.0; 3]; 3],
                        lscale: [[0.0; 3]; 3],
                        last_frame: 0,
                        interrupt: false,
                    };
                    tmp.spring_force(idx, &bs, &mut self.points);
                }
            }
        }
    }

    fn calc_forces(&mut self, forcetime: f32, timenow: f32, env: &ForceEnv) {
        let fieldfactor = -1.0f32;
        let windfactor = 0.25f32;
        let mut do_deflector = self.has_external_colliders();
        let do_spring_coll = do_deflector
            && self.softflag & OB_SB_EDGES != 0
            && self.softflag & OB_SB_EDGECOLL != 0;
        let do_aero = self.settings.aeroedge != 0 && self.softflag & OB_SB_EDGES != 0;
        if do_spring_coll || do_aero {
            self.scan_ext_spring_forces(timenow, env);
        }
        if do_deflector {
            do_deflector = detect_aabb_collision(self) != 0;
        }
        let n = self.points.len();
        self.calc_forces_slice(forcetime, timenow, 0..n, env, do_deflector, fieldfactor, windfactor);
        if self.softflag & OB_SB_FACECOLL != 0 {
            self.scan_ext_face_forces(timenow);
        }
    }

    /// Euler (mode 0), Heun predictor (1) or corrector (2) step.
    /// Returns the error estimate when requested.
    fn apply_forces(&mut self, forcetime_in: f32, mode: i32, mid_flags: i32) -> f32 {
        let forcetime = forcetime_in * self.time_scale();
        let mut aabbmin = [1e20f32; 3];
        let mut aabbmax = [-1e20f32; 3];
        let mut maxerrpos = 0.0f32;
        let mut maxerrvel = 0.0f32;
        let mut fuzzy = false;
        for i in 0..self.points.len() {
            let mass = self.final_mass(&self.points[i].clone());
            let timeovermass = if mass > 0.009999 {
                forcetime / mass
            } else {
                forcetime / 0.009999
            };
            if self.final_goal(&self.points[i].clone()) < SOFTGOALSNAP {
                let mut dx = if mid_flags & MID_PRESERVE != 0 {
                    self.points[i].vec
                } else {
                    [0.0; 3]
                };
                self.points[i].force = scale(self.points[i].force, timeovermass);
                let dv = self.points[i].force;
                if mode == 1 {
                    self.points[i].prev_vec = self.points[i].vec;
                    self.points[i].prev_dv = dv;
                }
                if mode == 2 {
                    let prev_vec = self.points[i].prev_vec;
                    let prev_dv = self.points[i].prev_dv;
                    self.points[i].vec = add(prev_vec, scale(add(dv, prev_dv), 0.5));
                    for k in 0..3 {
                        maxerrvel = maxerrvel.max((dv[k] - prev_dv[k]).abs());
                    }
                } else {
                    self.points[i].vec = add(self.points[i].vec, self.points[i].force);
                }
                if mid_flags & MID_PRESERVE == 0 {
                    dx = self.points[i].vec;
                }
                dx = scale(dx, forcetime);
                if mode == 1 {
                    self.points[i].prev_pos = self.points[i].pos;
                    self.points[i].prev_dx = dx;
                }
                if mode == 2 {
                    let prev_pos = self.points[i].prev_pos;
                    let prev_dx = self.points[i].prev_dx;
                    self.points[i].pos = add(prev_pos, scale(add(dx, prev_dx), 0.5));
                    for k in 0..3 {
                        maxerrpos = maxerrpos.max((dx[k] - prev_dx[k]).abs());
                    }
                    if self.points[i].choke2 > 0.0 {
                        let c = self.points[i].choke2;
                        self.points[i].vec = scale(self.points[i].vec, 1.0 - c);
                    }
                    if self.points[i].choke > 0.0 {
                        let c = self.points[i].choke;
                        self.points[i].vec = scale(self.points[i].vec, 1.0 - c);
                    }
                } else {
                    self.points[i].pos = add(self.points[i].pos, dx);
                }
            }
            let pos = self.points[i].pos;
            for k in 0..3 {
                aabbmin[k] = aabbmin[k].min(pos[k]);
                aabbmax[k] = aabbmax[k].max(pos[k]);
            }
            if self.points[i].loc_flag & SBF_DOFUZZY != 0 {
                fuzzy = true;
            }
        }
        self.scratch.aabbmin = aabbmin;
        self.scratch.aabbmax = aabbmax;
        let mut err = if self.settings.solverflags & SBSO_OLDERR != 0 {
            maxerrpos.max(maxerrvel)
        } else {
            maxerrpos
        };
        if fuzzy && self.settings.fuzzyness != 0 {
            err /= self.settings.fuzzyness as f32;
        }
        err
    }

    fn restore_prev_step(&mut self) {
        for bp in self.points.iter_mut() {
            bp.vec = bp.prev_vec;
            bp.pos = bp.prev_pos;
        }
    }

    fn apply_goalsnap(&mut self) {
        for i in 0..self.points.len() {
            if self.final_goal(&self.points[i].clone()) >= SOFTGOALSNAP {
                self.points[i].prev_pos = self.points[i].pos;
                self.points[i].pos = self.points[i].orig_t;
            }
        }
    }

    fn apply_spring_memory(&mut self) {
        if self.springs.is_empty() {
            return;
        }
        let b = self.settings.plastic as f32;
        for si in 0..self.springs.len() {
            let (v1, v2) = (self.springs[si].v1, self.springs[si].v2);
            let l = len(sub(self.points[v1].pos, self.points[v2].pos));
            if l == 0.0 {
                continue;
            }
            let r = self.springs[si].len / l;
            if r > 1.05 || r < 0.95 {
                self.springs[si].len = ((100.0 - b) * self.springs[si].len + b * l) / 100.0;
            }
        }
    }

    fn interpolate_exciter(&mut self, timescale: i32, time: i32) {
        let f = time as f32 / timescale as f32;
        for i in 0..self.points.len() {
            let (s, e) = (self.points[i].orig_s, self.points[i].orig_e);
            self.points[i].orig_t = madd(s, sub(e, s), f);
            if self.final_goal(&self.points[i].clone()) >= SOFTGOALSNAP {
                self.points[i].vec = sub(e, s);
            }
        }
    }

    fn update_positions(&mut self, vertex_cos: &[Vec3], object_to_world: &Mat4) {
        for (i, bp) in self.points.iter_mut().enumerate() {
            if i >= vertex_cos.len() {
                break;
            }
            bp.orig_s = bp.orig_e;
            bp.orig_e = mat4_mul_point(object_to_world, vertex_cos[i]);
            bp.orig_t = bp.orig_e;
        }
    }

    /// Estimate centre/rotation/scale from reference vs current cloud
    /// via polar decomposition of the cross-covariance.
    pub fn estimate_transform(&mut self) {
        let n = self.points.len().min(self.scratch.reference.ivert.len());
        if n == 0 {
            return;
        }
        let mut com = [0.0; 3];
        let mut rcom = [0.0; 3];
        for i in 0..n {
            com = add(com, self.points[i].pos);
            rcom = add(rcom, self.scratch.reference.ivert[i].pos);
        }
        com = scale(com, 1.0 / n as f32);
        rcom = scale(rcom, 1.0 / n as f32);
        // Cross-covariance H = sum (r - rcom)(p - com)^T.
        let mut h = [[0.0f32; 3]; 3];
        let mut rr = [[0.0f32; 3]; 3];
        for i in 0..n {
            let p = sub(self.points[i].pos, com);
            let r = sub(self.scratch.reference.ivert[i].pos, rcom);
            for a in 0..3 {
                for b in 0..3 {
                    h[a][b] += r[a] * p[b];
                    rr[a][b] += r[a] * r[b];
                }
            }
        }
        // Rotation = polar factor of H^T via Newton iteration.
        let mut rot = transpose3(h);
        for _ in 0..16 {
            let inv_t = transpose3(inverse3(rot));
            let mut next = [[0.0; 3]; 3];
            for a in 0..3 {
                for b in 0..3 {
                    next[a][b] = 0.5 * (rot[a][b] + inv_t[a][b]);
                }
            }
            rot = next;
        }
        // Scale from R^T * (H^T * (R R^T)^-1)-style fit, simplified to
        // per-axis variance ratios in the rotated frame.
        let mut scale_m = [[0.0f32; 3]; 3];
        for a in 0..3 {
            scale_m[a][a] = if rr[a][a] > 0.0 {
                (h[a][a] / rr[a][a]).abs().max(f32::EPSILON)
            } else {
                1.0
            };
        }
        self.lcom = com;
        self.lrot = rot;
        self.lscale = scale_m;
    }

    fn reset(&mut self, vertex_cos: &[Vec3], object_to_world: &Mat4, faces: &[Vec<usize>]) {
        for (i, bp) in self.points.iter_mut().enumerate() {
            if i >= vertex_cos.len() {
                break;
            }
            bp.pos = mat4_mul_point(object_to_world, vertex_cos[i]);
            bp.orig_s = bp.pos;
            bp.orig_e = bp.pos;
            bp.orig_t = bp.pos;
            bp.vec = [0.0; 3];
            bp.prev_pos = bp.pos;
            bp.prev_vec = bp.vec;
            bp.prev_dx = bp.vec;
            bp.prev_dv = bp.vec;
        }
        let colliders = std::mem::take(&mut self.scratch.colliders);
        self.scratch = Scratch::default();
        self.scratch.colliders = colliders;
        self.scratch.needs_to_build_collider = true;
        self.lcom = [0.0; 3];
        self.lrot = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        self.lscale = self.lrot;
        self.reference_to_scratch();
        self.estimate_transform();
        self.estimate_transform();
        if self.softflag & OB_SB_FACECOLL != 0 {
            self.mesh_faces_to_scratch(faces);
        }
    }

    /// Adaptive Heun step over `dtime` frames (solver ids 0 and 1;
    /// other ids are no-ops upstream). Returns sub-steps taken.
    pub fn step(&mut self, dtime: f32, env: &ForceEnv) -> i32 {
        if dtime < 0.0 || dtime > 10.5 {
            return 0;
        }
        if self.settings.solver_id >= 2 {
            if self.settings.plastic != 0 {
                self.apply_spring_memory();
            }
            return 0;
        }
        let tol = self.settings.rklimit;
        let mut forcetimemax = 1.0f32;
        let mut forcetimemin = 0.01f32;
        if self.settings.minloops > 0 {
            forcetimemax = dtime / self.settings.minloops as f32;
        }
        if self.settings.maxloops > 0 {
            forcetimemin = dtime / self.settings.maxloops as f32;
        }
        let mid_flags = if self.settings.solver_id > 0 { MID_PRESERVE } else { 0 };
        let mut forcetime = forcetimemax;
        let mut timedone = 0.0f32;
        let mut loops = 0i32;
        while timedone.abs() < dtime.abs() && loops < 2000 {
            self.interpolate_exciter(200, (200.0 * (timedone / dtime)) as i32);
            self.scratch.flag &= !SBF_DOFUZZY;
            self.calc_forces(forcetime, timedone / dtime, env);
            self.apply_forces(forcetime, 1, mid_flags);
            self.calc_forces(forcetime, timedone / dtime, env);
            let err = self.apply_forces(forcetime, 2, mid_flags);
            self.apply_goalsnap();
            if err > tol {
                if forcetime > forcetimemin {
                    forcetime = (forcetime / 2.0).max(forcetimemin);
                    self.restore_prev_step();
                } else {
                    timedone += forcetime;
                }
            } else {
                let mut newtime = forcetime * 1.1;
                if self.scratch.flag & SBF_DOFUZZY != 0 || err > tol / 2.0 {
                    newtime = forcetime;
                }
                timedone += forcetime;
                newtime = forcetimemax.min(newtime.max(forcetimemin));
                forcetime = if forcetime > 0.0 {
                    (dtime - timedone).min(newtime)
                } else {
                    (dtime - timedone).max(newtime)
                };
            }
            loops += 1;
            if self.interrupt {
                break;
            }
        }
        let _ = HEUNWARNLIMIT;
        self.interpolate_exciter(2, 2);
        self.apply_goalsnap();
        if self.settings.plastic != 0 {
            self.apply_spring_memory();
        }
        loops
    }

    /// Frame-level driver without point cache: build on first use,
    /// reset at the start frame, simulate only consecutive frames.
    /// Returns true when positions were written back.
    #[allow(clippy::too_many_arguments)]
    pub fn object_step(
        &mut self,
        frame: i32,
        start_frame: i32,
        end_frame: i32,
        timescale: f32,
        vertex_cos: &mut [Vec3],
        object_to_world: &Mat4,
        world_to_object: &Mat4,
        build: &dyn Fn(&mut SoftBodySim),
        faces: &[Vec<usize>],
        env: &ForceEnv,
    ) -> bool {
        if !self.points.is_empty() && vertex_cos.len() != self.points.len() {
            return false;
        }
        if frame < start_frame {
            return false;
        }
        let frame = frame.min(end_frame);
        if self.points.is_empty()
            || (self.softflag & OB_SB_EDGES != 0 && self.springs.is_empty())
        {
            build(self);
            self.update_positions(vertex_cos, object_to_world);
            self.reset(vertex_cos, object_to_world, faces);
        }
        if self.points.is_empty() {
            return false;
        }
        if frame == start_frame {
            self.update_positions(vertex_cos, object_to_world);
            self.last_frame = frame;
            return false;
        }
        if frame != self.last_frame + 1 {
            return false;
        }
        let framedelta = frame - self.last_frame;
        self.update_positions(vertex_cos, object_to_world);
        self.step(framedelta as f32 * timescale, env);
        self.to_object(vertex_cos, world_to_object, false);
        self.last_frame = frame;
        true
    }
}

fn transpose3(m: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = m[j][i];
        }
    }
    r
}
fn inverse3(m: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    if det.abs() < 1e-20 {
        return [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    }
    let inv = 1.0 / det;
    let mut r = [[0.0; 3]; 3];
    r[0][0] = (m[1][1] * m[2][2] - m[1][2] * m[2][1]) * inv;
    r[0][1] = (m[0][2] * m[2][1] - m[0][1] * m[2][2]) * inv;
    r[0][2] = (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * inv;
    r[1][0] = (m[1][2] * m[2][0] - m[1][0] * m[2][2]) * inv;
    r[1][1] = (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * inv;
    r[1][2] = (m[0][2] * m[1][0] - m[0][0] * m[1][2]) * inv;
    r[2][0] = (m[1][0] * m[2][1] - m[1][1] * m[2][0]) * inv;
    r[2][1] = (m[0][1] * m[2][0] - m[0][0] * m[2][1]) * inv;
    r[2][2] = (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * inv;
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_point_sim() -> SoftBodySim {
        let mut sim = SoftBodySim::new();
        sim.softflag = OB_SB_EDGES;
        sim.settings.mediafrict = 0.0;
        let positions = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
        sim.mesh_to_softbody(
            &positions,
            &[[0, 1]],
            &[],
            None,
            None,
            None,
            &MAT4_IDENTITY,
        );
        sim.reset(&positions, &MAT4_IDENTITY, &[]);
        sim
    }

    #[test]
    fn defaults_match_sb_new() {
        let s = SoftBodySettings::default();
        assert_eq!(s.nodemass, 1.0);
        assert_eq!(s.grav, 9.8);
        assert_eq!(s.defgoal, 0.7);
        assert_eq!(s.sbc_mode, SBC_MODE_AVG);
        assert_eq!(s.minloops, 10);
        assert_eq!(s.maxloops, 300);
        assert!(s.solverflags & SBSO_OLDERR != 0);
    }

    #[test]
    fn final_goal_quartic_and_mass() {
        let mut sim = SoftBodySim::new();
        sim.softflag = OB_SB_GOAL;
        let mut bp = BodyPoint::default();
        bp.goal = 0.5;
        assert!((sim.final_goal(&bp) - 0.0625).abs() < 1e-6);
        bp.goal = -1.0;
        assert_eq!(sim.final_goal(&bp), 0.0);
        sim.softflag = 0;
        bp.goal = 1.0;
        assert_eq!(sim.final_goal(&bp), 0.0);
        bp.mass = 2.0;
        sim.settings.nodemass = 3.0;
        assert_eq!(sim.final_mass(&bp), 6.0);
    }

    #[test]
    fn stretched_spring_pulls_points_together() {
        let mut sim = two_point_sim();
        sim.points[1].pos = [2.0, 0.0, 0.0];
        let env = ForceEnv::default();
        sim.calc_forces(0.1, 0.0, &env);
        assert!(sim.points[0].force[0] > 0.0, "left point pulled right");
        assert!(sim.points[1].force[0] < 0.0, "right point pulled left");
    }

    #[test]
    fn gravity_accelerates_down() {
        let mut sim = two_point_sim();
        sim.softflag = 0;
        let env = ForceEnv {
            gravity: Some([0.0, 0.0, -9.8]),
            global_gravity_weight: 1.0,
            ..Default::default()
        };
        let loops = sim.step(1.0, &env);
        assert!(loops > 0);
        assert!(sim.points[0].pos[2] < 0.0);
        assert!(sim.points[0].vec[2] < 0.0);
    }

    #[test]
    fn goal_snap_pins_point() {
        let mut sim = SoftBodySim::new();
        sim.softflag = OB_SB_GOAL;
        sim.settings.defgoal = 1.0;
        sim.settings.maxgoal = 1.0;
        let positions = vec![[0.0, 0.0, 0.0]];
        sim.mesh_to_softbody(&positions, &[], &[], None, None, None, &MAT4_IDENTITY);
        sim.reset(&positions, &MAT4_IDENTITY, &[]);
        sim.points[0].orig_e = [1.0, 0.0, 0.0];
        let env = ForceEnv { gravity: Some([0.0, 0.0, -9.8]), global_gravity_weight: 1.0, ..Default::default() };
        sim.step(1.0, &env);
        assert!((sim.points[0].pos[0] - 1.0).abs() < 1e-5);
        assert!(sim.points[0].pos[2].abs() < 1e-5);
    }

    #[test]
    fn quad_diag_and_collision_balls() {
        let mut sim = SoftBodySim::new();
        sim.softflag = OB_SB_EDGES | OB_SB_QUADS | OB_SB_SELF;
        let positions = vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ];
        let edges = [[0, 1], [1, 2], [2, 3], [3, 0]];
        let faces = vec![vec![0, 1, 2, 3]];
        assert_eq!(count_mesh_quads(&faces), 1);
        sim.mesh_to_softbody(&positions, &edges, &faces, None, None, None, &MAT4_IDENTITY);
        assert_eq!(sim.springs.len(), 6);
        assert!(sim.springs.iter().filter(|s| s.spring_type == SpringType::StiffQuad).count() == 2);
        // AVG mode: mean edge length 1 * colball 0.49.
        assert!((sim.points[0].colball - 0.49).abs() < 1e-6);
    }

    #[test]
    fn collider_bounds_and_vertex_deflection() {
        let params = DeflectParams {
            deflect: true,
            sb_damp: 0.5,
            sb_inner_thickness: 0.5,
            sb_outer_thickness: 0.5,
        };
        let ccd = CcdMesh::make(
            7,
            params,
            vec![[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [0.0, 1.0, 0.0]],
            vec![[0, 1, 2]],
        )
        .unwrap();
        assert_eq!(ccd.safety, CCD_SAFETY);
        assert!((ccd.bbmin[2] + 0.5).abs() < 1e-6);
        // Point just above the face centre is pushed up (+z).
        let hit = detect_vertex_collision([0.0, -0.2, 0.1], &[ccd], 0.0);
        assert_eq!(hit.deflected, 3);
        assert!(hit.force[2] > 0.0);
        assert!(hit.intrusion > 0.0);
    }

    #[test]
    fn lattice_spring_count() {
        let mut sim = SoftBodySim::new();
        sim.softflag = OB_SB_EDGES;
        let mut positions = Vec::new();
        for w in 0..2 {
            for v in 0..2 {
                for u in 0..2 {
                    positions.push([u as f32, v as f32, w as f32]);
                }
            }
        }
        sim.lattice_to_softbody(
            [2, 2, 2],
            &positions,
            None,
            None,
            None,
            None,
            &MAT4_IDENTITY,
        );
        assert_eq!(sim.points.len(), 8);
        assert_eq!(sim.springs.len(), 12);
    }

    #[test]
    fn step_rejects_out_of_range_dtime() {
        let mut sim = two_point_sim();
        assert_eq!(sim.step(-1.0, &ForceEnv::default()), 0);
        assert_eq!(sim.step(11.0, &ForceEnv::default()), 0);
    }

    #[test]
    fn spring_memory_plasticity() {
        let mut sim = two_point_sim();
        sim.settings.plastic = 50;
        sim.points[1].pos = [2.0, 0.0, 0.0];
        sim.apply_spring_memory();
        assert!((sim.springs[0].len - 1.5).abs() < 1e-6);
    }
}
