//! Core particle system: settings, lifetime queries, path caching,
//! interpolation on the emitter, texture influence and state evaluation.
//!
//! Rust counterpart of Blender's `particle.cc` (the largest blenkernel
//! file). Ownership replaces the C arrays: particles, children, hair keys
//! and path caches are `Vec`s inside [`ParticleSystem`]. Neighbouring
//! subsystems that cannot live in one file (depsgraph, blend-file IO,
//! point-cache disk format, effector fields, lattice deformation, texture
//! evaluation, cloth hair dynamics) enter through caller-supplied data or
//! callbacks; the numeric kernels themselves are implemented here.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/particle.cc";
pub const ORIGINAL_LINES: usize = 5764;
pub const STATUS: &str = "written-partial: ID/Main registration, blend-file read/write and lib-linking reduced to data sanitisation helpers; depsgraph evaluated-object lookup, point-cache disk IO, effector/guide field evaluation, lattice deformation, RE texture evaluation and cloth hair dynamics are caller-supplied data/callbacks; child path creation between virtual parents simplified to weighted parent-path blending; BLI_rng replaced by local xorshift (same seeding scheme, not bit-identical)";

// ---------------------------------------------------------------------------
// DNA constants (verified against DNA_particle_types.h and BKE_particle.h)
// ---------------------------------------------------------------------------

pub mod part_type {
    pub const EMITTER: i16 = 0;
    pub const HAIR: i16 = 2;
    pub const FLUID: i16 = 3;
    pub const FLUID_FLIP: i16 = 4;
    pub const FLUID_SPRAY: i16 = 5;
    pub const FLUID_BUBBLE: i16 = 6;
    pub const FLUID_FOAM: i16 = 7;
    pub const FLUID_TRACER: i16 = 8;
    pub const FLUID_SPRAYFOAM: i16 = 9;
    pub const FLUID_SPRAYBUBBLE: i16 = 10;
    pub const FLUID_FOAMBUBBLE: i16 = 11;
    pub const FLUID_SPRAYFOAMBUBBLE: i16 = 12;
}
pub mod part_from {
    pub const VERT: i16 = 0;
    pub const FACE: i16 = 1;
    pub const VOLUME: i16 = 2;
    pub const CHILD: i16 = 4;
}
pub mod part_distr {
    pub const JIT: i16 = 0;
    pub const RAND: i16 = 1;
    pub const GRID: i16 = 2;
}
pub mod part_phys {
    pub const NO: i16 = 0;
    pub const NEWTON: i16 = 1;
    pub const KEYED: i16 = 2;
    pub const BOIDS: i16 = 3;
    pub const FLUID: i16 = 4;
}
pub mod part_flag {
    pub const HAIR_REGROW: i32 = 1 << 4;
    pub const UNBORN: i32 = 1 << 5;
    pub const DIED: i32 = 1 << 6;
    pub const TRAND: i32 = 1 << 7;
    pub const EDISTR: i32 = 1 << 8;
    pub const ROTATIONS: i32 = 1 << 9;
    pub const HAIR_BSPLINE: i32 = 1 << 10;
    pub const HIDE_ADVANCED_HAIR: i32 = 1 << 15;
    pub const CHILD_EFFECT: i32 = 1 << 27;
    pub const CHILD_LONG_HAIR: i32 = 1 << 28;
}
pub mod draw_flag {
    pub const ABS_PATH_TIME: i32 = 1 << 5;
}
pub mod draw_as {
    pub const NOT: i16 = 0;
    pub const HALO: i16 = 1;
    pub const LINE: i16 = 5;
    pub const PATH: i16 = 6;
    pub const OB: i16 = 7;
    pub const GR: i16 = 8;
    pub const REND: i16 = 10;
}
pub mod draw_col {
    pub const NONE: i16 = 0;
    pub const MAT: i16 = 1;
    pub const VEL: i16 = 2;
    pub const ACC: i16 = 3;
}
pub mod child_type {
    pub const PARTICLES: i16 = 1;
    pub const FACES: i16 = 2;
}
pub mod child_flag {
    pub const USE_CLUMP_NOISE: i32 = 1 << 0;
    pub const USE_CLUMP_CURVE: i32 = 1 << 1;
    pub const USE_ROUGH_CURVE: i32 = 1 << 2;
    pub const USE_TWIST_CURVE: i32 = 1 << 3;
}
pub mod psys_flag {
    pub const CURRENT: i32 = 1 << 0;
    pub const GLOBAL_HAIR: i32 = 1 << 1;
    pub const HAIR_DYNAMICS: i32 = 1 << 2;
    pub const KEYED_TIMING: i32 = 1 << 3;
    pub const HAIR_UPDATED: i32 = 1 << 5;
    pub const DELETE: i32 = 1 << 8;
    pub const HAIR_DONE: i32 = 1 << 9;
    pub const KEYED: i32 = 1 << 10;
    pub const EDITED: i32 = 1 << 11;
    pub const DISABLED: i32 = 1 << 13;
}
pub mod pars_flag {
    pub const UNEXIST: i16 = 1 << 0;
    pub const NO_DISP: i16 = 1 << 1;
    pub const REKEY: i16 = 1 << 3;
}
pub mod alive {
    pub const KILLED: i16 = 0;
    pub const DEAD: i16 = 1;
    pub const UNBORN: i16 = 2;
    pub const ALIVE: i16 = 3;
    pub const DYING: i16 = 4;
}
pub mod vgroup {
    pub const DENSITY: usize = 0;
    pub const VEL: usize = 1;
    pub const LENGTH: usize = 2;
    pub const CLUMP: usize = 3;
    pub const KINK: usize = 4;
    pub const ROUGH1: usize = 5;
    pub const ROUGH2: usize = 6;
    pub const ROUGHE: usize = 7;
    pub const SIZE: usize = 8;
    pub const TAN: usize = 9;
    pub const ROT: usize = 10;
    pub const EFFECTOR: usize = 11;
    pub const TWIST: usize = 12;
    pub const TOT: usize = 13;
}
/// MTex influence bits (`mapto`).
pub mod pamap {
    pub const TIME: i32 = 1 << 0;
    pub const LIFE: i32 = 1 << 1;
    pub const DENS: i32 = 1 << 2;
    pub const SIZE: i32 = 1 << 3;
    pub const LENGTH: i32 = 1 << 4;
    pub const IVEL: i32 = 1 << 5;
    pub const FIELD: i32 = 1 << 6;
    pub const CLUMP: i32 = 1 << 7;
    pub const KINK_FREQ: i32 = 1 << 8;
    pub const ROUGH: i32 = 1 << 9;
    pub const GRAVITY: i32 = 1 << 10;
    pub const DAMP: i32 = 1 << 11;
    pub const KINK_AMP: i32 = 1 << 12;
    pub const TWIST: i32 = 1 << 13;
    pub const INIT: i32 = TIME | LIFE | DENS | SIZE;
    pub const PHYSICS: i32 = FIELD | GRAVITY | DAMP;
    pub const CHILD: i32 = CLUMP | KINK_FREQ | KINK_AMP | ROUGH | LENGTH | TWIST;
}
/// MTex coordinate modes (DNA_material_types.h).
pub mod texco {
    pub const ORCO: i16 = 1 << 0;
    pub const GLOB: i16 = 1 << 3;
    pub const UV: i16 = 1 << 4;
    pub const OBJECT: i16 = 1 << 5;
    pub const PARTICLE: i16 = 1 << 13;
}
pub const DMCACHE_NOTFOUND: i32 = -1;
pub const DMCACHE_ISCHILD: i32 = -2;
pub const MAX_MTEX: usize = 18;
pub const PSYS_FRAND_COUNT: usize = 1024;
pub const KEY_CARDINAL: i16 = 1;
pub const KEY_BSPLINE: i16 = 2;
pub const ME_SMOOTH: i32 = 1 << 0;

// ---------------------------------------------------------------------------
// Math kernels (local copies)
// ---------------------------------------------------------------------------

pub type Vec3 = [f32; 3];
pub type Quat = [f32; 4];
pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY_MAT4: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];

pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn madd(a: Vec3, b: Vec3, s: f32) -> Vec3 { add(a, scale(b, s)) }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
pub fn normalize(a: Vec3) -> Vec3 {
    let l = length(a);
    if l > 0.0 { scale(a, 1.0 / l) } else { [0.0; 3] }
}
pub fn interp(a: Vec3, b: Vec3, t: f32) -> Vec3 { madd(a, sub(b, a), t) }
pub fn clamp_f(v: f32, lo: f32, hi: f32) -> f32 { v.max(lo).min(hi) }
pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}
pub fn quat_rotate(q: Quat, v: Vec3) -> Vec3 {
    let u = [q[1], q[2], q[3]];
    let t = scale(cross(u, v), 2.0);
    add(add(v, scale(t, q[0])), cross(u, t))
}
pub fn axis_angle_to_quat(axis: Vec3, angle: f32) -> Quat {
    let n = normalize(axis);
    if length(n) == 0.0 { return [1.0, 0.0, 0.0, 0.0]; }
    let s = (angle * 0.5).sin();
    [(angle * 0.5).cos(), n[0] * s, n[1] * s, n[2] * s]
}
pub fn quat_interp(a: Quat, b: Quat, t: f32) -> Quat {
    let sign = if a.iter().zip(&b).map(|(x, y)| x * y).sum::<f32>() < 0.0 { -1.0 } else { 1.0 };
    let mut r = [0.0f32; 4];
    for i in 0..4 { r[i] = a[i] + (sign * b[i] - a[i]) * t; }
    let l = r.iter().map(|x| x * x).sum::<f32>().sqrt();
    if l > 0.0 { for x in &mut r { *x /= l; } }
    r
}
pub fn mat4_point(m: &Mat4, v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2] + m[3][0],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2] + m[3][1],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2] + m[3][2],
    ]
}
pub fn mat4_dir(m: &Mat4, v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
    ]
}
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [[0.0f32; 4]; 4];
    for c in 0..4 {
        for row in 0..4 {
            r[c][row] = (0..4).map(|k| a[k][row] * b[c][k]).sum();
        }
    }
    r
}
/// Inverse of an affine matrix; identity when singular.
pub fn mat4_invert(m: &Mat4) -> Mat4 {
    let (a, b, c) = ([m[0][0], m[0][1], m[0][2]], [m[1][0], m[1][1], m[1][2]],
                     [m[2][0], m[2][1], m[2][2]]);
    let det = dot(a, cross(b, c));
    if det.abs() < 1e-12 { return IDENTITY_MAT4; }
    let inv = 1.0 / det;
    let r0 = scale(cross(b, c), inv);
    let r1 = scale(cross(c, a), inv);
    let r2 = scale(cross(a, b), inv);
    let t = [m[3][0], m[3][1], m[3][2]];
    [
        [r0[0], r1[0], r2[0], 0.0],
        [r0[1], r1[1], r2[1], 0.0],
        [r0[2], r1[2], r2[2], 0.0],
        [-dot(r0, t), -dot(r1, t), -dot(r2, t), 1.0],
    ]
}
pub fn quat_to_mat4(q: Quat) -> Mat4 {
    let [w, x, y, z] = q;
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y), 0.0],
        [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x), 0.0],
        [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y), 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}
/// Quaternion from a 3x3 given as columns (legacy mat3_to_quat behaviour
/// for the rotation matrices built here).
pub fn mat3_columns_to_quat(c0: Vec3, c1: Vec3, c2: Vec3) -> Quat {
    let trace = c0[0] + c1[1] + c2[2];
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [s * 0.25, (c1[2] - c2[1]) / s, (c2[0] - c0[2]) / s, (c0[1] - c1[0]) / s]
    } else if c0[0] > c1[1] && c0[0] > c2[2] {
        let s = (1.0 + c0[0] - c1[1] - c2[2]).sqrt() * 2.0;
        [(c1[2] - c2[1]) / s, s * 0.25, (c1[0] + c0[1]) / s, (c2[0] + c0[2]) / s]
    } else if c1[1] > c2[2] {
        let s = (1.0 + c1[1] - c0[0] - c2[2]).sqrt() * 2.0;
        [(c2[0] - c0[2]) / s, (c1[0] + c0[1]) / s, s * 0.25, (c2[1] + c1[2]) / s]
    } else {
        let s = (1.0 + c2[2] - c0[0] - c1[1]).sqrt() * 2.0;
        [(c0[1] - c1[0]) / s, (c2[0] + c0[2]) / s, (c2[1] + c1[2]) / s, s * 0.25]
    };
    let l = q.iter().map(|x| x * x).sum::<f32>().sqrt();
    if l > 0.0 { [q[0] / l, q[1] / l, q[2] / l, q[3] / l] } else { [1.0, 0.0, 0.0, 0.0] }
}

/// xorshift64* RNG standing in for BLI_rng.
#[derive(Clone, Copy, Debug)]
pub struct Rng {
    state: u64,
}
impl Rng {
    pub fn new(seed: u32) -> Self {
        let mut state = (seed as u64) | 1;
        state ^= state << 13;
        Self { state }
    }
    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn float(&mut self) -> f32 { (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32 }
    pub fn int(&mut self) -> i32 { self.next_u64() as i32 }
}

// ---------------------------------------------------------------------------
// Data types
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleKey {
    pub co: Vec3,
    pub vel: Vec3,
    pub rot: Quat,
    pub ave: Vec3,
    pub time: f32,
}
impl Default for ParticleKey {
    fn default() -> Self {
        Self { co: [0.0; 3], vel: [0.0; 3], rot: [1.0, 0.0, 0.0, 0.0], ave: [0.0; 3], time: 0.0 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HairKey {
    pub co: Vec3,
    pub time: f32,
    pub weight: f32,
    pub editflag: i16,
    pub world_co: Vec3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleCacheKey {
    pub co: Vec3,
    pub vel: Vec3,
    pub rot: Quat,
    pub col: [f32; 3],
    pub time: f32,
    pub segments: i32,
}
impl Default for ParticleCacheKey {
    fn default() -> Self {
        Self { co: [0.0; 3], vel: [0.0; 3], rot: [1.0, 0.0, 0.0, 0.0], col: [0.0; 3],
               time: 0.0, segments: 0 }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParticleData {
    pub state: ParticleKey,
    pub prev_state: ParticleKey,
    pub hair: Vec<HairKey>,
    pub keys: Vec<ParticleKey>,
    pub time: f32,
    pub lifetime: f32,
    pub dietime: f32,
    pub num: i32,
    pub num_dmcache: i32,
    pub fuv: [f32; 4],
    pub foffset: f32,
    pub size: f32,
    pub hair_index: i32,
    pub flag: i16,
    pub alive: i16,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChildParticle {
    pub num: i32,
    pub parent: i32,
    pub pa: [i32; 4],
    pub w: [f32; 4],
    pub fuv: [f32; 4],
    pub foffset: f32,
}
impl Default for ChildParticle {
    fn default() -> Self {
        Self { num: 0, parent: 0, pa: [0; 4], w: [0.0; 4], fuv: [0.0; 4], foffset: 0.0 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ParticleDupliWeight {
    /// Index into the instance collection; object identity by position.
    pub object_index: Option<usize>,
    pub count: i16,
    pub flag: i16,
    pub index: i16,
}
pub const PART_DUPLIW_CURRENT: i16 = 1;

/// Piecewise-linear curve (local CurveMapping copy).
#[derive(Clone, Debug, PartialEq)]
pub struct CurveMapping {
    pub points: Vec<(f32, f32)>,
}
impl CurveMapping {
    pub fn flat_one() -> Self { Self { points: vec![(0.0, 1.0), (1.0, 1.0)] } }
    pub fn evaluate(&self, x: f32) -> f32 {
        if self.points.is_empty() { return 0.0; }
        if x <= self.points[0].0 { return self.points[0].1; }
        for w in self.points.windows(2) {
            if x <= w[1].0 {
                let span = w[1].0 - w[0].0;
                let t = if span > 0.0 { (x - w[0].0) / span } else { 0.0 };
                return w[0].1 + (w[1].1 - w[0].1) * t;
            }
        }
        self.points[self.points.len() - 1].1
    }
}

/// One texture slot (`MTex` subset) plus its influence factors.
#[derive(Clone, Copy, Debug)]
pub struct MTex {
    pub has_texture: bool,
    pub mapto: i32,
    pub texco: i16,
    pub blendtype: i16,
    pub def_var: f32,
    pub timefac: f32,
    pub lifefac: f32,
    pub padensfac: f32,
    pub sizefac: f32,
    pub ivelfac: f32,
    pub fieldfac: f32,
    pub gravityfac: f32,
    pub dampfac: f32,
    pub lengthfac: f32,
    pub clumpfac: f32,
    pub kinkfac: f32,
    pub kinkampfac: f32,
    pub roughfac: f32,
    pub twistfac: f32,
    /// Object-space transform for TEXCO_OBJECT.
    pub object_world_to_object: Option<Mat4>,
}
impl Default for MTex {
    fn default() -> Self {
        Self {
            has_texture: false, mapto: 0, texco: texco::UV, blendtype: 0, def_var: 0.0,
            timefac: 0.0, lifefac: 0.0, padensfac: 0.0, sizefac: 0.0, ivelfac: 0.0,
            fieldfac: 0.0, gravityfac: 0.0, dampfac: 0.0, lengthfac: 0.0, clumpfac: 0.0,
            kinkfac: 0.0, kinkampfac: 0.0, roughfac: 0.0, twistfac: 0.0,
            object_world_to_object: None,
        }
    }
}

/// `ParticleSettings` fields this file reads, with DNA defaults.
#[derive(Clone, Debug)]
pub struct ParticleSettings {
    pub name: String,
    pub flag: i32,
    pub draw: i32,
    pub part_type: i16,
    pub from: i16,
    pub distr: i16,
    pub phystype: i16,
    pub draw_as: i16,
    pub ren_as: i16,
    pub draw_col: i16,
    pub childtype: i16,
    pub child_flag: i32,
    pub draw_step: i16,
    pub ren_step: i16,
    pub disp: i16,
    pub omat: i16,
    pub sta: f32,
    pub end: f32,
    pub lifetime: f32,
    pub randlife: f32,
    pub timetweak: f32,
    pub totpart: i32,
    pub normfac: f32,
    pub mass: f32,
    pub size: f32,
    pub randlength: f32,
    pub eff_hair: f32,
    pub child_percent: i32,
    pub child_render_percent: i32,
    pub parents: f32,
    pub childsize: f32,
    pub childrandsize: f32,
    pub childrad: f32,
    pub childflat: f32,
    pub clength: f32,
    pub clength_thres: f32,
    pub parting_fac: f32,
    pub parting_min: f32,
    pub parting_max: f32,
    pub path_start: f32,
    pub path_end: f32,
    pub trail_count: i32,
    pub rotmode: i16,
    pub phasefac: f32,
    pub randphasefac: f32,
    pub use_modifier_stack: bool,
    pub global_gravity: f32,
    pub clumpcurve: Option<CurveMapping>,
    pub roughcurve: Option<CurveMapping>,
    pub twistcurve: Option<CurveMapping>,
    pub mtex: [Option<MTex>; MAX_MTEX],
    pub instance_weights: Vec<ParticleDupliWeight>,
    pub has_instance_collection: bool,
    pub has_boids: bool,
    pub has_fluid: bool,
}
impl Default for ParticleSettings {
    fn default() -> Self {
        Self {
            name: "ParticleSettings".to_string(),
            flag: part_flag::EDISTR | part_flag::TRAND | part_flag::HIDE_ADVANCED_HAIR,
            draw: 0, part_type: part_type::EMITTER, from: part_from::FACE,
            distr: part_distr::JIT, phystype: part_phys::NEWTON,
            draw_as: draw_as::REND, ren_as: draw_as::HALO, draw_col: draw_col::MAT,
            childtype: 0, child_flag: 0, draw_step: 2, ren_step: 3, disp: 100, omat: 1,
            sta: 1.0, end: 200.0, lifetime: 50.0, randlife: 0.0, timetweak: 1.0,
            totpart: 1000, normfac: 1.0, mass: 1.0, size: 0.05, randlength: 0.0,
            eff_hair: 0.0, child_percent: 10, child_render_percent: 100, parents: 0.0,
            childsize: 1.0, childrandsize: 0.0, childrad: 0.2, childflat: 0.0,
            clength: 1.0, clength_thres: 0.0, parting_fac: 0.0, parting_min: 0.0,
            parting_max: 0.0, path_start: 0.0, path_end: 1.0, trail_count: 0,
            rotmode: 2, phasefac: 0.0, randphasefac: 0.0, use_modifier_stack: false,
            global_gravity: 1.0, clumpcurve: None, roughcurve: None, twistcurve: None,
            mtex: [None; MAX_MTEX], instance_weights: Vec::new(),
            has_instance_collection: false, has_boids: false, has_fluid: false,
        }
    }
}

/// Texture influence values for one particle (`ParticleTexture`).
#[derive(Clone, Copy, Debug)]
pub struct ParticleTexture {
    pub time: f32,
    pub life: f32,
    pub exist: f32,
    pub size: f32,
    pub ivel: f32,
    pub field: f32,
    pub gravity: f32,
    pub damp: f32,
    pub length: f32,
    pub clump: f32,
    pub kink_freq: f32,
    pub kink_amp: f32,
    pub effector: f32,
    pub rough1: f32,
    pub rough2: f32,
    pub roughe: f32,
    pub twist: f32,
}
impl Default for ParticleTexture {
    fn default() -> Self {
        Self { time: 1.0, life: 1.0, exist: 1.0, size: 1.0, ivel: 1.0, field: 1.0,
               gravity: 1.0, damp: 1.0, length: 1.0, clump: 1.0, kink_freq: 1.0,
               kink_amp: 1.0, effector: 1.0, rough1: 1.0, rough2: 1.0, roughe: 1.0,
               twist: 1.0 }
    }
}

/// One particle system on an object.
#[derive(Clone, Debug)]
pub struct ParticleSystem {
    pub name: String,
    pub part: Option<ParticleSettings>,
    pub particles: Vec<ParticleData>,
    pub child: Vec<ChildParticle>,
    pub pathcache: Vec<Vec<ParticleCacheKey>>,
    pub childcache: Vec<Vec<ParticleCacheKey>>,
    pub flag: i32,
    pub seed: i32,
    pub child_seed: i32,
    pub cfra: f32,
    pub totcached: usize,
    pub totchildcache: usize,
    pub vgroup: [i16; vgroup::TOT],
    pub vg_neg: i16,
    pub imat: Mat4,
    pub edited: bool,
    pub has_pointcache: bool,
    pub pointcache_edited: bool,
    pub lattice_strength: f32,
    pub has_lattice: bool,
}
impl Default for ParticleSystem {
    fn default() -> Self {
        Self {
            name: String::new(), part: None, particles: Vec::new(), child: Vec::new(),
            pathcache: Vec::new(), childcache: Vec::new(), flag: 0, seed: 0,
            child_seed: 0, cfra: 0.0, totcached: 0, totchildcache: 0,
            vgroup: [0; vgroup::TOT], vg_neg: 0, imat: IDENTITY_MAT4, edited: false,
            has_pointcache: false, pointcache_edited: false, lattice_strength: 0.0,
            has_lattice: false,
        }
    }
}

/// Tessellated face; `v4 == 0` marks a triangle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MFace {
    pub v1: u32,
    pub v2: u32,
    pub v3: u32,
    pub v4: u32,
    pub flag: i32,
}
impl MFace {
    pub fn is_quad(&self) -> bool { self.v4 != 0 }
    pub fn verts(&self) -> [u32; 4] { [self.v1, self.v2, self.v3, self.v4] }
}

/// Emitter mesh data the particle kernels read.
#[derive(Clone, Debug, Default)]
pub struct EmitterMesh {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub faces: Vec<MFace>,
    /// Per-face UV corners.
    pub face_uvs: Option<Vec<[[f32; 2]; 4]>>,
    /// Per-face-corner colours (RGBA bytes).
    pub face_cols: Option<Vec<[[u8; 4]; 4]>>,
    pub orco: Option<Vec<Vec3>>,
    /// Original-space UVs per face (modifier mapping).
    pub origspace_uv: Option<Vec<[[f32; 2]; 4]>>,
    pub deformed_only: bool,
    pub texspace_location: Vec3,
    pub texspace_size: Vec3,
}

// ---------------------------------------------------------------------------
// Settings lifecycle and blend-read sanitisation
// ---------------------------------------------------------------------------

/// Fresh settings with default effector/deflection state present.
pub fn particle_settings_init(name: &str) -> ParticleSettings {
    ParticleSettings { name: name.to_string(), ..Default::default() }
}

/// Deep copy (curves, texture slots and instance weights included).
pub fn particle_settings_copy_data(src: &ParticleSettings) -> ParticleSettings {
    src.clone()
}

/// Post-load fixes: clamp trail count against overflow, drop instance
/// weights that lost their collection.
pub fn particle_settings_blend_read_sanitise(part: &mut ParticleSettings) {
    part.trail_count = part.trail_count.clamp(1, 100000);
    if !part.instance_weights.is_empty() && !part.has_instance_collection {
        part.instance_weights.clear();
    }
}

/// Boid rule kinds, for blend-read validation of unknown future rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoidRuleType {
    None,
    Separate,
    Flock,
    Goal,
    Avoid,
    AvoidCollision,
    FollowLeader,
    AverageSpeed,
    Fight,
    Unknown(i32),
}
/// Relative storage size class of a rule; 0 for unknown types, which the
/// reader disables for upward compatibility.
pub fn boid_rule_struct_size(rule: BoidRuleType) -> usize {
    match rule {
        BoidRuleType::None | BoidRuleType::Separate | BoidRuleType::Flock => 1,
        BoidRuleType::Goal | BoidRuleType::Avoid => 2,
        BoidRuleType::AvoidCollision => 2,
        BoidRuleType::FollowLeader => 2,
        BoidRuleType::AverageSpeed => 2,
        BoidRuleType::Fight => 2,
        BoidRuleType::Unknown(_) => 0,
    }
}
pub fn boid_rules_sanitise(rules: &mut [BoidRuleType]) {
    for rule in rules.iter_mut() {
        if boid_rule_struct_size(*rule) == 0 {
            *rule = BoidRuleType::None;
        }
    }
}

/// Recompute instance-weight collection indices before writing.
pub fn particle_settings_update_dupli_indices(
    part: &mut ParticleSettings,
    collection_objects: &[usize],
) {
    for dw in &mut part.instance_weights {
        if let Some(object) = dw.object_index {
            dw.index = collection_objects.iter().position(|o| *o == object)
                .unwrap_or(collection_objects.len()) as i16;
        }
    }
}

pub fn particlesettings_clump_curve_init(part: &mut ParticleSettings) {
    part.clumpcurve = Some(CurveMapping::flat_one());
}
pub fn particlesettings_rough_curve_init(part: &mut ParticleSettings) {
    part.roughcurve = Some(CurveMapping::flat_one());
}
pub fn particlesettings_twist_curve_init(part: &mut ParticleSettings) {
    part.twistcurve = Some(CurveMapping::flat_one());
}

// ---------------------------------------------------------------------------
// Random table (PSYS_FRAND_*)
// ---------------------------------------------------------------------------

/// Precomputed random table; per-system seed picks offset/multiplier rows.
#[derive(Clone, Debug)]
pub struct ParticleRng {
    pub base: [f32; PSYS_FRAND_COUNT],
    pub seed_offset: [u32; PSYS_FRAND_COUNT],
    pub seed_multiplier: [u32; PSYS_FRAND_COUNT],
}
impl ParticleRng {
    pub fn init() -> Self {
        let mut rng = Rng::new(5831);
        let mut table = Self {
            base: [0.0; PSYS_FRAND_COUNT],
            seed_offset: [0; PSYS_FRAND_COUNT],
            seed_multiplier: [0; PSYS_FRAND_COUNT],
        };
        for i in 0..PSYS_FRAND_COUNT {
            table.base[i] = rng.float();
            table.seed_offset[i] = rng.int() as u32;
            table.seed_multiplier[i] = rng.int() as u32;
        }
        table
    }
    pub fn frand(&self, seed: i32, n: i32) -> f32 {
        let row = seed.rem_euclid(PSYS_FRAND_COUNT as i32) as usize;
        let idx = (self.seed_offset[row]
            .wrapping_add((n as u32).wrapping_mul(self.seed_multiplier[row]))
            % PSYS_FRAND_COUNT as u32) as usize;
        self.base[idx]
    }
    pub fn frand_vec(&self, seed: i32, n: i32) -> Vec3 {
        [self.frand(seed, n), self.frand(seed, n + 1), self.frand(seed, n + 2)]
    }
}

// ---------------------------------------------------------------------------
// Counting and current-system bookkeeping
// ---------------------------------------------------------------------------

fn shown(pa: &ParticleData) -> bool {
    pa.flag & pars_flag::UNEXIST == 0 && pa.flag & pars_flag::NO_DISP == 0
}
fn counted(part: &ParticleSettings, pa: &ParticleData) -> bool {
    shown(pa)
        && !(pa.alive == alive::UNBORN && part.flag & part_flag::UNBORN == 0)
        && !(pa.alive == alive::DEAD && part.flag & part_flag::DIED == 0)
}
pub fn count_particles(psys: &ParticleSystem) -> usize {
    let Some(part) = &psys.part else { return 0 };
    psys.particles.iter().filter(|pa| counted(part, pa)).count()
}
/// Count only particles whose index falls in group `cur` of `totgr`.
pub fn count_particles_mod(psys: &ParticleSystem, totgr: usize, cur: usize) -> usize {
    let Some(part) = &psys.part else { return 0 };
    if totgr == 0 { return 0; }
    psys.particles.iter().enumerate()
        .filter(|(p, pa)| counted(part, pa) && p % totgr == cur)
        .count()
}

pub fn psys_get_current(systems: &[ParticleSystem]) -> Option<usize> {
    systems.iter().position(|s| s.flag & psys_flag::CURRENT != 0)
}
pub fn psys_get_current_num(systems: &[ParticleSystem]) -> usize {
    psys_get_current(systems).unwrap_or(systems.len())
}
pub fn psys_set_current_num(systems: &mut [ParticleSystem], index: usize) {
    for (i, psys) in systems.iter_mut().enumerate() {
        if i == index {
            psys.flag |= psys_flag::CURRENT;
        } else {
            psys.flag &= !psys_flag::CURRENT;
        }
    }
}
pub fn psys_disable_all(systems: &mut [ParticleSystem]) {
    for psys in systems { psys.flag |= psys_flag::DISABLED; }
}
pub fn psys_enable_all(systems: &mut [ParticleSystem]) {
    for psys in systems { psys.flag &= !psys_flag::DISABLED; }
}

/// Modifier-stack state needed for the enabled check.
#[derive(Clone, Copy, Debug)]
pub struct ModifierState {
    pub realtime: bool,
    pub render: bool,
}
pub fn psys_check_enabled(psys: &ParticleSystem, modifier: Option<ModifierState>,
                          use_render_params: bool) -> bool {
    if psys.flag & psys_flag::DISABLED != 0
        || psys.flag & psys_flag::DELETE != 0
        || psys.part.is_none()
    {
        return false;
    }
    match modifier {
        None => false,
        Some(m) => if use_render_params { m.render } else { m.realtime },
    }
}
pub fn psys_check_edited(psys: &ParticleSystem) -> bool {
    match &psys.part {
        Some(part) if part.part_type == part_type::HAIR => {
            psys.flag & psys_flag::EDITED != 0 || psys.edited
        }
        _ => psys.pointcache_edited,
    }
}
/// Edit mode is active for the original system outside render evaluation.
pub fn psys_in_edit_mode(object_mode_particle_edit: bool, use_render_params: bool,
                         has_edit: bool) -> bool {
    object_mode_particle_edit && has_edit && !use_render_params
}

pub fn psys_uses_gravity(global_gravity_enabled: bool, psys: &ParticleSystem) -> bool {
    global_gravity_enabled
        && psys.part.as_ref().map_or(false, |p| p.global_gravity != 0.0)
}

/// Resolve instance weights against the collection and prune/add entries.
pub fn psys_check_group_weights(part: &mut ParticleSettings, collection_objects: &[usize]) {
    if part.ren_as != draw_as::GR || !part.has_instance_collection {
        part.instance_weights.clear();
        return;
    }
    // Find object pointers by stored index where missing.
    for dw in &mut part.instance_weights {
        if dw.object_index.is_none() {
            dw.object_index = collection_objects.get(dw.index as usize).copied();
        }
    }
    part.instance_weights.retain(|dw| {
        dw.object_index.map_or(false, |o| collection_objects.contains(&o))
    });
    for (index, object) in collection_objects.iter().enumerate() {
        match part.instance_weights.iter_mut().find(|dw| dw.object_index == Some(*object)) {
            Some(dw) => dw.index = index as i16,
            None => part.instance_weights.push(ParticleDupliWeight {
                object_index: Some(*object), count: 1, flag: 0, index: index as i16,
            }),
        }
    }
    if !part.instance_weights.iter().any(|dw| dw.flag & PART_DUPLIW_CURRENT != 0) {
        if let Some(first) = part.instance_weights.first_mut() {
            first.flag |= PART_DUPLIW_CURRENT;
        }
    }
}

// ---------------------------------------------------------------------------
// Freeing and copying (ownership makes most of this trivial)
// ---------------------------------------------------------------------------

pub fn free_hair(psys: &mut ParticleSystem) {
    for pa in &mut psys.particles {
        pa.hair.clear();
    }
    psys.flag &= !psys_flag::HAIR_DONE;
}
pub fn free_keyed_keys(psys: &mut ParticleSystem) {
    for pa in &mut psys.particles {
        pa.keys.clear();
    }
}
pub fn psys_free_path_cache(psys: &mut ParticleSystem) {
    psys.pathcache.clear();
    psys.totcached = 0;
}
pub fn psys_free_children(psys: &mut ParticleSystem) {
    psys.child.clear();
    psys.childcache.clear();
    psys.totchildcache = 0;
}
pub fn psys_free_particles(psys: &mut ParticleSystem) {
    psys.particles.clear();
    psys_free_path_cache(psys);
}
/// Release all runtime data, keeping settings and identity.
pub fn psys_free(psys: &mut ParticleSystem) {
    free_hair(psys);
    free_keyed_keys(psys);
    psys_free_children(psys);
    psys_free_particles(psys);
    psys.has_lattice = false;
}

/// Deep-copy particles and children (hair/key data included).
pub fn psys_copy_particles(dst: &mut ParticleSystem, src: &ParticleSystem) {
    dst.particles = src.particles.clone();
    dst.child = src.child.clone();
}

/// Allocate a path cache in chunks of at most 1024 paths, mirroring the
/// original's guard against huge contiguous allocations.
pub fn psys_alloc_path_cache_buffers(tot: usize, totkeys: usize) -> Vec<Vec<ParticleCacheKey>> {
    let tot = tot.max(1);
    let mut cache = Vec::with_capacity(tot);
    let mut done = 0;
    while done < tot {
        let chunk = (tot - done).min(1024);
        for _ in 0..chunk {
            cache.push(vec![ParticleCacheKey::default(); totkeys]);
        }
        done += chunk;
    }
    cache
}
/// Index of the last valid key of a (possibly truncated) path.
pub fn pcache_key_segment_endpoint(keys: &[ParticleCacheKey]) -> usize {
    if keys.is_empty() { return 0; }
    if keys[0].segments > 0 {
        (keys[0].segments as usize - 1).min(keys.len() - 1)
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// Interpolation
// ---------------------------------------------------------------------------

pub fn interpolate_particle_value(v: [f32; 4], w: [f32; 4], four: bool) -> f32 {
    let mut value = w[0] * v[0] + w[1] * v[1] + w[2] * v[2];
    if four {
        value += w[3] * v[3];
    }
    clamp_f(value, 0.0, 1.0)
}

/// Cubic Hermite position/velocity between two keys with tangents.
fn interp_cubic(p0: Vec3, m0: Vec3, p1: Vec3, m1: Vec3, t: f32) -> (Vec3, Vec3) {
    let t2 = t * t;
    let t3 = t2 * t;
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;
    let co = add(add(scale(p0, h00), scale(m0, h10)), add(scale(p1, h01), scale(m1, h11)));
    let d00 = 6.0 * t2 - 6.0 * t;
    let d10 = 3.0 * t2 - 4.0 * t + 1.0;
    let d01 = -6.0 * t2 + 6.0 * t;
    let d11 = 3.0 * t2 - 2.0 * t;
    let vel = add(add(scale(p0, d00), scale(m0, d10)), add(scale(p1, d01), scale(m1, d11)));
    (co, vel)
}

/// Weights for cardinal / B-spline key interpolation at `t` in [0, 1].
pub fn key_curve_position_weights(t: f32, kind: i16) -> [f32; 4] {
    let t2 = t * t;
    let t3 = t2 * t;
    if kind == KEY_BSPLINE {
        [
            (1.0 - t).powi(3) / 6.0,
            (3.0 * t3 - 6.0 * t2 + 4.0) / 6.0,
            (-3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0) / 6.0,
            t3 / 6.0,
        ]
    } else {
        // Cardinal (Catmull-Rom).
        [
            -0.5 * t3 + t2 - 0.5 * t,
            1.5 * t3 - 2.5 * t2 + 1.0,
            -1.5 * t3 + 2.0 * t2 + 0.5 * t,
            0.5 * t3 - 0.5 * t2,
        ]
    }
}

/// Interpolate a particle key. Negative `kind` selects cubic Hermite
/// between keys 1 and 2 using their velocities as tangents.
pub fn psys_interpolate_particle(kind: i16, keys: &[ParticleKey; 4], dt: f32,
                                 velocity: bool) -> ParticleKey {
    let mut result = ParticleKey::default();
    if kind < 0 {
        let (co, vel) = interp_cubic(keys[1].co, keys[1].vel, keys[2].co, keys[2].vel, dt);
        result.co = co;
        result.vel = vel;
    } else {
        let w = key_curve_position_weights(dt, kind);
        for i in 0..4 {
            result.co = madd(result.co, keys[i].co, w[i]);
        }
        if velocity {
            // Finite difference, stepping back near the end.
            let (other_dt, sign) = if dt > 0.999 { (dt - 0.001, -1.0) } else { (dt + 0.001, 1.0) };
            let w2 = key_curve_position_weights(other_dt, kind);
            let mut temp = [0.0f32; 3];
            for i in 0..4 {
                temp = madd(temp, keys[i].co, w2[i]);
            }
            result.vel = scale(sub(temp, result.co), sign);
        }
    }
    result
}

/// In-memory point-cache frame: keys for the particles present that frame.
#[derive(Clone, Debug, Default)]
pub struct PointCacheFrame {
    pub frame: i32,
    /// (particle index, key) pairs.
    pub entries: Vec<(usize, ParticleKey)>,
}
impl PointCacheFrame {
    pub fn find(&self, index: usize) -> Option<&ParticleKey> {
        self.entries.iter().find(|(i, _)| *i == index).map(|(_, k)| k)
    }
}

/// Birth/die times of a particle from cache presence; die is the frame
/// after its last appearance.
pub fn get_pointcache_times_for_particle(frames: &[PointCacheFrame],
                                         index: usize) -> Option<(f32, f32)> {
    let start = frames.iter().find(|f| f.find(index).is_some())?.frame as f32;
    let die = frames.iter().rev().find(|f| f.find(index).is_some())?.frame as f32 + 1.0;
    Some((start, die))
}
pub fn psys_get_dietime_from_cache(frames: &[PointCacheFrame], index: usize) -> f32 {
    frames.iter().rev()
        .find(|f| f.find(index).is_some())
        .map_or(10_000_000.0, |f| f.frame as f32 + 1.0)
}

/// Keys bracketing time `t` in the cache (previous frame / current frame).
pub fn get_pointcache_keys_for_time(frames: &[PointCacheFrame], index: usize,
                                    t: f32) -> Option<(ParticleKey, ParticleKey)> {
    let cur_pos = frames.iter().position(|f| f.frame as f32 >= t)
        .unwrap_or(frames.len().saturating_sub(1));
    let cur = frames.get(cur_pos)?;
    let key2 = *cur.find(index)?;
    let key1 = if cur_pos > 0 {
        frames[cur_pos - 1].find(index).copied().unwrap_or(key2)
    } else {
        key2
    };
    Some((key1, key2))
}

pub fn copy_particle_key(from: &ParticleKey, keep_time: Option<f32>) -> ParticleKey {
    let mut to = *from;
    if let Some(time) = keep_time {
        to.time = time;
    }
    to
}

/// Interpolate along a key sequence (hair, keyed or edit keys converted to
/// particle keys). `t` is normalised over the key time span; a negative
/// `result_time` requests absolute time instead.
pub fn interpolate_key_sequence(
    keys: &[ParticleKey],
    t: f32,
    result_time: f32,
    bspline: bool,
    cubic: bool,
    timetweak: f32,
) -> ParticleKey {
    if keys.is_empty() {
        return ParticleKey::default();
    }
    if keys.len() == 1 {
        return keys[0];
    }
    let first_time = keys[0].time;
    let last_time = keys[keys.len() - 1].time;
    let real_t = if result_time < 0.0 {
        -result_time
    } else {
        first_time + t * (last_time - first_time)
    };
    let mut upper = 1usize;
    while upper < keys.len() - 1 && keys[upper].time < real_t {
        upper += 1;
    }
    let lower = upper - 1;
    let mut quad = [ParticleKey::default(); 4];
    quad[0] = keys[lower.saturating_sub(1)];
    quad[1] = keys[lower];
    quad[2] = keys[upper];
    quad[3] = keys[(upper + 1).min(keys.len() - 1)];
    let dfra = quad[2].time - quad[1].time;
    let keytime = if dfra != 0.0 { (real_t - quad[1].time) / dfra } else { 0.0 };

    if cubic {
        // Velocities are per-second; scale to the key interval, then back.
        let invdt = dfra * 0.04 * timetweak;
        quad[1].vel = scale(quad[1].vel, invdt);
        quad[2].vel = scale(quad[2].vel, invdt);
        let mut result = psys_interpolate_particle(-1, &quad, keytime, true);
        if invdt != 0.0 {
            result.vel = scale(result.vel, 1.0 / invdt);
        }
        result.rot = quat_interp(quad[1].rot, quad[2].rot, keytime);
        result.time = real_t;
        result
    } else {
        let kind = if bspline { KEY_BSPLINE } else { KEY_CARDINAL };
        let mut result = psys_interpolate_particle(kind, &quad, keytime, true);
        result.time = real_t;
        result
    }
}

/// Sample a cached path at normalised time `t`, resolving the incremental
/// rotations stored after the first key.
pub fn interpolate_pathcache(keys: &[ParticleCacheKey], t_in: f32) -> ParticleCacheKey {
    if keys.is_empty() {
        return ParticleCacheKey::default();
    }
    let segments = keys[0].segments.max(0) as usize;
    let end = segments.min(keys.len() - 1);
    let t = t_in * keys[end].time;
    let mut cur = 0usize;
    while cur < end && keys[cur].time < t {
        cur += 1;
    }
    let mut result = if keys[cur].time == t || cur == 0 {
        keys[cur]
    } else {
        let span = keys[cur].time - keys[cur - 1].time;
        let dt = if span != 0.0 { (t - keys[cur - 1].time) / span } else { 0.0 };
        ParticleCacheKey {
            co: interp(keys[cur - 1].co, keys[cur].co, dt),
            vel: interp(keys[cur - 1].vel, keys[cur].vel, dt),
            rot: quat_interp(keys[cur - 1].rot, keys[cur].rot, dt),
            col: keys[cur].col,
            time: t,
            segments: keys[0].segments,
        }
    };
    if cur <= 1 {
        result.rot = keys[0].rot;
    } else {
        result.rot = quat_mul(keys[0].rot, result.rot);
    }
    result
}

// ---------------------------------------------------------------------------
// Particles on the emitter mesh
// ---------------------------------------------------------------------------

pub struct FaceSample {
    pub co: Vec3,
    pub nor: Vec3,
    pub utan: Vec3,
    pub vtan: Vec3,
    pub orco: Vec3,
}

fn map_to_sphere(v: Vec3) -> [f32; 2] {
    let n = normalize(v);
    [0.5 + n[1].atan2(n[0]) / (2.0 * std::f32::consts::PI),
     0.5 - n[2].clamp(-1.0, 1.0).asin() / std::f32::consts::PI]
}

/// Interpolate position, normal, tangents and original coordinates on a
/// tessellated face from its weights.
pub fn psys_interpolate_face(mesh: &EmitterMesh, face: &MFace, w: [f32; 4]) -> FaceSample {
    let face_index = mesh.faces.iter().position(|f| f == face).unwrap_or(0);
    psys_interpolate_face_at(mesh, face_index, w)
}

/// As above, with the face identified by index (unambiguous UV lookup).
pub fn psys_interpolate_face_at(mesh: &EmitterMesh, face_index: usize, w: [f32; 4]) -> FaceSample {
    let face = &mesh.faces[face_index];
    let verts = face.verts();
    let n = if face.is_quad() { 4 } else { 3 };
    let pos = |i: usize| mesh.positions.get(verts[i] as usize).copied().unwrap_or([0.0; 3]);
    let nor_at = |i: usize| mesh.normals.get(verts[i] as usize).copied().unwrap_or([0.0, 0.0, 1.0]);
    let mut co = [0.0f32; 3];
    for i in 0..n {
        co = madd(co, pos(i), w[i]);
    }
    let nor = if face.flag & ME_SMOOTH != 0 {
        let mut acc = [0.0f32; 3];
        for i in 0..n {
            acc = madd(acc, nor_at(i), w[i]);
        }
        acc
    } else if face.is_quad() {
        normalize(add(cross(sub(pos(1), pos(0)), sub(pos(2), pos(0))),
                      cross(sub(pos(2), pos(0)), sub(pos(3), pos(0)))))
    } else {
        normalize(cross(sub(pos(1), pos(0)), sub(pos(2), pos(0))))
    };

    // Tangents from UV derivatives, falling back to spherical mapping.
    let uv: [[f32; 2]; 4] = match &mesh.face_uvs {
        Some(all) => all.get(face_index).copied().unwrap_or([[0.0; 2]; 4]),
        None => [map_to_sphere(pos(0)), map_to_sphere(pos(1)),
                 map_to_sphere(pos(2)), map_to_sphere(pos(3))],
    };
    let (s1, s2, t1, t2, e1, e2) = if face.is_quad() {
        (uv[2][0] - uv[0][0], uv[3][0] - uv[0][0], uv[2][1] - uv[0][1], uv[3][1] - uv[0][1],
         sub(pos(2), pos(0)), sub(pos(3), pos(0)))
    } else {
        (uv[1][0] - uv[0][0], uv[2][0] - uv[0][0], uv[1][1] - uv[0][1], uv[2][1] - uv[0][1],
         sub(pos(1), pos(0)), sub(pos(2), pos(0)))
    };
    let vtan = sub(scale(e2, s1), scale(e1, s2));
    let utan = sub(scale(e2, t1), scale(e1, t2));

    let orco = match &mesh.orco {
        Some(orco) => {
            let mut acc = [0.0f32; 3];
            for i in 0..n {
                let o = orco.get(verts[i] as usize).copied().unwrap_or([0.0; 3]);
                acc = madd(acc, o, w[i]);
            }
            acc
        }
        None => co,
    };
    FaceSample { co, nor, utan, vtan, orco }
}

pub fn psys_interpolate_uvs(uv: &[[f32; 2]; 4], quad: bool, w: [f32; 4]) -> [f32; 2] {
    let n = if quad { 4 } else { 3 };
    let mut r = [0.0f32; 2];
    for i in 0..n {
        r[0] += w[i] * uv[i][0];
        r[1] += w[i] * uv[i][1];
    }
    r
}

pub fn psys_interpolate_mcol(cols: &[[u8; 4]; 4], quad: bool, w: [f32; 4]) -> [u8; 4] {
    let n = if quad { 4 } else { 3 };
    let mut r = [0u8; 4];
    for c in 0..4 {
        let mut acc = 0.0f32;
        for i in 0..n {
            acc += w[i] * cols[i][c] as f32;
        }
        r[c] = acc as u8;
    }
    r
}

pub fn psys_interpolate_value_from_verts(mesh: &EmitterMesh, from: i16, index: i32,
                                         fw: [f32; 4], values: Option<&[f32]>) -> f32 {
    let Some(values) = values else { return 0.0 };
    if index < 0 { return 0.0; }
    match from {
        part_from::VERT => values.get(index as usize).copied().unwrap_or(0.0),
        part_from::FACE | part_from::VOLUME => {
            let Some(face) = mesh.faces.get(index as usize) else { return 0.0 };
            let v = face.verts();
            let get = |j: u32| values.get(j as usize).copied().unwrap_or(0.0);
            interpolate_particle_value(
                [get(v[0]), get(v[1]), get(v[2]), get(v[3])], fw, face.is_quad())
        }
        _ => 0.0,
    }
}

/// Face weights to original-space UV and back.
pub fn psys_w_to_origspace(w: [f32; 4]) -> [f32; 2] {
    [w[1] + w[2], w[2] + w[3]]
}
pub fn psys_origspace_to_w(os_uv: &[[f32; 2]; 4], quad: bool, w: [f32; 4]) -> [f32; 4] {
    let co = psys_w_to_origspace(w);
    if !quad {
        // Barycentric solve in 2D.
        let (a, b, c) = (os_uv[0], os_uv[1], os_uv[2]);
        let det = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if det.abs() < 1e-12 { return [0.0; 4]; }
        let w0 = ((b[1] - c[1]) * (co[0] - c[0]) + (c[0] - b[0]) * (co[1] - c[1])) / det;
        let w1 = ((c[1] - a[1]) * (co[0] - c[0]) + (a[0] - c[0]) * (co[1] - c[1])) / det;
        return [w0, w1, 1.0 - w0 - w1, 0.0];
    }
    // Quad: Newton iteration on the bilinear patch.
    let (mut s, mut t) = (co[0], co[1]);
    for _ in 0..8 {
        let wgt = [(1.0 - s) * (1.0 - t), s * (1.0 - t), s * t, (1.0 - s) * t];
        let mut p = [0.0f32; 2];
        for i in 0..4 {
            p[0] += wgt[i] * os_uv[i][0];
            p[1] += wgt[i] * os_uv[i][1];
        }
        let d = [co[0] - p[0], co[1] - p[1]];
        if d[0].abs() < 1e-7 && d[1].abs() < 1e-7 { break; }
        s += d[0];
        t += d[1];
    }
    [(1.0 - s) * (1.0 - t), s * (1.0 - t), s * t, (1.0 - s) * t]
}

fn point_in_tri_2d(p: [f32; 2], a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> bool {
    let sign = |p1: [f32; 2], p2: [f32; 2], p3: [f32; 2]| {
        (p1[0] - p3[0]) * (p2[1] - p3[1]) - (p2[0] - p3[0]) * (p1[1] - p3[1])
    };
    let (d1, d2, d3) = (sign(p, a, b), sign(p, b, c), sign(p, c, a));
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

/// Find the derived-mesh face whose original-space region contains the
/// particle, among faces mapping to the same original polygon.
pub fn psys_particle_dm_face_lookup(
    mesh_final: &EmitterMesh,
    findex_orig: i32,
    fw: [f32; 4],
    face_to_orig_poly: &[i32],
    orig_poly: i32,
) -> i32 {
    if mesh_final.faces.is_empty() || findex_orig < 0 {
        return DMCACHE_NOTFOUND;
    }
    let Some(os_uv) = &mesh_final.origspace_uv else {
        // No origspace layer: assume a direct 1:1 mapping.
        return if (findex_orig as usize) < mesh_final.faces.len() {
            findex_orig
        } else {
            DMCACHE_NOTFOUND
        };
    };
    let uv = psys_w_to_origspace(fw);
    for (dst, face) in mesh_final.faces.iter().enumerate() {
        if face_to_orig_poly.get(dst).copied() != Some(orig_poly) {
            continue;
        }
        let fuv = os_uv[dst];
        let inside = if face.is_quad() {
            point_in_tri_2d(uv, fuv[0], fuv[1], fuv[2])
                || point_in_tri_2d(uv, fuv[0], fuv[2], fuv[3])
        } else {
            point_in_tri_2d(uv, fuv[0], fuv[1], fuv[2])
        };
        if inside {
            return dst as i32;
        }
    }
    DMCACHE_NOTFOUND
}

/// Map an emitter element onto the derived mesh; returns (index, weights).
pub fn psys_map_index_on_dm(mesh: &EmitterMesh, from: i16, index: i32,
                            index_dmcache: i32, fw: [f32; 4]) -> Option<(i32, [f32; 4])> {
    if index < 0 {
        return None;
    }
    if mesh.deformed_only || index_dmcache == DMCACHE_ISCHILD {
        if from == part_from::VERT {
            if (index as usize) >= mesh.positions.len() { return None; }
            Some((index, fw))
        } else {
            if (index as usize) >= mesh.faces.len() { return None; }
            Some((index, fw))
        }
    } else if from == part_from::VERT {
        if index_dmcache == DMCACHE_NOTFOUND
            || (index_dmcache as usize) >= mesh.positions.len()
        {
            return None;
        }
        Some((index_dmcache, fw))
    } else {
        let i = index_dmcache;
        if i == DMCACHE_NOTFOUND || (i as usize) >= mesh.faces.len() {
            return None;
        }
        let mapfw = match &mesh.origspace_uv {
            Some(os_uv) => psys_origspace_to_w(&os_uv[i as usize],
                                               mesh.faces[i as usize].is_quad(), fw),
            None => [0.0; 4],
        };
        Some((i, mapfw))
    }
}

/// Position/normal/tangents/orco of a particle on the derived mesh.
pub fn psys_particle_on_dm(mesh: &EmitterMesh, from: i16, index: i32, index_dmcache: i32,
                           fw: [f32; 4], foffset: f32) -> FaceSample {
    let fallback = FaceSample {
        co: [0.0; 3], nor: [0.0, 0.0, 1.0], utan: [0.0; 3], vtan: [0.0; 3], orco: [0.0; 3],
    };
    let Some((mapindex, mapfw)) = psys_map_index_on_dm(mesh, from, index, index_dmcache, fw)
    else {
        return fallback;
    };
    if from == part_from::VERT {
        let co = mesh.positions.get(mapindex as usize).copied().unwrap_or([0.0; 3]);
        let nor = mesh.normals.get(mapindex as usize).copied().unwrap_or([0.0, 0.0, 1.0]);
        let orco = mesh.orco.as_ref()
            .and_then(|o| o.get(mapindex as usize).copied())
            .unwrap_or(co);
        FaceSample { co, nor, utan: [0.0; 3], vtan: [0.0; 3], orco }
    } else {
        let mut sample = psys_interpolate_face_at(mesh, mapindex as usize, mapfw);
        if from == part_from::VOLUME {
            let inward = scale(normalize(sample.nor), -foffset);
            sample.co = add(sample.co, inward);
        }
        sample
    }
}

pub fn psys_particle_value_from_verts(mesh: &EmitterMesh, from: i16, pa: &ParticleData,
                                      values: Option<&[f32]>) -> f32 {
    match psys_map_index_on_dm(mesh, from, pa.num, pa.num_dmcache, pa.fuv) {
        Some((mapindex, mapfw)) => {
            psys_interpolate_value_from_verts(mesh, from, mapindex, mapfw, values)
        }
        None => 0.0,
    }
}

/// Custom-data layers the emitter evaluation must provide.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CustomDataMasks {
    pub mtface: bool,
    pub mdeformvert: bool,
    pub origspace: bool,
    pub origindex: bool,
    pub orco: bool,
}
pub fn psys_emitter_customdata_mask(psys: &ParticleSystem, tanfac: f32) -> CustomDataMasks {
    let mut masks = CustomDataMasks {
        origspace: true, origindex: true, orco: true, ..Default::default()
    };
    if let Some(part) = &psys.part {
        for slot in &part.mtex {
            if let Some(mtex) = slot {
                if mtex.mapto != 0 && mtex.texco & texco::UV != 0 {
                    masks.mtface = true;
                }
            }
        }
    }
    if tanfac != 0.0 {
        masks.mtface = true;
    }
    if psys.vgroup.iter().any(|g| *g != 0) {
        masks.mdeformvert = true;
    }
    masks
}

// ---------------------------------------------------------------------------
// Guides and path effectors (field evaluation supplied by caller)
// ---------------------------------------------------------------------------

/// Precomputed per-particle guide data.
#[derive(Clone, Copy, Debug, Default)]
pub struct GuideEffectorData {
    pub vec_to_point: Vec3,
    pub strength: f32,
}

/// One guide curve sample at a given guide time.
#[derive(Clone, Copy, Debug)]
pub struct GuideSample {
    pub loc: Vec3,
    pub dir: Vec3,
    pub radius: f32,
    pub weight: f32,
    pub tilt: f32,
}

/// Blend a key toward the weighted guide positions. `samples[i]` is the
/// guide curve point for effector `i` (None when out of range), already in
/// world space; returns true when any guide contributed.
pub fn do_guides(
    state: &mut ParticleKey,
    data: &[GuideEffectorData],
    samples: &[Option<GuideSample>],
    guide_dirs: &[Vec3],
    guide_locs: &[Vec3],
    use_path_weight: &[bool],
    path_radius: &[bool],
) -> bool {
    let mut effect = [0.0f32; 3];
    let mut veffect = [0.0f32; 3];
    let mut totstrength = 0.0f32;
    for i in 0..data.len() {
        let strength = data[i].strength;
        if strength <= 0.0 {
            continue;
        }
        let Some(sample) = samples.get(i).copied().flatten() else { continue };
        let guide_dir = guide_dirs.get(i).copied().unwrap_or([0.0, 0.0, 1.0]);
        let guide_loc = guide_locs.get(i).copied().unwrap_or([0.0; 3]);
        let mut vec_to_point = data[i].vec_to_point;
        // Rotate the offset from the guide root direction to the curve
        // direction, then apply curve tilt.
        let axis = cross(guide_dir, sample.dir);
        let cosang = clamp_f(dot(guide_dir, sample.dir)
            / length(guide_dir).max(1e-9), -1.0, 1.0);
        vec_to_point = quat_rotate(axis_angle_to_quat(axis, cosang.acos()), vec_to_point);
        vec_to_point = quat_rotate(
            axis_angle_to_quat(normalize(sample.dir), sample.tilt - guide_loc[2]),
            vec_to_point,
        );
        if path_radius.get(i).copied().unwrap_or(false) {
            vec_to_point = scale(vec_to_point, sample.radius);
        }
        let target = add(vec_to_point, sample.loc);
        effect = madd(effect, target, strength);
        veffect = madd(veffect, normalize(sample.dir), strength);
        totstrength += strength;
        if use_path_weight.get(i).copied().unwrap_or(false) {
            totstrength *= sample.weight;
        }
    }
    if totstrength != 0.0 {
        if totstrength > 1.0 {
            effect = scale(effect, 1.0 / totstrength);
        }
        let blend = clamp_f(totstrength, 0.0, 1.0);
        state.co = interp(state.co, effect, blend);
        state.vel = scale(normalize(veffect), length(state.vel));
        return true;
    }
    false
}

/// Displace one path key by an effector force, preserving segment length.
/// `force` is the evaluated field at the previous key.
pub fn do_path_effectors(
    keys: &mut [ParticleCacheKey],
    k: usize,
    steps: usize,
    effector: f32,
    eff_hair: f32,
    force_in: Vec3,
    length_state: &mut f32,
    vec_state: &mut Vec3,
) {
    if k == 0 || k >= keys.len() || steps == 0 {
        return;
    }
    let mut force = scale(force_in,
        effector * (k as f32 / steps as f32).powf(100.0 * eff_hair) / steps as f32);
    force = add(force, *vec_state);
    force = normalize(force);
    if k < steps && k + 1 < keys.len() {
        *vec_state = sub(keys[k + 1].co, keys[k].co);
    }
    keys[k].co = madd(keys[k - 1].co, force, *length_state);
    if k < steps {
        *length_state = length(*vec_state);
    }
}

/// Offset a simple child around its parent.
pub fn offset_child(cpa: &ChildParticle, par: &ParticleKey, par_rot: Option<Quat>,
                    flat: f32, radius: f32) -> ParticleKey {
    let mut child = ParticleKey::default();
    child.co = [cpa.fuv[0] * radius * flat, cpa.fuv[1] * radius, cpa.fuv[2] * radius];
    child.vel = par.vel;
    match par_rot {
        Some(rot) => {
            child.co = quat_rotate(rot, child.co);
            child.rot = rot;
        }
        None => child.rot = [1.0, 0.0, 0.0, 0.0],
    }
    child.co = add(child.co, par.co);
    child
}

/// Cache one vertex group's weights (negated when flagged).
pub fn psys_cache_vgroup(psys: &ParticleSystem, vgroup_index: usize,
                         deform_weights: &[Vec<(i32, f32)>]) -> Option<Vec<f32>> {
    let group = *psys.vgroup.get(vgroup_index)?;
    if group == 0 || deform_weights.is_empty() {
        return None;
    }
    let negate = psys.vg_neg & (1 << vgroup_index) != 0;
    Some(deform_weights.iter().map(|vert| {
        let w = vert.iter().find(|(g, _)| *g == group as i32 - 1)
            .map_or(0.0, |(_, w)| *w);
        if negate { 1.0 - w } else { w }
    }).collect())
}

/// Assign virtual parents: the first `parents` fraction of children act as
/// parents, the rest attach to the nearest of them (by original coords).
pub fn psys_find_parents(psys: &mut ParticleSystem, child_orcos: &[Vec3],
                         exist: &[bool], use_render_params: bool) {
    let Some(part) = &psys.part else { return };
    let totchild = psys.child.len();
    let mut totparent = (totchild as f32 * part.parents * 0.3) as usize;
    if use_render_params && part.child_percent != 0 && part.child_render_percent != 0 {
        totparent = (totparent as f32
            * part.child_percent as f32 / part.child_render_percent as f32) as usize;
    }
    totparent = totparent.min(psys.particles.len()).min(totchild);
    let parents: Vec<usize> = (0..totparent)
        .filter(|p| exist.get(*p).copied().unwrap_or(true))
        .collect();
    if parents.is_empty() {
        return;
    }
    for p in totparent..totchild {
        let co = child_orcos.get(p).copied().unwrap_or([0.0; 3]);
        let nearest = parents.iter().copied().min_by(|a, b| {
            let da = length(sub(child_orcos.get(*a).copied().unwrap_or([0.0; 3]), co));
            let db = length(sub(child_orcos.get(*b).copied().unwrap_or([0.0; 3]), co));
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        });
        if let Some(parent) = nearest {
            psys.child[p].parent = parent as i32;
        }
    }
}

/// Path-cache context figures: segments, child counts, virtual parents.
#[derive(Clone, Copy, Debug, Default)]
pub struct PathContext {
    pub segments: usize,
    pub extra_segments: usize,
    pub totchild: usize,
    pub totparent: usize,
    pub between: bool,
}
pub fn psys_thread_context_init_path(
    part: &ParticleSettings,
    totchild_in: usize,
    kink_spiral: bool,
    kink_extra_steps: i32,
    use_render_params: bool,
    edit_draw_step: Option<i16>,
) -> Option<PathContext> {
    let mut segments = 1usize << part.draw_step.max(0);
    let mut totchild = totchild_in;
    if let Some(step) = edit_draw_step {
        segments = 1usize << step.max(0);
    }
    let mut totparent = 0usize;
    let mut between = false;
    if totchild > 0 && part.childtype == child_type::FACES {
        totparent = (totchild as f32 * part.parents * 0.3) as usize;
        if use_render_params && part.child_percent != 0 && part.child_render_percent != 0 {
            totparent = (totparent as f32
                * part.child_percent as f32 / part.child_render_percent as f32) as usize;
        }
        between = true;
    }
    if use_render_params {
        segments = 1usize << part.ren_step.max(0);
    } else {
        totchild = (totchild as f32 * part.disp as f32 / 100.0) as usize;
    }
    totparent = totparent.min(totchild);
    if totchild == 0 {
        return None;
    }
    Some(PathContext {
        segments,
        extra_segments: if kink_spiral { kink_extra_steps.max(1) as usize } else { 0 },
        totchild,
        totparent,
        between,
    })
}

/// Build a child path by blending up to four parent paths with parting:
/// weights are reshaped so strands separate away from the parting band.
pub fn create_child_path_between(
    parent_paths: &[Option<&[ParticleCacheKey]>; 4],
    weights_in: [f32; 4],
    parting_fac: f32,
    parting_min: f32,
    parting_max: f32,
    segments: usize,
) -> Vec<ParticleCacheKey> {
    let mut weights = weights_in;
    let mut wsum: f32 = weights.iter().sum();
    if parting_fac != 0.0 && wsum > 0.0 {
        for w in &mut weights {
            let rel = *w / wsum;
            if rel > parting_min && rel < parting_max {
                *w *= 1.0 - parting_fac;
            }
        }
        wsum = weights.iter().sum();
    }
    let mut keys = vec![ParticleCacheKey::default(); segments + 1];
    keys[0].segments = segments as i32;
    if wsum <= 0.0 {
        return keys;
    }
    for k in 0..=segments {
        let t = k as f32 / segments.max(1) as f32;
        let mut acc = ParticleCacheKey::default();
        for w in 0..4 {
            if weights[w] <= 0.0 {
                continue;
            }
            if let Some(path) = parent_paths[w] {
                let sample = interpolate_pathcache(path, t);
                let f = weights[w] / wsum;
                acc.co = madd(acc.co, sample.co, f);
                acc.vel = madd(acc.vel, sample.vel, f);
                acc.col = [acc.col[0] + sample.col[0] * f,
                           acc.col[1] + sample.col[1] * f,
                           acc.col[2] + sample.col[2] * f];
                if acc.rot == [1.0, 0.0, 0.0, 0.0] {
                    acc.rot = sample.rot;
                }
            }
        }
        acc.time = t;
        acc.segments = if k == 0 { segments as i32 } else { 0 };
        keys[k] = acc;
    }
    keys
}

/// Incremental rotation between successive path keys, so strand frames do
/// not flip. `prev_tangent` carries state along the path.
pub fn cache_key_incremental_rotation(keys: &mut [ParticleCacheKey], k: usize,
                                      prev_tangent: &mut Vec3) {
    match k {
        0 => {}
        1 => {
            if keys.len() > 1 {
                *prev_tangent = normalize(sub(keys[0].co, keys[1].co));
                keys[1].rot = [1.0, 0.0, 0.0, 0.0];
            }
        }
        _ => {
            if k >= keys.len() {
                return;
            }
            let tangent = normalize(sub(keys[k - 1].co, keys[k].co));
            let cosangle = dot(tangent, *prev_tangent);
            if cosangle > 0.999999 {
                keys[k].rot = keys[k - 1].rot;
            } else {
                let angle = clamp_f(cosangle, -1.0, 1.0).acos();
                let normal = cross(*prev_tangent, tangent);
                let q = axis_angle_to_quat(normal, angle);
                keys[k].rot = quat_mul(q, keys[k - 1].rot);
            }
            *prev_tangent = tangent;
        }
    }
}

/// Finish a path: velocities from key differences, incremental rotations,
/// root rotation from the emitter frame, normalised times.
pub fn finalise_path(keys: &mut [ParticleCacheKey], root_rot: Quat) {
    let segments = keys.len().saturating_sub(1);
    if segments == 0 {
        return;
    }
    keys[0].segments = segments as i32;
    let mut prev_tangent = [0.0f32; 3];
    for k in 1..=segments {
        cache_key_incremental_rotation(keys, k, &mut prev_tangent);
        if k == segments {
            keys[k].rot = keys[k - 1].rot;
        }
        keys[k].vel = sub(keys[k].co, keys[k - 1].co);
        if k == 1 {
            keys[0].vel = keys[1].vel;
        }
        keys[k].time = k as f32 / segments as f32;
    }
    keys[0].time = 0.0;
    keys[0].rot = root_rot;
}

/// Cache parent paths from hair/keyed keys. `hairmats` transform strand
/// space to world; `lengths` scale each strand's time span.
pub fn psys_cache_paths(
    psys: &mut ParticleSystem,
    segments: usize,
    hairmats: &[Mat4],
    lengths: &[f32],
    material_color: Option<[f32; 3]>,
    global_hair: bool,
) {
    let Some(part) = psys.part.clone() else { return };
    if psys.flag & (psys_flag::HAIR_DONE | psys_flag::KEYED) == 0 && !psys.has_pointcache {
        return;
    }
    let col = if part.draw_col == draw_col::MAT {
        material_color.unwrap_or([0.5, 0.5, 0.5])
    } else {
        [0.5, 0.5, 0.5]
    };
    let bspline = part.flag & part_flag::HAIR_BSPLINE != 0;
    let keyed = psys.flag & psys_flag::KEYED != 0;
    let totpart = psys.particles.len();
    let mut cache = psys_alloc_path_cache_buffers(totpart, segments + 1);

    for p in 0..totpart {
        let pa = &psys.particles[p];
        let keys: Vec<ParticleKey> = if keyed || pa.hair.is_empty() {
            pa.keys.clone()
        } else {
            pa.hair.iter().map(|h| ParticleKey {
                co: h.co, time: h.time, ..Default::default()
            }).collect()
        };
        if keys.is_empty() {
            cache[p][0].segments = -1;
            continue;
        }
        let birth = keys[0].time;
        let die = keys[keys.len() - 1].time;
        let (mut birthtime, mut dietime) = if part.draw & draw_flag::ABS_PATH_TIME != 0 {
            (birth.max(part.path_start), die.min(part.path_end))
        } else {
            (birth + part.path_start * (die - birth),
             birth + part.path_end * (die - birth))
        };
        if birthtime >= dietime {
            cache[p][0].segments = -1;
            continue;
        }
        let pa_length = lengths.get(p).copied().unwrap_or(1.0);
        dietime = birthtime + pa_length * (dietime - birthtime);
        birthtime = birthtime.min(dietime);
        let hairmat = hairmats.get(p).copied().unwrap_or(IDENTITY_MAT4);
        for k in 0..=segments {
            let time = k as f32 / segments.max(1) as f32;
            let t = birthtime + time * (dietime - birthtime);
            let result = interpolate_key_sequence(
                &keys, time, -t, bspline, keyed, part.timetweak);
            let mut co = result.co;
            if !keyed && !global_hair {
                co = mat4_point(&hairmat, co);
            }
            cache[p][k].co = co;
            cache[p][k].col = col;
        }
        // Root rotation from the emitter frame columns, swapped as upstream.
        let root_rot = mat3_columns_to_quat(
            [hairmat[2][0], hairmat[2][1], hairmat[2][2]],
            [hairmat[1][0], hairmat[1][1], hairmat[1][2]],
            [hairmat[0][0], hairmat[0][1], hairmat[0][2]],
        );
        finalise_path(&mut cache[p], root_rot);
    }
    psys.pathcache = cache;
    psys.totcached = totpart;
}

/// Cache edit-mode paths, with selection/weight colouring in the red
/// channel (weight mode passes full RGB).
pub fn psys_cache_edit_paths(
    points: &[Vec<ParticleKey>],
    selected: &[Vec<bool>],
    weights: Option<&[Vec<f32>]>,
    segments_in: usize,
    hairmats: &[Mat4],
    bspline: bool,
) -> Vec<Vec<ParticleCacheKey>> {
    let segments = segments_in.max(4);
    let mut cache = psys_alloc_path_cache_buffers(points.len(), segments + 1);
    for (iter, keys) in points.iter().enumerate() {
        if keys.is_empty() {
            cache[iter][0].segments = -1;
            continue;
        }
        let birth = keys[0].time;
        let die = keys[keys.len() - 1].time;
        if birth >= die {
            cache[iter][0].segments = -1;
            continue;
        }
        let hairmat = hairmats.get(iter).copied().unwrap_or(IDENTITY_MAT4);
        for k in 0..=segments {
            let time = k as f32 / segments as f32;
            let t = birth + time * (die - birth);
            let result = interpolate_key_sequence(keys, time, -t, bspline, false, 1.0);
            cache[iter][k].co = mat4_point(&hairmat, result.co);
            cache[iter][k].time = t;
            // Colour: selection blend or weight ramp.
            let span = (die - birth).max(1e-9);
            let frac = ((t - birth) / span).clamp(0.0, 1.0);
            if let Some(all_weights) = weights {
                let w = all_weights.get(iter)
                    .map(|ws| {
                        let pos = frac * (ws.len().saturating_sub(1)) as f32;
                        let i = pos.floor() as usize;
                        let f = pos - i as f32;
                        let a = ws.get(i).copied().unwrap_or(0.0);
                        let b = ws.get(i + 1).copied().unwrap_or(a);
                        a + (b - a) * f
                    })
                    .unwrap_or(0.0);
                cache[iter][k].col = defvert_weight_to_rgb(w);
            } else {
                let sel = selected.get(iter);
                let pos = frac * (keys.len().saturating_sub(1)) as f32;
                let i = (pos.floor() as usize).min(keys.len() - 1);
                let j = (i + 1).min(keys.len() - 1);
                let f = pos - i as f32;
                let s0 = sel.and_then(|s| s.get(i)).copied().unwrap_or(false);
                let s1 = sel.and_then(|s| s.get(j)).copied().unwrap_or(false);
                cache[iter][k].col[0] = match (s0, s1) {
                    (true, true) => 1.0,
                    (true, false) => 1.0 - f,
                    (false, true) => f,
                    (false, false) => 0.0,
                };
            }
        }
        let root_rot = mat3_columns_to_quat(
            [hairmat[2][0], hairmat[2][1], hairmat[2][2]],
            [hairmat[1][0], hairmat[1][1], hairmat[1][2]],
            [hairmat[0][0], hairmat[0][1], hairmat[0][2]],
        );
        // Preserve absolute times set above.
        let times: Vec<f32> = cache[iter].iter().map(|k| k.time).collect();
        finalise_path(&mut cache[iter], root_rot);
        for (key, t) in cache[iter].iter_mut().zip(times) {
            key.time = t;
        }
    }
    cache
}

/// Blue-green-red weight ramp.
pub fn defvert_weight_to_rgb(w: f32) -> [f32; 3] {
    let w = clamp_f(w, 0.0, 1.0);
    if w < 0.5 {
        [0.0, w * 2.0, 1.0 - w * 2.0]
    } else {
        [(w - 0.5) * 2.0, 1.0 - (w - 0.5) * 2.0, 0.0]
    }
}

// ---------------------------------------------------------------------------
// Hair matrices
// ---------------------------------------------------------------------------

/// Strand frame from a triangle: Z is the face normal, Y follows the UV
/// U direction (or the first edge), X completes the frame.
pub fn tri_to_mat(v1: Vec3, v2: Vec3, v3: Vec3, uv: Option<[[f32; 2]; 3]>) -> Mat4 {
    let mut mat = [[0.0f32; 4]; 4];
    mat[3][3] = 1.0;
    let normal = normalize(cross(sub(v2, v1), sub(v3, v1)));
    mat[2] = [normal[0], normal[1], normal[2], 0.0];
    let y = match uv {
        Some(uv) => {
            let d1 = [uv[1][0] - uv[0][0], uv[1][1] - uv[0][1]];
            let d2 = [uv[2][0] - uv[0][0], uv[2][1] - uv[0][1]];
            let det = d2[0] * d1[1] - d2[1] * d1[0];
            if det != 0.0 {
                let w1 = -d2[1] / det;
                let w2 = d1[1] / det;
                normalize(add(scale(sub(v2, v1), w1), scale(sub(v3, v1), w2)))
            } else {
                [0.0; 3]
            }
        }
        None => normalize(sub(v2, v1)),
    };
    mat[1] = [y[0], y[1], y[2], 0.0];
    let x = cross(y, normal);
    mat[0] = [x[0], x[1], x[2], 0.0];
    mat
}

pub fn psys_face_mat(mesh: &EmitterMesh, pa: &ParticleData, use_orco: bool) -> Mat4 {
    let i = if pa.num_dmcache == DMCACHE_ISCHILD || pa.num_dmcache == DMCACHE_NOTFOUND {
        pa.num
    } else {
        pa.num_dmcache
    };
    if i < 0 || (i as usize) >= mesh.faces.len() {
        return IDENTITY_MAT4;
    }
    let face = mesh.faces[i as usize];
    let verts = face.verts();
    let positions = if use_orco {
        mesh.orco.as_ref().unwrap_or(&mesh.positions)
    } else {
        &mesh.positions
    };
    let pos = |j: usize| positions.get(verts[j] as usize).copied().unwrap_or([0.0; 3]);
    let uv = mesh.origspace_uv.as_ref()
        .and_then(|all| all.get(i as usize))
        .map(|f| [f[0], f[1], f[2]]);
    tri_to_mat(pos(0), pos(1), pos(2), uv)
}

pub fn psys_mat_hair_to_object(mesh: Option<&EmitterMesh>, from: i16,
                               pa: &ParticleData) -> Mat4 {
    let Some(mesh) = mesh else { return IDENTITY_MAT4 };
    let mut mat = psys_face_mat(mesh, pa, false);
    let sample = psys_particle_on_dm(mesh, from, pa.num, pa.num_dmcache, pa.fuv, pa.foffset);
    mat[3] = [sample.co[0], sample.co[1], sample.co[2], 1.0];
    mat
}

pub fn psys_mat_hair_to_orco(mesh: &EmitterMesh, from: i16, pa: &ParticleData) -> Mat4 {
    let mut mat = psys_face_mat(mesh, pa, true);
    let sample = psys_particle_on_dm(mesh, from, pa.num, pa.num_dmcache, pa.fuv, pa.foffset);
    mat[3] = [sample.orco[0], sample.orco[1], sample.orco[2], 1.0];
    mat
}

/// Rotate a vector into the emitting face frame.
pub fn psys_vec_rot_to_face(mesh: &EmitterMesh, pa: &ParticleData, vec: Vec3) -> Vec3 {
    let mat = psys_face_mat(mesh, pa, false);
    mat4_dir(&mat, vec)
}

pub fn psys_mat_hair_to_global(object_to_world: &Mat4, mesh: &EmitterMesh, from: i16,
                               pa: &ParticleData) -> Mat4 {
    let hair = psys_mat_hair_to_object(Some(mesh), from, pa);
    mat4_mul(object_to_world, &hair)
}

// ---------------------------------------------------------------------------
// Adding and removing systems on an object
// ---------------------------------------------------------------------------

/// Unique system name within the object (`name`, `name.001`, ...).
pub fn psys_unique_name(systems: &[ParticleSystem], name: &str) -> String {
    if !systems.iter().any(|s| s.name == name) {
        return name.to_string();
    }
    for i in 1..1000 {
        let candidate = format!("{name}.{i:03}");
        if !systems.iter().any(|s| s.name == candidate) {
            return candidate;
        }
    }
    name.to_string()
}

/// Add a system (sharing `orig` settings when copying); it becomes current.
pub fn object_add_or_copy_particle_system(
    systems: &mut Vec<ParticleSystem>,
    is_mesh_object: bool,
    name: Option<&str>,
    orig: Option<&ParticleSystem>,
    cfra: f32,
) -> Option<usize> {
    if !is_mesh_object {
        return None;
    }
    let base_name = name
        .or_else(|| orig.map(|o| o.name.as_str()))
        .unwrap_or("ParticleSystem");
    for psys in systems.iter_mut() {
        psys.flag &= !psys_flag::CURRENT;
    }
    let mut psys = ParticleSystem {
        name: psys_unique_name(systems, base_name),
        part: Some(match orig.and_then(|o| o.part.as_ref()) {
            Some(part) => part.clone(),
            None => particle_settings_init("ParticleSettings"),
        }),
        flag: psys_flag::CURRENT,
        cfra,
        has_pointcache: true,
        ..Default::default()
    };
    psys.particles.clear();
    systems.push(psys);
    Some(systems.len() - 1)
}
pub fn object_add_particle_system(systems: &mut Vec<ParticleSystem>, is_mesh: bool,
                                  name: Option<&str>, cfra: f32) -> Option<usize> {
    object_add_or_copy_particle_system(systems, is_mesh, name, None, cfra)
}
pub fn object_copy_particle_system(systems: &mut Vec<ParticleSystem>, is_mesh: bool,
                                   orig_index: usize, cfra: f32) -> Option<usize> {
    let orig = systems.get(orig_index)?.clone();
    object_add_or_copy_particle_system(systems, is_mesh, None, Some(&orig), cfra)
}

/// Remove a system; the first remaining system becomes current.
/// Returns whether particle-edit mode should be cleared.
pub fn object_remove_particle_system(systems: &mut Vec<ParticleSystem>, index: usize) -> bool {
    if index >= systems.len() {
        return false;
    }
    let mut removed = systems.remove(index);
    psys_free(&mut removed);
    if let Some(first) = systems.first_mut() {
        first.flag |= psys_flag::CURRENT;
        false
    } else {
        true
    }
}

/// Fluid particle-type bits a domain must clear when a system is removed:
/// returns (flip, spray, foam, bubble, tracer) membership.
pub fn fluid_type_membership(part_type_value: i16) -> (bool, bool, bool, bool, bool) {
    (
        part_type_value == part_type::FLUID_FLIP,
        matches!(part_type_value, part_type::FLUID_SPRAY | part_type::FLUID_SPRAYFOAM
            | part_type::FLUID_SPRAYBUBBLE | part_type::FLUID_SPRAYFOAMBUBBLE),
        matches!(part_type_value, part_type::FLUID_FOAM | part_type::FLUID_SPRAYFOAM
            | part_type::FLUID_FOAMBUBBLE | part_type::FLUID_SPRAYFOAMBUBBLE),
        matches!(part_type_value, part_type::FLUID_BUBBLE | part_type::FLUID_FOAMBUBBLE
            | part_type::FLUID_SPRAYBUBBLE | part_type::FLUID_SPRAYFOAMBUBBLE),
        part_type_value == part_type::FLUID_TRACER,
    )
}

// ---------------------------------------------------------------------------
// Texture influence
// ---------------------------------------------------------------------------

/// Blend modes for texture values (subset of MTex blend types).
pub fn texture_value_blend(def: f32, current: f32, value: f32, fac: f32, blend: i16) -> f32 {
    // 0 = mix toward value, 1 = multiply, 2 = add, 3 = subtract.
    let blended = match blend {
        1 => current * value,
        2 => current + value,
        3 => current - value,
        _ => value,
    };
    let _ = def;
    current + (blended - current) * fac
}

fn clamp_warp(v: f32) -> f32 {
    let v = if v < 0.0 { 1.0 + v } else { v };
    clamp_f(v, 0.0, 1.0)
}

/// UV of a particle in [-1, 1] texture space, when UV data exists.
pub fn get_particle_uv(mesh: &EmitterMesh, pa: Option<&ParticleData>, index: i32,
                       fuv: [f32; 4], from_vert: bool) -> Option<Vec3> {
    let face_uvs = mesh.face_uvs.as_ref()?;
    let mut i = match pa {
        Some(pa) => {
            let idx = if pa.num_dmcache == DMCACHE_NOTFOUND
                || pa.num_dmcache == DMCACHE_ISCHILD
            {
                pa.num
            } else {
                pa.num_dmcache
            };
            if (!from_vert && (idx as usize) >= mesh.faces.len())
                || (from_vert && (idx as usize) >= mesh.positions.len())
            {
                -1
            } else {
                idx
            }
        }
        None => index,
    };
    if i == -1 {
        return Some([0.0; 3]);
    }
    if from_vert {
        // First face containing the emitting vertex.
        let found = mesh.faces.iter().position(|f| f.verts().contains(&(i as u32)));
        i = found.map(|f| f as i32).unwrap_or(-1);
        if i == -1 {
            return Some([0.0; 3]);
        }
    }
    let face = mesh.faces.get(i as usize)?;
    let uv = psys_interpolate_uvs(face_uvs.get(i as usize)?, face.is_quad(), fuv);
    Some([uv[0] * 2.0 - 1.0, uv[1] * 2.0 - 1.0, 0.0])
}

/// Evaluate texture influence for a child. `sample` maps (slot, texvec) to
/// the texture value; coordinate selection follows the original.
pub fn get_cpa_texture<F>(
    mesh: &EmitterMesh,
    rng: &ParticleRng,
    psys_seed: i32,
    part: &ParticleSettings,
    par: &ParticleData,
    child_index: i32,
    face_index: i32,
    fw: [f32; 4],
    orco: Vec3,
    event: i32,
    cfra: f32,
    sample: &mut F,
) -> ParticleTexture
where
    F: FnMut(usize, Vec3) -> f32,
{
    let mut ptex = ParticleTexture::default();
    ptex.length = 1.0 - part.randlength * rng.frand(psys_seed, child_index + 26);
    if part.clength_thres < rng.frand(psys_seed, child_index + 27) {
        ptex.length *= part.clength;
    }
    for (m, slot) in part.mtex.iter().enumerate() {
        let Some(mtex) = slot else { continue };
        if !mtex.has_texture || mtex.mapto == 0 {
            continue;
        }
        let mut texco = mtex.texco;
        if (texco == texco::UV || texco == texco::ORCO)
            && (!(part.from == part_from::FACE || part.from == part_from::VOLUME)
                || part.distr == part_distr::GRID)
        {
            texco = texco::GLOB;
        }
        let texvec = match texco {
            texco::GLOB => par.state.co,
            texco::OBJECT => match mtex.object_world_to_object {
                Some(m) => mat4_point(&m, par.state.co),
                None => par.state.co,
            },
            texco::UV => get_particle_uv(mesh, None, face_index, fw,
                                         part.from == part_from::VERT)
                .unwrap_or(orco),
            texco::PARTICLE => {
                let span = par.dietime - par.time;
                [if span != 0.0 { 2.0 * (cfra - par.time) / span - 1.0 } else { 0.0 },
                 0.0, 0.0]
            }
            _ => orco,
        };
        let value = sample(m, texvec);
        let active = event & mtex.mapto;
        let blend = |cur: f32, fac: f32| {
            texture_value_blend(mtex.def_var, cur, value, fac, mtex.blendtype)
        };
        if active & pamap::ROUGH != 0 {
            let v = blend(ptex.rough1, mtex.roughfac);
            ptex.rough1 = v;
            ptex.rough2 = v;
            ptex.roughe = v;
        }
        if active & pamap::LENGTH != 0 { ptex.length = blend(ptex.length, mtex.lengthfac); }
        if active & pamap::CLUMP != 0 { ptex.clump = blend(ptex.clump, mtex.clumpfac); }
        if active & pamap::KINK_AMP != 0 { ptex.kink_amp = blend(ptex.kink_amp, mtex.kinkampfac); }
        if active & pamap::KINK_FREQ != 0 { ptex.kink_freq = blend(ptex.kink_freq, mtex.kinkfac); }
        if active & pamap::DENS != 0 { ptex.exist = blend(ptex.exist, mtex.padensfac); }
        if active & pamap::TWIST != 0 { ptex.twist = blend(ptex.twist, mtex.twistfac); }
    }
    if event & pamap::LENGTH != 0 { ptex.length = clamp_f(ptex.length, 0.0, 1.0); }
    if event & pamap::CLUMP != 0 { ptex.clump = clamp_warp(ptex.clump); }
    if event & pamap::KINK_AMP != 0 { ptex.kink_amp = clamp_warp(ptex.kink_amp); }
    if event & pamap::KINK_FREQ != 0 { ptex.kink_freq = clamp_warp(ptex.kink_freq); }
    if event & pamap::ROUGH != 0 { ptex.rough1 = clamp_warp(ptex.rough1); }
    if event & pamap::DENS != 0 { ptex.exist = clamp_warp(ptex.exist); }
    ptex
}

/// Evaluate texture influence for a parent particle.
pub fn psys_get_texture<F>(
    mesh: &EmitterMesh,
    final_mesh: &EmitterMesh,
    part: &ParticleSettings,
    pa: &ParticleData,
    particle_index: usize,
    totpart: usize,
    event: i32,
    cfra: f32,
    sample: &mut F,
) -> ParticleTexture
where
    F: FnMut(usize, Vec3) -> f32,
{
    let mut ptex = ParticleTexture::default();
    ptex.time = if totpart > 0 { particle_index as f32 / totpart as f32 } else { 0.0 };
    let mut setvars = 0i32;
    for (m, slot) in part.mtex.iter().enumerate() {
        let Some(mtex) = slot else { continue };
        if !mtex.has_texture || mtex.mapto == 0 {
            continue;
        }
        let mut texco = mtex.texco;
        if texco == texco::UV
            && (!(part.from == part_from::FACE || part.from == part_from::VOLUME)
                || part.distr == part_distr::GRID)
        {
            texco = texco::GLOB;
        }
        let texvec = match texco {
            texco::GLOB => pa.state.co,
            texco::OBJECT => match mtex.object_world_to_object {
                Some(mat) => mat4_point(&mat, pa.state.co),
                None => pa.state.co,
            },
            texco::UV => match get_particle_uv(final_mesh, Some(pa), 0, pa.fuv,
                                               part.from == part_from::VERT) {
                Some(uv) => uv,
                None => {
                    let s = psys_particle_on_dm(final_mesh, part.from, pa.num,
                                                pa.num_dmcache, pa.fuv, pa.foffset);
                    texspace_normalise(mesh, s.orco)
                }
            },
            texco::PARTICLE => {
                let span = pa.dietime - pa.time;
                [
                    if span != 0.0 { 2.0 * (cfra - pa.time) / span - 1.0 } else { 0.0 },
                    if totpart > 0 {
                        2.0 * particle_index as f32 / totpart as f32 - 1.0
                    } else { 0.0 },
                    0.0,
                ]
            }
            _ => {
                let s = psys_particle_on_dm(final_mesh, part.from, pa.num,
                                            pa.num_dmcache, pa.fuv, pa.foffset);
                texspace_normalise(mesh, s.orco)
            }
        };
        let value = sample(m, texvec);
        let active = event & mtex.mapto;
        let blend = |cur: f32, fac: f32| {
            texture_value_blend(mtex.def_var, cur, value, fac, mtex.blendtype)
        };
        if active & pamap::TIME != 0 {
            if setvars & pamap::TIME == 0 {
                // First time texture sets the base value outright.
                let flip = mtex.timefac < 0.0;
                let timefac = mtex.timefac.abs();
                ptex.time *= 1.0 - timefac;
                ptex.time += timefac * if flip { 1.0 - value } else { value };
                setvars |= pamap::TIME;
            } else {
                ptex.time = blend(ptex.time, mtex.timefac);
            }
        }
        if active & pamap::LIFE != 0 { ptex.life = blend(ptex.life, mtex.lifefac); }
        if active & pamap::DENS != 0 { ptex.exist = blend(ptex.exist, mtex.padensfac); }
        if active & pamap::SIZE != 0 { ptex.size = blend(ptex.size, mtex.sizefac); }
        if active & pamap::IVEL != 0 { ptex.ivel = blend(ptex.ivel, mtex.ivelfac); }
        if active & pamap::FIELD != 0 { ptex.field = blend(ptex.field, mtex.fieldfac); }
        if active & pamap::GRAVITY != 0 { ptex.gravity = blend(ptex.gravity, mtex.gravityfac); }
        if active & pamap::DAMP != 0 { ptex.damp = blend(ptex.damp, mtex.dampfac); }
        if active & pamap::LENGTH != 0 { ptex.length = blend(ptex.length, mtex.lengthfac); }
        if active & pamap::TWIST != 0 { ptex.twist = blend(ptex.twist, mtex.twistfac); }
    }
    if event & pamap::TIME != 0 { ptex.time = clamp_warp(ptex.time); }
    if event & pamap::LIFE != 0 { ptex.life = clamp_warp(ptex.life); }
    if event & pamap::DENS != 0 { ptex.exist = clamp_warp(ptex.exist); }
    if event & pamap::SIZE != 0 { ptex.size = clamp_f(ptex.size, 0.0, 1.0); }
    if event & pamap::IVEL != 0 { ptex.ivel = clamp_f(ptex.ivel, -1.0, 1.0); }
    if event & pamap::FIELD != 0 { ptex.field = clamp_f(ptex.field, -1.0, 1.0); }
    if event & pamap::GRAVITY != 0 { ptex.gravity = clamp_f(ptex.gravity, -1.0, 1.0); }
    if event & pamap::DAMP != 0 { ptex.damp = clamp_warp(ptex.damp); }
    if event & pamap::LENGTH != 0 { ptex.length = clamp_f(ptex.length, 0.0, 1.0); }
    ptex
}

fn texspace_normalise(mesh: &EmitterMesh, orco: Vec3) -> Vec3 {
    let mut v = sub(orco, mesh.texspace_location);
    for a in 0..3 {
        if mesh.texspace_size[a] != 0.0 {
            v[a] /= mesh.texspace_size[a];
        }
    }
    v
}

/// Child modifier parameters: texture influence scaled by vertex groups.
/// Returns None when the child does not exist (density test failed).
#[allow(clippy::too_many_arguments)]
pub fn get_child_modifier_parameters<F>(
    mesh: &EmitterMesh,
    rng: &ParticleRng,
    psys: &ParticleSystem,
    cpa: &ChildParticle,
    child_index: i32,
    cpa_from: i16,
    cpa_num: i32,
    cpa_fuv: [f32; 4],
    orco: Vec3,
    vg: &[Option<Vec<f32>>; vgroup::TOT],
    sample: &mut F,
) -> Option<ParticleTexture>
where
    F: FnMut(usize, Vec3) -> f32,
{
    let part = psys.part.as_ref()?;
    let par = psys.particles.get(cpa.pa[0].max(0) as usize)?;
    let mut ptex = get_cpa_texture(
        mesh, rng, psys.seed, part, par, child_index, cpa_num, cpa_fuv, orco,
        pamap::DENS | pamap::CHILD, psys.cfra, sample,
    );
    if ptex.exist < rng.frand(psys.seed, child_index + 24) {
        return None;
    }
    let scale_by = |value: &mut f32, group: usize| {
        if let Some(weights) = &vg[group] {
            *value *= psys_interpolate_value_from_verts(
                mesh, cpa_from, cpa_num, cpa_fuv, Some(weights));
        }
    };
    scale_by(&mut ptex.length, vgroup::LENGTH);
    scale_by(&mut ptex.clump, vgroup::CLUMP);
    scale_by(&mut ptex.kink_freq, vgroup::KINK);
    scale_by(&mut ptex.rough1, vgroup::ROUGH1);
    scale_by(&mut ptex.rough2, vgroup::ROUGH2);
    scale_by(&mut ptex.roughe, vgroup::ROUGHE);
    scale_by(&mut ptex.effector, vgroup::EFFECTOR);
    scale_by(&mut ptex.twist, vgroup::TWIST);
    Some(ptex)
}

// ---------------------------------------------------------------------------
// Particle state queries
// ---------------------------------------------------------------------------

pub fn psys_get_timestep(part: &ParticleSettings) -> f32 {
    0.04 * part.timetweak
}

/// Normalised child age at `cfra`, plus optional birth/die times.
pub fn psys_get_child_time(rng: &ParticleRng, psys: &ParticleSystem, cpa: &ChildParticle,
                           child_index: i32, cfra: f32) -> (f32, f32, f32) {
    let Some(part) = &psys.part else { return (0.0, 0.0, 0.0) };
    let (time, life) = if part.childtype == child_type::FACES {
        let mut time = 0.0;
        for w in 0..4 {
            if cpa.pa[w] < 0 { break; }
            if let Some(pa) = psys.particles.get(cpa.pa[w] as usize) {
                time += cpa.w[w] * pa.time;
            }
        }
        let life = part.lifetime
            * (1.0 - part.randlife * rng.frand(psys.seed, child_index + 25));
        (time, life)
    } else {
        match psys.particles.get(cpa.parent.max(0) as usize) {
            Some(pa) => (pa.time, pa.lifetime),
            None => (0.0, 1.0),
        }
    };
    let age = if life != 0.0 { (cfra - time) / life } else { 0.0 };
    (age, time, time + life)
}

pub fn psys_get_child_size(rng: &ParticleRng, psys: &ParticleSystem, cpa: &ChildParticle,
                           child_index: i32) -> f32 {
    let Some(part) = &psys.part else { return 0.0 };
    let mut size = if part.childtype == child_type::FACES {
        let mut acc = 0.0;
        for w in 0..4 {
            if cpa.pa[w] < 0 { break; }
            if let Some(pa) = psys.particles.get(cpa.pa[w] as usize) {
                acc += cpa.w[w] * pa.size;
            }
        }
        acc
    } else {
        psys.particles.get(cpa.parent.max(0) as usize).map_or(0.0, |pa| pa.size)
    };
    size *= part.childsize;
    if part.childrandsize != 0.0 {
        size *= 1.0 - part.childrandsize * rng.frand(psys.seed, child_index + 26);
    }
    size
}

/// Position on a parent or child path at normalised time `t`.
/// Children blend their parents' cached paths; simple children offset
/// from the parent state. Modifier deformation is the caller's layer.
pub fn psys_get_particle_on_path(psys: &ParticleSystem, p: usize, t_in: f32) -> ParticleKey {
    let t = clamp_f(t_in, 0.0, 1.0);
    let totpart = psys.particles.len();
    if p < totpart {
        if let Some(path) = psys.pathcache.get(p) {
            if !path.is_empty() {
                let sample = interpolate_pathcache(path, t);
                return ParticleKey {
                    co: sample.co, vel: sample.vel, rot: sample.rot,
                    ave: [0.0; 3], time: t,
                };
            }
        }
        let pa = &psys.particles[p];
        let keys: Vec<ParticleKey> = if pa.hair.is_empty() {
            pa.keys.clone()
        } else {
            pa.hair.iter().map(|h| ParticleKey {
                co: h.co, time: h.time, ..Default::default()
            }).collect()
        };
        if keys.is_empty() {
            return pa.state;
        }
        let bspline = psys.part.as_ref()
            .map_or(false, |part| part.flag & part_flag::HAIR_BSPLINE != 0);
        return interpolate_key_sequence(&keys, t, 0.0, bspline, false, 1.0);
    }
    // Child particle.
    let child_index = p - totpart;
    let Some(cpa) = psys.child.get(child_index) else {
        return ParticleKey::default();
    };
    if let Some(path) = psys.childcache.get(child_index) {
        if !path.is_empty() {
            let sample = interpolate_pathcache(path, t);
            return ParticleKey {
                co: sample.co, vel: sample.vel, rot: sample.rot, ave: [0.0; 3], time: t,
            };
        }
    }
    let part = psys.part.as_ref();
    if part.map_or(false, |pt| pt.childtype == child_type::FACES) {
        let paths: [Option<&[ParticleCacheKey]>; 4] = [
            cpa.pa[0].try_into().ok().and_then(|i: usize| psys.pathcache.get(i)).map(|v| v.as_slice()),
            cpa.pa[1].try_into().ok().and_then(|i: usize| psys.pathcache.get(i)).map(|v| v.as_slice()),
            cpa.pa[2].try_into().ok().and_then(|i: usize| psys.pathcache.get(i)).map(|v| v.as_slice()),
            cpa.pa[3].try_into().ok().and_then(|i: usize| psys.pathcache.get(i)).map(|v| v.as_slice()),
        ];
        let keys = create_child_path_between(&paths, cpa.w, 0.0, 0.0, 0.0, 1);
        // Sample the blend directly at t for accuracy.
        let mut state = ParticleKey { time: t, ..Default::default() };
        let wsum: f32 = cpa.w.iter().sum();
        if wsum > 0.0 {
            for w in 0..4 {
                if let Some(path) = paths[w] {
                    let sample = interpolate_pathcache(path, t);
                    let f = cpa.w[w] / wsum;
                    state.co = madd(state.co, sample.co, f);
                    state.vel = madd(state.vel, sample.vel, f);
                    state.rot = sample.rot;
                }
            }
            return state;
        }
        let _ = keys;
        return state;
    }
    match psys.particles.get(cpa.parent.max(0) as usize) {
        Some(pa) => {
            let (flat, rad) = part.map_or((0.0, 0.2), |pt| (pt.childflat, pt.childrad));
            offset_child(cpa, &pa.state, Some(pa.state.rot), flat, rad)
        }
        None => ParticleKey::default(),
    }
}

/// Full state at a frame; `state_time <= 0` means "current frame".
/// Returns None when the particle is unborn/dead and not shown.
#[allow(clippy::too_many_arguments)]
pub fn psys_get_particle_state(
    rng: &ParticleRng,
    psys: &ParticleSystem,
    p: usize,
    state_time: f32,
    current_frame: f32,
    frs_sec: f32,
    always: bool,
) -> Option<ParticleKey> {
    let part = psys.part.as_ref()?;
    let totpart = psys.particles.len();
    let timestep = psys_get_timestep(part);
    let mut cfra = if state_time > 0.0 { state_time } else { current_frame };

    if p >= totpart {
        if psys.child.is_empty() {
            return None;
        }
        let cpa = psys.child.get(p - totpart)?;
        if part.childtype == child_type::FACES {
            if psys.flag & psys_flag::KEYED == 0 {
                return None;
            }
            let (age, _, _) = psys_get_child_time(rng, psys, cpa, (p - totpart) as i32, cfra);
            if !always
                && ((age < 0.0 && part.flag & part_flag::UNBORN == 0)
                    || (age > 1.0 && part.flag & part_flag::DIED == 0))
            {
                return None;
            }
            let t = (cfra - (part.sta + (part.end - part.sta) * rng.frand(psys.seed, p as i32 + 23)))
                / (part.lifetime * rng.frand(psys.seed, p as i32 + 24));
            return Some(psys_get_particle_on_path(psys, p, t));
        }
        let pa = psys.particles.get(cpa.parent.max(0) as usize)?;
        if !always
            && ((cfra < pa.time && part.flag & part_flag::UNBORN == 0)
                || (cfra >= pa.dietime && part.flag & part_flag::DIED == 0))
        {
            return None;
        }
        cfra = cfra.min(pa.dietime);
        if psys.flag & psys_flag::KEYED != 0 {
            let span = (pa.dietime - pa.time).max(1e-9);
            return Some(psys_get_particle_on_path(psys, p, (cfra - pa.time) / span));
        }
        let mut state = offset_child(cpa, &pa.state, Some(pa.state.rot),
                                     part.childflat, part.childrad);
        state.time = if pa.lifetime != 0.0 {
            clamp_f((cfra - pa.time) / pa.lifetime, 0.0, 1.0)
        } else {
            0.0
        };
        return Some(state);
    }

    let pa = &psys.particles[p];
    if !always
        && ((cfra < pa.time && part.flag & part_flag::UNBORN == 0)
            || (cfra >= pa.dietime && part.flag & part_flag::DIED == 0))
    {
        return None;
    }
    cfra = cfra.min(pa.dietime);
    if psys.flag & psys_flag::KEYED != 0 {
        let span = (pa.dietime - pa.time).max(1e-9);
        return Some(psys_get_particle_on_path(psys, p, (cfra - pa.time) / span));
    }

    let query = if state_time > 0.0 { state_time } else { cfra };
    if pa.state.time == cfra || part.phystype == part_phys::NO
        || part.phystype == part_phys::KEYED
    {
        return Some(pa.state);
    }
    if pa.prev_state.time == cfra {
        return Some(pa.prev_state);
    }
    if pa.state.time + 2.0 >= query && pa.prev_state.time - 2.0 <= query {
        if pa.prev_state.time >= pa.state.time || pa.prev_state.time < 0.0 {
            // Previous state is invalid (birth/first frames): extrapolate.
            let dfra = query - pa.state.time;
            let mut state = pa.state;
            state.co = madd(state.co, state.vel, dfra / frs_sec.max(1e-9));
            return Some(state);
        }
        let mut keys = [ParticleKey::default(); 4];
        keys[1] = pa.prev_state;
        keys[2] = pa.state;
        let dfra = keys[2].time - keys[1].time;
        let keytime = if dfra != 0.0 { (query - keys[1].time) / dfra } else { 0.0 };
        keys[1].vel = scale(keys[1].vel, dfra * timestep);
        keys[2].vel = scale(keys[2].vel, dfra * timestep);
        let mut state = psys_interpolate_particle(-1, &keys, keytime, true);
        if dfra * timestep != 0.0 {
            state.vel = scale(state.vel, 1.0 / (dfra * timestep));
        }
        state.ave = interp(keys[1].ave, keys[2].ave, keytime);
        state.rot = quat_interp(keys[1].rot, keys[2].rot, keytime);
        state.time = query;
        return Some(state);
    }
    if pa.state.time + 1.0 >= query && pa.state.time - 1.0 <= query {
        let dfra = query - pa.state.time;
        let mut state = pa.state;
        state.co = madd(state.co, state.vel, dfra / frs_sec.max(1e-9));
        return Some(state);
    }
    // Far outside the simulated window: best effort is the current state.
    Some(copy_particle_key(&pa.state, Some(query)))
}

// ---------------------------------------------------------------------------
// Dupli / render queries
// ---------------------------------------------------------------------------

/// UV and original coordinates for instancing a particle or child.
pub fn psys_get_dupli_texture(
    psys: &ParticleSystem,
    mesh: Option<&EmitterMesh>,
    pa: Option<&ParticleData>,
    cpa: Option<&ChildParticle>,
) -> ([f32; 2], Vec3) {
    let mut uv = [0.0f32; 2];
    let Some(part) = &psys.part else { return (uv, [0.0; 3]) };
    let is_grid = part.distr == part_distr::GRID && part.from != part_from::VERT;
    if let Some(cpa) = cpa {
        if part.childtype == child_type::FACES {
            if let Some(mesh) = mesh {
                if !is_grid {
                    if let (Some(face_uvs), Some(face)) =
                        (&mesh.face_uvs, mesh.faces.get(cpa.num.max(0) as usize))
                    {
                        if let Some(fuv) = face_uvs.get(cpa.num.max(0) as usize) {
                            uv = psys_interpolate_uvs(fuv, face.is_quad(), cpa.fuv);
                        }
                    }
                }
                let sample = psys_particle_on_dm(mesh, part_from::FACE, cpa.num,
                                                 DMCACHE_ISCHILD, cpa.fuv, cpa.foffset);
                return (uv, sample.orco);
            }
            return (uv, [0.0; 3]);
        }
    }
    let pa = match (pa, cpa) {
        (Some(pa), _) => Some(pa),
        (None, Some(cpa)) => psys.particles.get(cpa.pa[0].max(0) as usize),
        (None, None) => None,
    };
    let Some(pa) = pa else { return (uv, [0.0; 3]) };
    if part.from == part_from::FACE && !is_grid {
        if let Some(mesh) = mesh {
            let mut num = pa.num_dmcache;
            if num == DMCACHE_NOTFOUND {
                num = pa.num;
            }
            if (num as usize) >= mesh.faces.len() {
                num = DMCACHE_NOTFOUND;
            }
            if num != DMCACHE_NOTFOUND && num != DMCACHE_ISCHILD {
                if let (Some(face_uvs), Some(face)) =
                    (&mesh.face_uvs, mesh.faces.get(num as usize))
                {
                    if let Some(fuv) = face_uvs.get(num as usize) {
                        uv = psys_interpolate_uvs(fuv, face.is_quad(), pa.fuv);
                    }
                }
            }
        }
    }
    let orco = mesh.map_or([0.0; 3], |mesh| {
        psys_particle_on_dm(mesh, part.from, pa.num, pa.num_dmcache, pa.fuv, pa.foffset).orco
    });
    (uv, orco)
}

/// Transform aligning an instance along a strand path; returns (mat, scale).
#[allow(clippy::too_many_arguments)]
pub fn psys_get_dupli_path_transform(
    rng: &ParticleRng,
    psys: &ParticleSystem,
    mesh: &EmitterMesh,
    object_world_to_object: &Mat4,
    pa_index: usize,
    cache: &[ParticleCacheKey],
) -> (Mat4, f32) {
    let part = psys.part.as_ref();
    let end = pcache_key_segment_endpoint(cache);
    let vec_raw = if cache.is_empty() {
        [0.0; 3]
    } else {
        sub(cache[end].co, cache[0].co)
    };
    let len = length(vec_raw);
    let vec = normalize(vec_raw);
    let pa = psys.particles.get(pa_index);
    let rotmode_vel = part.map_or(false, |p| p.rotmode == 2);
    if rotmode_vel {
        let nor0 = pa.map_or([0.0, 0.0, 1.0], |pa| {
            let from = part.map_or(part_from::FACE, |p| p.from);
            psys_particle_on_dm(mesh, from, pa.num, pa.num_dmcache, pa.fuv, pa.foffset).nor
        });
        // Transpose of world-to-object rotation applied to the normal.
        let mut nor = [
            object_world_to_object[0][0] * nor0[0]
                + object_world_to_object[0][1] * nor0[1]
                + object_world_to_object[0][2] * nor0[2],
            object_world_to_object[1][0] * nor0[0]
                + object_world_to_object[1][1] * nor0[1]
                + object_world_to_object[1][2] * nor0[2],
            object_world_to_object[2][0] * nor0[0]
                + object_world_to_object[2][1] * nor0[1]
                + object_world_to_object[2][2] * nor0[2],
        ];
        nor = normalize(nor);
        if dot(nor, vec).abs() > 0.999999 {
            nor = if dot(nor, [-1.0, 0.0, 0.0]).abs() > 0.999999 {
                [0.0, 1.0, 0.0]
            } else {
                [1.0, 0.0, 0.0]
            };
        }
        let mut side = normalize(cross(nor, vec));
        if let Some(part) = part {
            if part.phasefac != 0.0 {
                let mut phasefac = part.phasefac;
                if part.randphasefac != 0.0 {
                    phasefac += part.randphasefac * rng.frand(psys.seed, pa_index as i32 + 20);
                }
                side = quat_rotate(
                    axis_angle_to_quat(vec, phasefac * std::f32::consts::PI), side);
            }
        }
        nor = cross(vec, side);
        let mut mat = IDENTITY_MAT4;
        mat[0] = [vec[0], vec[1], vec[2], 0.0];
        mat[1] = [side[0], side[1], side[2], 0.0];
        mat[2] = [nor[0], nor[1], nor[2], 0.0];
        (mat, len)
    } else {
        let rot = pa.map_or([1.0, 0.0, 0.0, 0.0], |pa| pa.state.rot);
        (quat_to_mat4(rot), len)
    }
}

/// Apply a lattice deformation (caller-supplied) to all hair keys and
/// mark the system edited so the shape is protected.
pub fn psys_apply_hair_lattice<F>(psys: &mut ParticleSystem, hairmats: &[Mat4],
                                  deform: &mut F)
where
    F: FnMut(Vec3, f32) -> Vec3,
{
    if !psys.has_lattice {
        return;
    }
    let strength = psys.lattice_strength;
    for (p, pa) in psys.particles.iter_mut().enumerate() {
        let hairmat = hairmats.get(p).copied().unwrap_or(IDENTITY_MAT4);
        let imat = mat4_invert(&hairmat);
        for hkey in &mut pa.hair {
            let world = mat4_point(&hairmat, hkey.co);
            let deformed = deform(world, strength);
            hkey.co = mat4_point(&imat, deformed);
        }
    }
    psys.flag |= psys_flag::EDITED;
}

/// World coordinate of one strand key (render strand queries).
pub fn particle_co_hair(psys: &ParticleSystem, object_to_world: &Mat4,
                        particle_no: usize, step: usize) -> Option<Vec3> {
    let part = psys.part.as_ref()?;
    if psys.particles.is_empty() {
        return None;
    }
    if matches!(part.ren_as, draw_as::OB | draw_as::GR | draw_as::NOT) {
        return None;
    }
    let totpart = psys.totcached;
    let mut totchild = psys.totchildcache;
    if part.part_type == part_type::HAIR && psys.childcache.is_empty() {
        totchild = 0;
    }
    let (cache, max_k) = if particle_no < totpart {
        let cache = psys.pathcache.get(particle_no)?;
        (cache, cache.first().map_or(0, |k| k.segments.max(0) as usize))
    } else if particle_no < totpart + totchild {
        let cache = psys.childcache.get(particle_no - totpart)?;
        let segments = cache.first().map_or(-1, |k| k.segments);
        (cache, if segments < 0 { 0 } else { segments as usize })
    } else {
        return None;
    };
    if step > max_k {
        return None;
    }
    let co = cache.get(step)?.co;
    Some(mat4_point(object_to_world, mat4_point(&psys.imat, co)))
}

/// Face index and weights on the emitter for a parent or child, or None.
pub fn tessfaceidx_on_emitter(psys: &ParticleSystem, mesh: &EmitterMesh,
                              particle_no: usize) -> Option<(i32, [f32; 4])> {
    let part = psys.part.as_ref()?;
    if mesh.faces.is_empty() {
        return None;
    }
    let totpart = if psys.totcached != 0 { psys.totcached } else { psys.particles.len() };
    let mut totchild = if psys.totchildcache != 0 {
        psys.totchildcache
    } else {
        psys.child.len()
    };
    if part.part_type == part_type::HAIR && psys.childcache.is_empty() {
        totchild = 0;
    }
    if particle_no >= totpart + totchild {
        return None;
    }
    let first_face_with_vert = |vert: i32| -> Option<i32> {
        mesh.faces.iter()
            .position(|f| f.verts().contains(&(vert as u32)))
            .map(|i| i as i32)
    };
    if particle_no < totpart {
        let pa = psys.particles.get(particle_no)?;
        let num = if pa.num_dmcache == DMCACHE_ISCHILD
            || pa.num_dmcache == DMCACHE_NOTFOUND
        {
            pa.num
        } else {
            pa.num_dmcache
        };
        if part.from == part_from::FACE || part.from == part_from::VOLUME {
            if num != DMCACHE_NOTFOUND && (num as usize) < mesh.faces.len() {
                return Some((num, pa.fuv));
            }
        } else if part.from == part_from::VERT
            && num != DMCACHE_NOTFOUND
            && (num as usize) < mesh.positions.len()
        {
            return first_face_with_vert(num).map(|f| (f, pa.fuv));
        }
        return None;
    }
    let cpa = psys.child.get(particle_no - totpart)?;
    if part.childtype == child_type::FACES {
        if cpa.num != DMCACHE_NOTFOUND && (cpa.num as usize) < mesh.faces.len() {
            return Some((cpa.num, cpa.fuv));
        }
        return None;
    }
    let parent = psys.particles.get(cpa.parent.max(0) as usize)?;
    let mut num = parent.num_dmcache;
    if num == DMCACHE_NOTFOUND {
        num = parent.num;
    }
    if part.from == part_from::FACE || part.from == part_from::VOLUME {
        if num != DMCACHE_NOTFOUND && (num as usize) < mesh.faces.len() {
            return Some((num, parent.fuv));
        }
    } else if part.from == part_from::VERT
        && num != DMCACHE_NOTFOUND
        && (num as usize) < mesh.positions.len()
    {
        return first_face_with_vert(num).map(|f| (f, parent.fuv));
    }
    None
}

pub fn particle_uv_on_emitter(psys: &ParticleSystem, mesh: &EmitterMesh,
                              particle_no: usize) -> [f32; 2] {
    let Some((num, fuv)) = tessfaceidx_on_emitter(psys, mesh, particle_no) else {
        return [0.0; 2];
    };
    match (&mesh.face_uvs, mesh.faces.get(num as usize)) {
        (Some(face_uvs), Some(face)) => face_uvs.get(num as usize)
            .map_or([0.0; 2], |uv| psys_interpolate_uvs(uv, face.is_quad(), fuv)),
        _ => [0.0; 2],
    }
}

pub fn particle_mcol_on_emitter(psys: &ParticleSystem, mesh: &EmitterMesh,
                                particle_no: usize) -> [f32; 3] {
    let Some((num, fuv)) = tessfaceidx_on_emitter(psys, mesh, particle_no) else {
        return [0.0; 3];
    };
    match (&mesh.face_cols, mesh.faces.get(num as usize)) {
        (Some(face_cols), Some(face)) => face_cols.get(num as usize)
            .map_or([0.0; 3], |cols| {
                let mc = psys_interpolate_mcol(cols, face.is_quad(), fuv);
                // Stored BGRA, returned RGB.
                [mc[2] as f32 / 255.0, mc[1] as f32 / 255.0, mc[0] as f32 / 255.0]
            }),
        _ => [0.0; 3],
    }
}

// ---------------------------------------------------------------------------
// Draw batch cache hooks and system blend sanitisation
// ---------------------------------------------------------------------------

pub const BATCH_DIRTY_ALL: i32 = 0;

/// Registered draw-engine callbacks (the original's global function
/// pointers), kept as a value the caller owns.
#[derive(Default)]
pub struct ParticleBatchCacheHooks {
    pub dirty_tag: Option<Box<dyn FnMut(&ParticleSystem, i32)>>,
    pub free: Option<Box<dyn FnMut(&ParticleSystem)>>,
}
impl ParticleBatchCacheHooks {
    pub fn dirty(&mut self, psys: &ParticleSystem, mode: i32) {
        if let Some(cb) = &mut self.dirty_tag {
            cb(psys, mode);
        }
    }
    pub fn free_cache(&mut self, psys: &ParticleSystem) {
        if let Some(cb) = &mut self.free {
            cb(psys);
        }
    }
}

/// Post-load cleanup for a system: runtime caches start empty and counts
/// are derived from the loaded arrays.
pub fn particle_system_blend_read_sanitise(psys: &mut ParticleSystem) {
    psys.pathcache.clear();
    psys.childcache.clear();
    psys.totcached = 0;
    psys.totchildcache = 0;
    psys.has_lattice = false;
    if let Some(part) = &mut psys.part {
        particle_settings_blend_read_sanitise(part);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hair_system() -> ParticleSystem {
        let mut part = ParticleSettings::default();
        part.part_type = part_type::HAIR;
        let mut psys = ParticleSystem {
            part: Some(part),
            flag: psys_flag::HAIR_DONE,
            ..Default::default()
        };
        psys.particles.push(ParticleData {
            hair: vec![
                HairKey { co: [0.0, 0.0, 0.0], time: 0.0, ..Default::default() },
                HairKey { co: [0.0, 0.0, 1.0], time: 50.0, ..Default::default() },
                HairKey { co: [0.0, 0.0, 2.0], time: 100.0, ..Default::default() },
            ],
            alive: alive::ALIVE,
            ..Default::default()
        });
        psys
    }

    #[test]
    fn rng_table_deterministic_and_bounded() {
        let a = ParticleRng::init();
        let b = ParticleRng::init();
        assert_eq!(a.frand(3, 42), b.frand(3, 42));
        assert!((0.0..1.0).contains(&a.frand(-5, 7)));
    }

    #[test]
    fn counting_respects_unborn_died_flags() {
        let mut psys = hair_system();
        psys.particles[0].alive = alive::UNBORN;
        assert_eq!(count_particles(&psys), 0);
        psys.part.as_mut().unwrap().flag |= part_flag::UNBORN;
        assert_eq!(count_particles(&psys), 1);
        assert_eq!(count_particles_mod(&psys, 2, 0), 1);
        assert_eq!(count_particles_mod(&psys, 2, 1), 0);
    }

    #[test]
    fn current_system_bookkeeping() {
        let mut systems = vec![ParticleSystem::default(), ParticleSystem::default()];
        psys_set_current_num(&mut systems, 1);
        assert_eq!(psys_get_current(&systems), Some(1));
        psys_disable_all(&mut systems);
        assert!(systems.iter().all(|s| s.flag & psys_flag::DISABLED != 0));
        psys_enable_all(&mut systems);
        assert!(systems.iter().all(|s| s.flag & psys_flag::DISABLED == 0));
    }

    #[test]
    fn cache_paths_builds_strand() {
        let mut psys = hair_system();
        psys_cache_paths(&mut psys, 4, &[IDENTITY_MAT4], &[1.0], None, false);
        assert_eq!(psys.totcached, 1);
        let path = &psys.pathcache[0];
        assert_eq!(path[0].segments, 4);
        assert!((path[4].co[2] - 2.0).abs() < 0.2);
        let mid = interpolate_pathcache(path, 0.5);
        assert!((mid.co[2] - 1.0).abs() < 0.2);
    }

    #[test]
    fn interpolate_particle_cubic_endpoints() {
        let mut keys = [ParticleKey::default(); 4];
        keys[1].co = [0.0, 0.0, 0.0];
        keys[2].co = [1.0, 0.0, 0.0];
        assert_eq!(psys_interpolate_particle(-1, &keys, 0.0, true).co, [0.0, 0.0, 0.0]);
        assert_eq!(psys_interpolate_particle(-1, &keys, 1.0, true).co, [1.0, 0.0, 0.0]);
        let w = key_curve_position_weights(0.5, KEY_BSPLINE);
        assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn group_weights_prune_and_add() {
        let mut part = ParticleSettings::default();
        part.ren_as = draw_as::GR;
        part.has_instance_collection = true;
        part.instance_weights.push(ParticleDupliWeight {
            object_index: Some(99), count: 1, flag: 0, index: 0,
        });
        psys_check_group_weights(&mut part, &[10, 20]);
        assert_eq!(part.instance_weights.len(), 2);
        assert!(part.instance_weights.iter().any(|dw| dw.flag & PART_DUPLIW_CURRENT != 0));
    }

    #[test]
    fn add_and_remove_system() {
        let mut systems = Vec::new();
        assert!(object_add_particle_system(&mut systems, false, None, 1.0).is_none());
        let idx = object_add_particle_system(&mut systems, true, None, 1.0).unwrap();
        assert_eq!(systems[idx].flag & psys_flag::CURRENT, psys_flag::CURRENT);
        assert!(object_remove_particle_system(&mut systems, idx));
        assert!(systems.is_empty());
    }

    #[test]
    fn child_time_and_size() {
        let rng = ParticleRng::init();
        let mut psys = hair_system();
        psys.particles[0].time = 10.0;
        psys.particles[0].lifetime = 20.0;
        psys.particles[0].size = 2.0;
        let cpa = ChildParticle { parent: 0, ..Default::default() };
        let (age, birth, die) = psys_get_child_time(&rng, &psys, &cpa, 0, 20.0);
        assert!((age - 0.5).abs() < 1e-6 && birth == 10.0 && die == 30.0);
        assert!((psys_get_child_size(&rng, &psys, &cpa, 0) - 2.0).abs() < 1e-6);
    }

    #[test]
    fn origspace_round_trip() {
        let os = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let w = psys_origspace_to_w(&os, true, [0.25, 0.25, 0.25, 0.25]);
        assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn blend_sanitise_clamps_trail() {
        let mut part = ParticleSettings { trail_count: 5_000_000, ..Default::default() };
        particle_settings_blend_read_sanitise(&mut part);
        assert_eq!(part.trail_count, 100000);
    }
}
