//! Particle system simulation core: emission/reset, integrators, SPH fluid
//! (double-density-relaxation and classical), basic forces/rotation,
//! sphere collision response, adaptive timestepping and system bookkeeping.
//!
//! Self-contained conversion. Emitter-mesh sampling, textures, effectors,
//! guides, point-cache IO, hair dynamics and depsgraph evaluation are
//! represented by caller-supplied data/callbacks; the numerical kernels
//! that consume them are implemented here.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/particle_system.cc";
pub const ORIGINAL_LINES: usize = 5102;
pub const STATUS: &str = "written-partial: emitter mesh sampling/texture/effector/guide evaluation via caller callbacks; point-cache disk IO, BVH/KD-tree effector search (brute-force neighbour search instead), hair dynamics/path cache, boid brain, FLIP fluid import, depsgraph particle_system_update orchestration and exact psys_frand table omitted (deterministic hash substitute)";

// ParticleSettings.type (DNA_particle_types.h)
pub const PART_EMITTER: i16 = 0;
pub const PART_HAIR: i16 = 2;
pub const PART_FLUID: i16 = 3;
pub const PART_FLUID_FLIP: i16 = 4;
pub const PART_FLUID_SPRAY: i16 = 5;
pub const PART_FLUID_BUBBLE: i16 = 6;
pub const PART_FLUID_FOAM: i16 = 7;
pub const PART_FLUID_TRACER: i16 = 8;
pub const PART_FLUID_SPRAYFOAM: i16 = 9;
pub const PART_FLUID_SPRAYBUBBLE: i16 = 10;
pub const PART_FLUID_FOAMBUBBLE: i16 = 11;
pub const PART_FLUID_SPRAYFOAMBUBBLE: i16 = 12;

// ParticleSettings.from / distr / phystype
pub const PART_FROM_VERT: i16 = 0;
pub const PART_FROM_FACE: i16 = 1;
pub const PART_FROM_VOLUME: i16 = 2;
pub const PART_FROM_CHILD: i16 = 4;
pub const PART_DISTR_JIT: i16 = 0;
pub const PART_DISTR_RAND: i16 = 1;
pub const PART_DISTR_GRID: i16 = 2;
pub const PART_PHYS_NO: i16 = 0;
pub const PART_PHYS_NEWTON: i16 = 1;
pub const PART_PHYS_KEYED: i16 = 2;
pub const PART_PHYS_BOIDS: i16 = 3;
pub const PART_PHYS_FLUID: i16 = 4;

// ParticleSettings.flag bits used here
pub const PART_UNBORN: i32 = 1 << 5;
pub const PART_ROTATIONS: i32 = 1 << 9;
pub const PART_DIE_ON_COL: i32 = 1 << 12;
pub const PART_ROT_DYN: i32 = 1 << 14;
pub const PART_SIZEMASS: i32 = 1 << 16;
pub const PART_SELF_EFFECT: i32 = 1 << 22;
pub const PART_HAIR_REGROW: i32 = 1 << 4;

// Integrator / rotation / angular-velocity modes
pub const PART_INT_EULER: i16 = 0;
pub const PART_INT_MIDPOINT: i16 = 1;
pub const PART_INT_RK4: i16 = 2;
pub const PART_INT_VERLET: i16 = 3;
pub const PART_ROT_NOR: i16 = 1;
pub const PART_ROT_VEL: i16 = 2;
pub const PART_ROT_GLOB_X: i16 = 3;
pub const PART_ROT_GLOB_Y: i16 = 4;
pub const PART_ROT_GLOB_Z: i16 = 5;
pub const PART_ROT_OB_X: i16 = 6;
pub const PART_ROT_OB_Y: i16 = 7;
pub const PART_ROT_OB_Z: i16 = 8;
pub const PART_ROT_NOR_TAN: i16 = 9;
pub const PART_AVE_VELOCITY: i16 = 1;
pub const PART_AVE_RAND: i16 = 2;
pub const PART_AVE_HORIZONTAL: i16 = 3;
pub const PART_AVE_VERTICAL: i16 = 4;
pub const PART_AVE_GLOBAL_X: i16 = 5;
pub const PART_AVE_GLOBAL_Y: i16 = 6;
pub const PART_AVE_GLOBAL_Z: i16 = 7;

// Draw modes referenced by changed-type handling
pub const PART_DRAW_NOT: i16 = 0;
pub const PART_DRAW_PATH: i16 = 6;
pub const PART_DRAW_OB: i16 = 7;
pub const PART_DRAW_GR: i16 = 8;
pub const PART_DRAW_REND: i16 = 10;

pub const PART_TIME_AUTOSF: i16 = 1 << 0;

// ParticleSystem.flag
pub const PSYS_HAIR_DYNAMICS: i32 = 1 << 2;
pub const PSYS_KEYED_TIMING: i32 = 1 << 3;
pub const PSYS_HAIR_DONE: i32 = 1 << 9;
pub const PSYS_KEYED: i32 = 1 << 10;
pub const PSYS_EDITED: i32 = 1 << 11;
pub const PSYS_OB_ANIM_RESTORE: i32 = 1 << 14;

// ParticleData.flag / alive
pub const PARS_UNEXIST: i32 = 1 << 0;
pub const PARS_NO_DISP: i32 = 1 << 1;
pub const PARS_DEAD: i32 = 1;
pub const PARS_UNBORN: i32 = 2;
pub const PARS_ALIVE: i32 = 3;
pub const PARS_DYING: i32 = 4;

// PointCache.flag (DNA_pointcache_types.h)
pub const PTCACHE_BAKED: i32 = 1 << 0;
pub const PTCACHE_BAKING: i32 = 1 << 3;
pub const PTCACHE_EXTERNAL: i32 = 1 << 9;

// Reset modes (BKE_particle.h)
pub const PSYS_RESET_ALL: i32 = 1;
pub const PSYS_RESET_DEPSGRAPH: i32 = 2;
pub const PSYS_RESET_CACHE_MISS: i32 = 4;
pub const DMCACHE_NOTFOUND: i32 = -1;
pub const DMCACHE_ISCHILD: i32 = -2;
pub const PTARGET_VALID: i32 = 2;

// SPH fluid flags / solver (DNA_particle_types.h)
pub const SPH_VISCOELASTIC_SPRINGS: i32 = 1 << 0;
pub const SPH_CURRENT_REST_LENGTH: i32 = 1 << 1;
pub const SPH_FAC_REPULSION: i32 = 1 << 2;
pub const SPH_FAC_DENSITY: i32 = 1 << 3;
pub const SPH_FAC_RADIUS: i32 = 1 << 4;
pub const SPH_FAC_VISCOSITY: i32 = 1 << 5;
pub const SPH_FAC_REST_LENGTH: i32 = 1 << 6;
pub const SPH_SOLVER_DDR: i16 = 0;
pub const SPH_SOLVER_CLASSICAL: i16 = 1;

pub const SPH_NEIGHBORS: usize = 512;
pub const MIN_TIMESTEP: f32 = 1.0 / 101.0;
pub const TIMESTEP_EXPANSION_FACTOR: f32 = 0.1;
pub const TIMESTEP_EXPANSION_TOLERANCE: f32 = 1.5;
pub const COLLISION_MIN_RADIUS: f32 = 0.001;
pub const COLLISION_MIN_DISTANCE: f32 = 0.0001;
pub const COLLISION_ZERO: f32 = 0.00001;

pub type Vec3 = [f32; 3];
pub type Quat = [f32; 4]; // w, x, y, z

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn madd(a: Vec3, b: Vec3, s: f32) -> Vec3 {
    add(a, scale(b, s))
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn len(a: Vec3) -> f32 {
    dot(a, a).sqrt()
}
fn normalize(a: Vec3) -> Vec3 {
    let l = len(a);
    if l > 0.0 {
        scale(a, 1.0 / l)
    } else {
        [0.0; 3]
    }
}

pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

pub fn quat_normalize(q: Quat) -> Quat {
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if l > 0.0 {
        [q[0] / l, q[1] / l, q[2] / l, q[3] / l]
    } else {
        [1.0, 0.0, 0.0, 0.0]
    }
}

pub fn axis_angle_to_quat(axis: Vec3, angle: f32) -> Quat {
    let axis = normalize(axis);
    if len(axis) == 0.0 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let half = angle * 0.5;
    let s = half.sin();
    [half.cos(), axis[0] * s, axis[1] * s, axis[2] * s]
}

/// Rotation aligning +X to `vec` with +Z as up reference (upstream
/// `vec_to_quat(..., OB_POSX, OB_POSZ)` behaviour, simplified basis build).
pub fn vec_to_quat(vec: Vec3) -> Quat {
    let x = normalize(vec);
    if len(x) == 0.0 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let up = if x[2].abs() > 0.999 {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let y = normalize(cross(up, x));
    let z = cross(x, y);
    // Rotation matrix columns x/y/z to quaternion.
    let m = [
        [x[0], y[0], z[0]],
        [x[1], y[1], z[1]],
        [x[2], y[2], z[2]],
    ];
    let trace = m[0][0] + m[1][1] + m[2][2];
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [
            s * 0.25,
            (m[2][1] - m[1][2]) / s,
            (m[0][2] - m[2][0]) / s,
            (m[1][0] - m[0][1]) / s,
        ]
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        [
            (m[2][1] - m[1][2]) / s,
            s * 0.25,
            (m[0][1] + m[1][0]) / s,
            (m[0][2] + m[2][0]) / s,
        ]
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        [
            (m[0][2] - m[2][0]) / s,
            (m[0][1] + m[1][0]) / s,
            s * 0.25,
            (m[1][2] + m[2][1]) / s,
        ]
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
        [
            (m[1][0] - m[0][1]) / s,
            (m[0][2] + m[2][0]) / s,
            (m[1][2] + m[2][1]) / s,
            s * 0.25,
        ]
    };
    quat_normalize(q)
}

fn quat_slerp(a: Quat, b: Quat, t: f32) -> Quat {
    let mut b = b;
    let mut d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    if d < 0.0 {
        d = -d;
        b = [-b[0], -b[1], -b[2], -b[3]];
    }
    if d > 0.9995 {
        return quat_normalize([
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
            a[3] + (b[3] - a[3]) * t,
        ]);
    }
    let theta = d.clamp(-1.0, 1.0).acos();
    let sin_theta = theta.sin();
    let wa = ((1.0 - t) * theta).sin() / sin_theta;
    let wb = (t * theta).sin() / sin_theta;
    [
        a[0] * wa + b[0] * wb,
        a[1] * wa + b[1] * wb,
        a[2] * wa + b[2] * wb,
        a[3] * wa + b[3] * wb,
    ]
}

/* ------------------------------------------------------------------ */
/* Data model                                                          */

#[derive(Clone, Copy, Debug)]
pub struct ParticleKey {
    pub co: Vec3,
    pub vel: Vec3,
    pub rot: Quat,
    pub ave: Vec3,
    pub time: f32,
}

impl Default for ParticleKey {
    fn default() -> Self {
        Self {
            co: [0.0; 3],
            vel: [0.0; 3],
            rot: [1.0, 0.0, 0.0, 0.0],
            ave: [0.0; 3],
            time: 0.0,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct BoidParticle {
    pub gravity: Vec3,
    pub health: f32,
    pub mode: i32,
    pub state_id: i32,
    pub acc: Vec3,
}

#[derive(Clone, Debug)]
pub struct ParticleData {
    pub state: ParticleKey,
    pub prev_state: ParticleKey,
    pub keys: Vec<ParticleKey>,
    pub hair: Vec<ParticleKey>,
    pub time: f32,
    pub lifetime: f32,
    pub dietime: f32,
    pub size: f32,
    pub flag: i32,
    pub alive: i32,
    pub num: i32,
    pub num_dmcache: i32,
    pub fuv: [f32; 4],
    pub foffset: f32,
    pub hair_index: i32,
    pub sphdensity: f32,
    pub boid: Option<Box<BoidParticle>>,
}

impl Default for ParticleData {
    fn default() -> Self {
        Self {
            state: ParticleKey::default(),
            prev_state: ParticleKey {
                time: -1.0,
                ..ParticleKey::default()
            },
            keys: Vec::new(),
            hair: Vec::new(),
            time: 0.0,
            lifetime: 0.0,
            dietime: 0.0,
            size: 1.0,
            flag: 0,
            alive: PARS_UNBORN,
            num: 0,
            num_dmcache: DMCACHE_NOTFOUND,
            fuv: [0.0; 4],
            foffset: 0.0,
            hair_index: 0,
            sphdensity: 0.0,
            boid: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SphFluidSettings {
    pub solver: i16,
    pub flag: i32,
    pub spring_k: f32,
    pub plasticity_constant: f32,
    pub yield_ratio: f32,
    pub rest_length: f32,
    pub viscosity_omega: f32,
    pub viscosity_beta: f32,
    pub stiffness_k: f32,
    pub stiffness_knear: f32,
    pub rest_density: f32,
    pub buoyancy: f32,
    pub radius: f32,
    pub spring_frames: i32,
}

impl Default for SphFluidSettings {
    fn default() -> Self {
        let mut fluid = Self {
            solver: SPH_SOLVER_DDR,
            flag: 0,
            spring_k: 0.0,
            plasticity_constant: 0.0,
            yield_ratio: 0.0,
            rest_length: 0.0,
            viscosity_omega: 0.0,
            viscosity_beta: 0.0,
            stiffness_k: 0.0,
            stiffness_knear: 0.0,
            rest_density: 0.0,
            buoyancy: 0.0,
            radius: 0.0,
            spring_frames: 0,
        };
        fluid_default_settings(&mut fluid);
        fluid
    }
}

/// `BKE_particlesettings_fluid_default_settings`.
pub fn fluid_default_settings(fluid: &mut SphFluidSettings) {
    fluid.spring_k = 0.0;
    fluid.plasticity_constant = 0.1;
    fluid.yield_ratio = 0.1;
    fluid.rest_length = 1.0;
    fluid.viscosity_omega = 2.0;
    fluid.viscosity_beta = 0.1;
    fluid.stiffness_k = 1.0;
    fluid.stiffness_knear = 1.0;
    fluid.rest_density = 1.0;
    fluid.buoyancy = 0.0;
    fluid.radius = 1.0;
    fluid.flag |= SPH_FAC_REPULSION
        | SPH_FAC_DENSITY
        | SPH_FAC_RADIUS
        | SPH_FAC_VISCOSITY
        | SPH_FAC_REST_LENGTH;
}

#[derive(Clone, Debug)]
pub struct ParticleSettings {
    pub part_type: i16,
    pub from: i16,
    pub distr: i16,
    pub phystype: i16,
    pub flag: i32,
    pub time_flag: i16,
    pub totpart: i32,
    pub grid_res: i32,
    pub sta: f32,
    pub end: f32,
    pub lifetime: f32,
    pub randlife: f32,
    pub disp: i32,
    pub childtype: i16,
    pub child_percent: i32,
    pub child_render_percent: i32,
    pub mass: f32,
    pub size: f32,
    pub randsize: f32,
    pub integrator: i16,
    pub rotmode: i16,
    pub avemode: i16,
    pub avefac: f32,
    pub phasefac: f32,
    pub randphasefac: f32,
    pub randrotfac: f32,
    pub normfac: f32,
    pub tanfac: f32,
    pub tanphase: f32,
    pub randfac: f32,
    pub partfac: f32,
    pub obfac: f32,
    pub ob_vel: Vec3,
    pub dragfac: f32,
    pub dampfac: f32,
    pub brownfac: f32,
    pub timetweak: f32,
    pub subframes: i32,
    pub courant_target: f32,
    pub keyed_loops: i32,
    pub draw_as: i16,
    pub ren_as: i16,
    pub path_start: f32,
    pub path_end: f32,
    pub use_modifier_stack: bool,
    pub fluid: SphFluidSettings,
    pub boid_health: f32,
    pub boid_state_id: i32,
}

impl Default for ParticleSettings {
    fn default() -> Self {
        Self {
            part_type: PART_EMITTER,
            from: PART_FROM_FACE,
            distr: PART_DISTR_JIT,
            phystype: PART_PHYS_NEWTON,
            flag: 0,
            time_flag: 0,
            totpart: 1000,
            grid_res: 10,
            sta: 1.0,
            end: 200.0,
            lifetime: 50.0,
            randlife: 0.0,
            disp: 100,
            childtype: 0,
            child_percent: 10,
            child_render_percent: 100,
            mass: 1.0,
            size: 1.0,
            randsize: 0.0,
            integrator: PART_INT_MIDPOINT,
            rotmode: PART_ROT_VEL,
            avemode: PART_AVE_VELOCITY,
            avefac: 1.0,
            phasefac: 0.0,
            randphasefac: 0.0,
            randrotfac: 0.0,
            normfac: 1.0,
            tanfac: 0.0,
            tanphase: 0.0,
            randfac: 0.0,
            partfac: 0.0,
            obfac: 0.0,
            ob_vel: [0.0; 3],
            dragfac: 0.0,
            dampfac: 0.0,
            brownfac: 0.0,
            timetweak: 1.0,
            subframes: 0,
            courant_target: 0.1,
            keyed_loops: 1,
            draw_as: PART_DRAW_REND,
            ren_as: PART_DRAW_PATH,
            path_start: 0.0,
            path_end: 100.0,
            use_modifier_stack: false,
            fluid: SphFluidSettings::default(),
            boid_health: 1.0,
            boid_state_id: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ParticleSpring {
    pub particle_index: [i32; 2],
    pub rest_length: f32,
    pub delete_flag: i32,
}

#[derive(Clone, Debug)]
pub struct ParticleTarget {
    /// Index of the target object in the caller's object list, `None` for
    /// the owning object.
    pub object_index: Option<usize>,
    /// 1-based particle-system index on that object.
    pub psys: i32,
    pub flag: i32,
    pub time: f32,
    pub duration: f32,
}

#[derive(Clone, Debug)]
pub struct ParticleSystem {
    pub name: String,
    pub part: ParticleSettings,
    pub particles: Vec<ParticleData>,
    pub child: Vec<ParticleData>,
    pub totunexist: i32,
    pub totkeyed: i32,
    pub flag: i32,
    pub pointcache_flag: i32,
    pub seed: i32,
    pub cfra: f32,
    pub dt_frac: f32,
    pub targets: Vec<ParticleTarget>,
    pub fluid_springs: Vec<ParticleSpring>,
    pub has_edit: bool,
    pub edit_edited: bool,
    pub recalc: i32,
}

impl Default for ParticleSystem {
    fn default() -> Self {
        Self {
            name: String::new(),
            part: ParticleSettings::default(),
            particles: Vec::new(),
            child: Vec::new(),
            totunexist: 0,
            totkeyed: 0,
            flag: 0,
            pointcache_flag: 0,
            seed: 0,
            cfra: 0.0,
            dt_frac: 1.0,
            targets: Vec::new(),
            fluid_springs: Vec::new(),
            has_edit: false,
            edit_edited: false,
            recalc: 0,
        }
    }
}

impl ParticleSystem {
    pub fn totpart(&self) -> i32 {
        self.particles.len() as i32
    }
    pub fn totchild(&self) -> i32 {
        self.child.len() as i32
    }
}

/// Deterministic per-particle random in [0, 1). Upstream uses a precomputed
/// scramble table; this hash keeps the same contract (stable per seed).
pub fn psys_frand(psys: &ParticleSystem, seed: u32) -> f32 {
    let mut h = (psys.seed as u32).wrapping_mul(0x9E3779B1) ^ seed.wrapping_mul(0x85EBCA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2AE35);
    h ^= h >> 16;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/* ------------------------------------------------------------------ */
/* System bookkeeping                                                  */

pub fn particles_are_dynamic(psys: &ParticleSystem) -> bool {
    if psys.pointcache_flag & PTCACHE_BAKED != 0 {
        return false;
    }
    if psys.part.part_type == PART_HAIR {
        return psys.flag & PSYS_HAIR_DYNAMICS != 0;
    }
    matches!(
        psys.part.phystype,
        PART_PHYS_NEWTON | PART_PHYS_BOIDS | PART_PHYS_FLUID
    )
}

pub fn psys_get_current_display_percentage(
    psys: &ParticleSystem,
    use_render_params: bool,
) -> f32 {
    let part = &psys.part;
    if (use_render_params && !particles_are_dynamic(psys))
        || (part.child_percent != 0 && part.childtype != 0)
        || (psys.pointcache_flag & PTCACHE_BAKING != 0)
    {
        return 1.0;
    }
    part.disp as f32 / 100.0
}

pub fn tot_particles(psys: &ParticleSystem, external_totpoint: Option<i32>) -> i32 {
    if let Some(totpoint) = external_totpoint {
        if psys.pointcache_flag & PTCACHE_EXTERNAL != 0 {
            return totpoint;
        }
    }
    if psys.part.distr == PART_DISTR_GRID && psys.part.from != PART_FROM_VERT {
        let res = psys.part.grid_res;
        return res * res * res - psys.totunexist;
    }
    psys.part.totpart - psys.totunexist
}

pub fn psys_reset(psys: &mut ParticleSystem, mode: i32) {
    if mode == PSYS_RESET_ALL || mode == PSYS_RESET_DEPSGRAPH {
        if mode == PSYS_RESET_ALL || psys.flag & PSYS_EDITED == 0 {
            if psys.totpart() != tot_particles(psys, None) {
                psys.particles.clear();
            }
            psys.totkeyed = 0;
            psys.flag &= !(PSYS_HAIR_DONE | PSYS_KEYED);
            if psys.has_edit {
                psys.has_edit = false;
                psys.edit_edited = false;
            }
        }
    } else if mode == PSYS_RESET_CACHE_MISS {
        for pa in &mut psys.particles {
            pa.flag |= PARS_NO_DISP;
        }
    }
    psys.child.clear();
    psys.fluid_springs.clear();
}

/// Make `psys.name` unique among `existing` names (`.`-separated numeric
/// suffix, like `BLI_uniquename`).
pub fn psys_unique_name(existing: &[String], psys: &mut ParticleSystem, defname: &str) {
    if !existing.iter().any(|n| n == defname) {
        psys.name = defname.to_owned();
        return;
    }
    for i in 1..1000 {
        let candidate = format!("{defname}.{i:03}");
        if !existing.iter().any(|n| n == &candidate) {
            psys.name = candidate;
            return;
        }
    }
    psys.name = defname.to_owned();
}

/// Resize the particle array, preserving the common prefix. Key/hair data
/// of preserved particles is dropped, matching upstream realloc behaviour.
pub fn realloc_particles(psys: &mut ParticleSystem, new_totpart: i32) {
    let totpart = if new_totpart < 0 {
        if psys.part.distr == PART_DISTR_GRID && psys.part.from != PART_FROM_VERT {
            let res = psys.part.grid_res;
            res * res * res
        } else {
            psys.part.totpart
        }
    } else {
        new_totpart
    }
    .max(0) as usize;

    if totpart != psys.particles.len() {
        if psys.has_edit {
            psys.has_edit = false;
            psys.edit_edited = false;
        }
        let use_boids = psys.part.phystype == PART_PHYS_BOIDS;
        psys.particles.resize_with(totpart, ParticleData::default);
        for pa in &mut psys.particles {
            pa.keys.clear();
            if use_boids && pa.boid.is_none() {
                pa.boid = Some(Box::default());
            }
        }
    }
    psys.child.clear();
}

/// Render simplify settings needed for child counts.
#[derive(Clone, Copy, Debug, Default)]
pub struct SimplifySettings {
    pub enabled: bool,
    pub particles: f32,
    pub particles_render: f32,
}

pub fn get_render_child_particle_number(
    simplify: &SimplifySettings,
    child_num: i32,
    for_render: bool,
) -> i32 {
    if simplify.enabled {
        let fac = if for_render {
            simplify.particles_render
        } else {
            simplify.particles
        };
        return (fac * child_num as f32) as i32;
    }
    child_num
}

pub fn psys_get_child_number(
    simplify: &SimplifySettings,
    psys: &ParticleSystem,
    use_render_params: bool,
) -> i32 {
    if psys.part.childtype == 0 {
        return 0;
    }
    let child_num = if use_render_params {
        psys.part.child_render_percent
    } else {
        psys.part.child_percent
    };
    get_render_child_particle_number(simplify, child_num, use_render_params)
}

pub fn psys_get_tot_child(
    simplify: &SimplifySettings,
    psys: &ParticleSystem,
    use_render_params: bool,
) -> i32 {
    psys.totpart() * psys_get_child_number(simplify, psys, use_render_params)
}

/// Derived-mesh cache mapping. `origindex` maps final-mesh elements to
/// original elements (`None` = identity / modifier stack); `origindex_poly`
/// optionally remaps through polygon indices for face emission.
#[allow(clippy::too_many_arguments)]
pub fn psys_calc_dmcache(
    psys: &mut ParticleSystem,
    deformed_only: bool,
    final_elem_count: usize,
    original_elem_count: usize,
    origindex: Option<&[i32]>,
    origindex_poly: Option<&[i32]>,
    face_lookup: &dyn Fn(i32, [f32; 4], &HashMap<i32, Vec<i32>>) -> i32,
) {
    if deformed_only {
        for pa in &mut psys.particles {
            pa.num_dmcache = DMCACHE_NOTFOUND;
        }
        return;
    }
    let use_modifier_stack = psys.part.use_modifier_stack;
    let totelem = if use_modifier_stack {
        final_elem_count
    } else {
        original_elem_count
    };
    // original element -> derived elements (prepend order like upstream).
    let mut nodearray: HashMap<i32, Vec<i32>> = HashMap::new();
    for i in 0..final_elem_count {
        let mut orig = if use_modifier_stack {
            i as i32
        } else {
            origindex.map(|o| o[i]).unwrap_or(-1)
        };
        if let Some(poly) = origindex_poly {
            if orig != -1 {
                orig = poly[orig as usize];
            }
        }
        if orig != -1 && (orig as usize) < totelem {
            nodearray.entry(orig).or_default().insert(0, i as i32);
        }
    }
    for pa in &mut psys.particles {
        if pa.num < 0 {
            pa.num_dmcache = DMCACHE_NOTFOUND;
            continue;
        }
        if use_modifier_stack {
            pa.num_dmcache = if (pa.num as usize) < totelem {
                DMCACHE_ISCHILD
            } else {
                DMCACHE_NOTFOUND
            };
        } else if psys.part.from == PART_FROM_VERT {
            pa.num_dmcache = nodearray
                .get(&pa.num)
                .and_then(|list| list.first().copied())
                .unwrap_or(DMCACHE_NOTFOUND);
        } else {
            pa.num_dmcache = face_lookup(pa.num, pa.fuv, &nodearray);
        }
    }
}

/// Partition `[startpart, endpart)` into at most `thread_count * 4` tasks.
pub fn psys_tasks_create(
    thread_count: usize,
    startpart: i32,
    endpart: i32,
) -> Vec<(i32, i32)> {
    let total = (endpart - startpart).max(0);
    let numtasks = (thread_count as i32 * 4).min(total);
    if numtasks <= 0 {
        return Vec::new();
    }
    let per_task = total / numtasks;
    let remainder = total - per_task * numtasks;
    let mut tasks = Vec::with_capacity(numtasks as usize);
    let mut p = startpart;
    for i in 0..numtasks {
        let begin = p;
        p += per_task + i32::from(i < remainder);
        tasks.push((begin, p));
    }
    debug_assert_eq!(tasks.last().unwrap().1, endpart);
    tasks
}

/* ------------------------------------------------------------------ */
/* Birth / reset                                                       */

/// Texture influence sample (subset used by this file).
#[derive(Clone, Copy, Debug)]
pub struct ParticleTexture {
    pub exist: f32,
    pub time: f32,
    pub ivel: f32,
    pub life: f32,
    pub size: f32,
    pub field: f32,
    pub gravity: f32,
    pub damp: f32,
}

impl Default for ParticleTexture {
    fn default() -> Self {
        Self {
            exist: 1.0,
            time: 0.0,
            ivel: 1.0,
            life: 1.0,
            size: 1.0,
            field: 1.0,
            gravity: 1.0,
            damp: 1.0,
        }
    }
}

pub fn init_particle_texture(
    psys: &ParticleSystem,
    pa: &mut ParticleData,
    p: usize,
    ptex: &ParticleTexture,
) {
    match psys.part.part_type {
        PART_EMITTER => {
            if ptex.exist < psys_frand(psys, p as u32 + 125) {
                pa.flag |= PARS_UNEXIST;
            }
            pa.time = psys.part.sta + (psys.part.end - psys.part.sta) * ptex.time;
        }
        PART_HAIR => {
            if ptex.exist < psys_frand(psys, p as u32 + 125) {
                pa.flag |= PARS_UNEXIST;
            }
            pa.time = 0.0;
        }
        _ => {}
    }
}

pub fn init_particle(psys: &ParticleSystem, index: usize, pa: &mut ParticleData) {
    let birth_time = index as f32 / psys.totpart().max(1) as f32;
    pa.flag &= !PARS_UNEXIST;
    pa.time = psys.part.sta + (psys.part.end - psys.part.sta) * birth_time;
    pa.hair_index = 0;
}

pub fn initialize_all_particles(psys: &mut ParticleSystem) {
    let emit_from_volume_grid = psys.part.distr == PART_DISTR_GRID
        && psys.part.from != PART_FROM_VERT
        && psys.part.from != PART_FROM_CHILD;
    let snapshot = psys.clone();
    for (i, pa) in psys.particles.iter_mut().enumerate() {
        if !(emit_from_volume_grid && pa.flag & PARS_UNEXIST != 0) {
            init_particle(&snapshot, i, pa);
        }
    }
}

/// Drop `PARS_UNEXIST` particles, compacting the array.
pub fn free_unexisting_particles(psys: &mut ParticleSystem) {
    psys.totunexist = psys
        .particles
        .iter()
        .filter(|pa| pa.flag & PARS_UNEXIST != 0)
        .count() as i32;
    if psys.totunexist == 0 {
        return;
    }
    if psys.totunexist as usize == psys.particles.len() {
        psys.particles.clear();
        psys.totunexist = 0;
        return;
    }
    psys.particles.retain(|pa| pa.flag & PARS_UNEXIST == 0);
    psys.totunexist = 0;
}

pub fn get_angular_velocity_vector(avemode: i16, state: &ParticleKey) -> Vec3 {
    match avemode {
        PART_AVE_VELOCITY => state.vel,
        PART_AVE_HORIZONTAL => cross(state.vel, [0.0, 0.0, 1.0]),
        PART_AVE_VERTICAL => {
            let temp = cross(state.vel, [0.0, 0.0, 1.0]);
            cross(temp, state.vel)
        }
        PART_AVE_GLOBAL_X => [1.0, 0.0, 0.0],
        PART_AVE_GLOBAL_Y => [0.0, 1.0, 0.0],
        PART_AVE_GLOBAL_Z => [0.0, 0.0, 1.0],
        _ => [0.0; 3],
    }
}

/// Emitter sample in world space, supplied by the caller's mesh sampling.
#[derive(Clone, Copy, Debug)]
pub struct BirthSample {
    pub loc: Vec3,
    pub nor: Vec3,
    pub utan: Vec3,
    pub vtan: Vec3,
    /// Object-to-world basis columns (normalized by caller or here).
    pub object_basis: [Vec3; 3],
    pub object_location: Vec3,
    pub object_rotation: Quat,
}

/// Compute a particle's birth state from an emitter sample. Mirrors the
/// velocity/rotation/angular-velocity composition of the upstream routine.
#[allow(clippy::too_many_arguments)]
pub fn psys_get_birth_coords(
    psys: &ParticleSystem,
    pa: &ParticleData,
    index: usize,
    sample: &BirthSample,
    ptex: &ParticleTexture,
    dtime: f32,
) -> ParticleKey {
    let part = &psys.part;
    let p = index as u32;
    let use_boids = part.phystype == PART_PHYS_BOIDS && pa.boid.is_some();
    let use_tangents = !use_boids && (part.tanfac != 0.0 || part.rotmode == PART_ROT_NOR_TAN);

    let loc = sample.loc;
    let nor = normalize(sample.nor);
    let mut vtan = sample.vtan;
    if use_tangents {
        let phase = std::f32::consts::PI * part.tanphase;
        vtan = madd(scale(vtan, -phase.cos()), sample.utan, -phase.sin());
        // Orthogonalize against the normal.
        vtan = normalize(sub(vtan, scale(nor, dot(vtan, nor))));
    }

    let random_vec = |offset: u32| -> Vec3 {
        normalize([
            2.0 * (psys_frand(psys, p + offset) - 0.5),
            2.0 * (psys_frand(psys, p + offset + 1) - 0.5),
            2.0 * (psys_frand(psys, p + offset + 2) - 0.5),
        ])
    };
    let r_vel = if part.randfac != 0.0 || use_boids {
        random_vec(10)
    } else {
        [0.0; 3]
    };
    let r_ave = if part.avemode == PART_AVE_RAND {
        random_vec(13)
    } else {
        [0.0; 3]
    };
    let r_rot = if part.randrotfac != 0.0 {
        let q = quat_normalize([
            2.0 * (psys_frand(psys, p + 16) - 0.5),
            2.0 * (psys_frand(psys, p + 17) - 0.5),
            2.0 * (psys_frand(psys, p + 18) - 0.5),
            2.0 * (psys_frand(psys, p + 19) - 0.5),
        ]);
        quat_mul(q, sample.object_rotation)
    } else {
        [1.0, 0.0, 0.0, 0.0]
    };

    let mut state = ParticleKey {
        co: loc,
        ..ParticleKey::default()
    };

    if use_boids {
        state.vel = [0.0; 3];
        state.ave = if nor[2].abs() == 1.0 {
            normalize(sub(loc, sample.object_location))
        } else {
            nor
        };
        // Basis: ave as X, -r_vel as Z.
        let dvec = scale(state.ave, dot(r_vel, state.ave));
        let x = normalize(sub(state.ave, dvec));
        let z = normalize(scale(r_vel, -1.0));
        let y = cross(z, x);
        state.rot = vec_to_quat(if len(x) > 0.0 { x } else { state.ave });
        let _ = y;
        return state;
    }

    let mut vel = [0.0; 3];
    if dtime > 0.0 {
        vel = sub(pa.state.vel, pa.prev_state.vel);
    }
    if dtime != 0.0 && part.obfac != 0.0 {
        vel = scale(sub(loc, pa.state.co), part.obfac / dtime);
    }
    if part.normfac != 0.0 {
        vel = madd(vel, nor, part.normfac);
    }
    if part.tanfac != 0.0 {
        vel = madd(vel, vtan, part.tanfac);
    }
    for i in 0..3 {
        if part.ob_vel[i] != 0.0 {
            vel = madd(vel, normalize(sample.object_basis[i]), part.ob_vel[i]);
        }
    }
    if part.randfac != 0.0 {
        vel = madd(vel, r_vel, part.randfac);
    }
    state.vel = scale(vel, ptex.ivel);
    state.co = loc;

    if part.rotmode != 0 {
        let rot_vec = match part.rotmode {
            PART_ROT_NOR | PART_ROT_NOR_TAN => nor,
            PART_ROT_VEL => vel,
            PART_ROT_GLOB_X => [1.0, 0.0, 0.0],
            PART_ROT_GLOB_Y => [0.0, 1.0, 0.0],
            PART_ROT_GLOB_Z => [0.0, 0.0, 1.0],
            PART_ROT_OB_X => sample.object_basis[0],
            PART_ROT_OB_Y => sample.object_basis[1],
            PART_ROT_OB_Z => sample.object_basis[2],
            _ => [0.0; 3],
        };
        let base = vec_to_quat(scale(rot_vec, -1.0));
        let rot = if part.randrotfac != 0.0 {
            quat_slerp(base, r_rot, part.randrotfac)
        } else {
            base
        };
        let mut phasefac = part.phasefac;
        if part.randphasefac != 0.0 {
            phasefac += part.randphasefac * psys_frand(psys, p + 20);
        }
        let q_phase = axis_angle_to_quat([1.0, 0.0, 0.0], phasefac * std::f32::consts::PI);
        state.rot = quat_normalize(quat_mul(rot, q_phase));
    }

    state.ave = [0.0; 3];
    if part.avemode != 0 {
        state.ave = if part.avemode == PART_AVE_RAND {
            r_ave
        } else {
            get_angular_velocity_vector(part.avemode, &state)
        };
        state.ave = scale(normalize(state.ave), part.avefac);
    }
    state
}

/// Reset one particle to its birth state and lifetime/alive status.
#[allow(clippy::too_many_arguments)]
pub fn reset_particle(
    psys: &mut ParticleSystem,
    index: usize,
    sample: &BirthSample,
    ptex_init: &ParticleTexture,
    ptex_life: &ParticleTexture,
    dtime: f32,
    cfra: f32,
    gravity_z: Option<f32>,
    cached_dietime: Option<f32>,
) {
    let snapshot = psys.clone();
    let part = &snapshot.part;
    let pa_snapshot = snapshot.particles[index].clone();
    let birth = psys_get_birth_coords(
        &snapshot,
        &pa_snapshot,
        index,
        sample,
        &ParticleTexture::default(),
        dtime,
    );
    let pa = &mut psys.particles[index];
    pa.state = birth;
    init_particle_texture(&snapshot, pa, index, ptex_init);

    if part.phystype == PART_PHYS_BOIDS {
        if let Some(boid) = &mut pa.boid {
            boid.gravity = [0.0, 0.0, gravity_z.filter(|g| *g != 0.0).unwrap_or(-1.0)];
            boid.health = part.boid_health;
            boid.mode = 0; // in air
            boid.state_id = part.boid_state_id;
            boid.acc = [0.0; 3];
        }
    }

    if part.part_type == PART_HAIR {
        pa.lifetime = 100.0;
    } else {
        pa.lifetime = part.lifetime * ptex_life.life;
        if part.randlife != 0.0 {
            pa.lifetime *= 1.0 - part.randlife * psys_frand(&snapshot, index as u32 + 21);
        }
    }
    pa.dietime = pa.time + pa.lifetime;
    if let Some(dietime) = cached_dietime {
        pa.dietime = pa.dietime.min(dietime);
    }
    pa.alive = if pa.time > cfra {
        PARS_UNBORN
    } else if pa.dietime <= cfra {
        PARS_DEAD
    } else {
        PARS_ALIVE
    };
    pa.state.time = cfra;
}

/* ------------------------------------------------------------------ */
/* Keyed targets                                                       */

/// Resolve a target system index; sets/clears `PTARGET_VALID`.
pub fn psys_get_target_system<'a>(
    objects: &'a [Vec<ParticleSystem>],
    owner_object: usize,
    target: &mut ParticleTarget,
) -> Option<&'a ParticleSystem> {
    let object = target.object_index.unwrap_or(owner_object);
    let found = objects
        .get(object)
        .and_then(|systems| systems.get((target.psys - 1).max(0) as usize))
        .filter(|_| target.psys >= 1);
    if found.is_some() {
        target.flag |= PTARGET_VALID;
    } else {
        target.flag &= !PTARGET_VALID;
    }
    found
}

pub fn psys_count_keyed_targets(
    psys: &mut ParticleSystem,
    objects: &[Vec<ParticleSystem>],
    owner_object: usize,
) {
    let mut keys_valid = 1;
    let mut totkeyed = 0;
    let mut targets = std::mem::take(&mut psys.targets);
    for target in &mut targets {
        match psys_get_target_system(objects, owner_object, target) {
            Some(kpsys) if kpsys.totpart() > 0 => {
                totkeyed += keys_valid;
                if psys.flag & PSYS_KEYED_TIMING != 0 && target.duration != 0.0 {
                    totkeyed += 1;
                }
            }
            _ => keys_valid = 0,
        }
    }
    psys.targets = targets;
    psys.totkeyed = totkeyed
        * if psys.flag & PSYS_KEYED_TIMING != 0 {
            1
        } else {
            psys.part.keyed_loops
        };
}

/// Fill keyed-particle keys from target systems' states (cycling targets).
pub fn set_keyed_keys(
    psys: &mut ParticleSystem,
    target_states: &[Vec<ParticleKey>],
) {
    if psys.totkeyed == 0 || target_states.is_empty() {
        for pa in &mut psys.particles {
            pa.keys.clear();
        }
        psys.flag &= !PSYS_KEYED;
        return;
    }
    let totkeys = psys.totkeyed as usize;
    let keyed_timing = psys.flag & PSYS_KEYED_TIMING != 0;
    let targets = psys.targets.clone();
    for (p, pa) in psys.particles.iter_mut().enumerate() {
        pa.keys = vec![ParticleKey::default(); totkeys];
        let mut target_idx = 0usize;
        let mut k = 0usize;
        while k < totkeys {
            let states = &target_states[target_idx % target_states.len()];
            let target = &targets[target_idx % targets.len().max(1)];
            if !states.is_empty() {
                pa.keys[k] = states[p % states.len()];
            }
            if keyed_timing {
                pa.keys[k].time = pa.time + target.time;
                if target.duration != 0.0 && k + 1 < totkeys {
                    pa.keys[k + 1] = pa.keys[k];
                    pa.keys[k + 1].time = pa.time + target.time + target.duration;
                    k += 1;
                }
            } else if totkeys > 1 {
                pa.keys[k].time = pa.time + k as f32 / (totkeys - 1) as f32 * pa.lifetime;
            } else {
                pa.keys[k].time = pa.time;
            }
            k += 1;
            target_idx += 1;
        }
    }
    psys.flag |= PSYS_KEYED;
}

pub fn psys_get_pointcache_start_end(
    psys: &ParticleSystem,
    scene_pefra: i32,
    scene_efra: i32,
) -> (i32, i32) {
    let sfra = (psys.part.sta as i32).max(1);
    let efra = ((psys.part.end + psys.part.lifetime + 1.0) as i32)
        .min(scene_pefra.max(scene_efra));
    (sfra, efra)
}

/* ------------------------------------------------------------------ */
/* Integration                                                         */

pub fn particle_mass(part: &ParticleSettings, pa: &ParticleData) -> f32 {
    if part.flag & PART_SIZEMASS != 0 {
        part.mass * pa.size
    } else {
        part.mass
    }
}

pub fn psys_get_timestep(part: &ParticleSettings) -> f32 {
    0.04 * part.timetweak
}

/// Integrate one particle. `force_fn(state) -> (force, impulse)` is
/// evaluated at the integrator's stage states.
pub fn integrate_particle(
    part: &ParticleSettings,
    pa: &mut ParticleData,
    dtime: f32,
    external_acceleration: Option<Vec3>,
    force_fn: &mut dyn FnMut(&ParticleKey) -> (Vec3, Vec3),
) {
    let mass = particle_mass(part, pa);
    let oldpos = pa.state.co;
    let mut integrator = part.integrator;
    if pa.prev_state.time < 0.0 && integrator == PART_INT_VERLET {
        integrator = PART_INT_EULER;
    }
    let steps = match integrator {
        PART_INT_MIDPOINT => 2,
        PART_INT_RK4 => 4,
        _ => 1,
    };
    let mut states = [pa.state; 4];
    states[0].time = 0.0;
    let mut dx = [[0.0; 3]; 4];
    let mut dv = [[0.0; 3]; 4];

    for i in 0..steps {
        let (force, impulse) = force_fn(&states[i]);
        let mut acceleration = scale(force, 1.0 / mass);
        if let Some(ext) = external_acceleration {
            acceleration = add(acceleration, ext);
        }
        states[i].vel = add(states[i].vel, impulse);

        match integrator {
            PART_INT_MIDPOINT => {
                if i == 0 {
                    states[1].co = madd(states[0].co, states[0].vel, dtime * 0.5);
                    states[1].vel = madd(states[0].vel, acceleration, dtime * 0.5);
                    states[1].time = dtime * 0.5;
                } else {
                    pa.state.co = madd(states[0].co, states[1].vel, dtime);
                    pa.state.vel = madd(states[0].vel, acceleration, dtime);
                }
            }
            PART_INT_RK4 => match i {
                0 => {
                    dx[0] = scale(states[0].vel, dtime);
                    dv[0] = scale(acceleration, dtime);
                    states[1].co = madd(states[0].co, dx[0], 0.5);
                    states[1].vel = madd(states[0].vel, dv[0], 0.5);
                    states[1].time = dtime * 0.5;
                }
                1 => {
                    dx[1] = scale(madd(states[0].vel, dv[0], 0.5), dtime);
                    dv[1] = scale(acceleration, dtime);
                    states[2].co = madd(states[0].co, dx[1], 0.5);
                    states[2].vel = madd(states[0].vel, dv[1], 0.5);
                    states[2].time = dtime * 0.5;
                }
                2 => {
                    dx[2] = scale(madd(states[0].vel, dv[1], 0.5), dtime);
                    dv[2] = scale(acceleration, dtime);
                    states[3].co = add(states[0].co, dx[2]);
                    states[3].vel = add(states[0].vel, dv[2]);
                    states[3].time = dtime;
                }
                _ => {
                    dx[3] = scale(add(states[0].vel, dv[2]), dtime);
                    dv[3] = scale(acceleration, dtime);
                    pa.state.co = madd(
                        madd(
                            madd(madd(states[0].co, dx[0], 1.0 / 6.0), dx[1], 1.0 / 3.0),
                            dx[2],
                            1.0 / 3.0,
                        ),
                        dx[3],
                        1.0 / 6.0,
                    );
                    pa.state.vel = madd(
                        madd(
                            madd(madd(states[0].vel, dv[0], 1.0 / 6.0), dv[1], 1.0 / 3.0),
                            dv[2],
                            1.0 / 3.0,
                        ),
                        dv[3],
                        1.0 / 6.0,
                    );
                }
            },
            PART_INT_VERLET => {
                pa.state.vel = madd(pa.prev_state.vel, acceleration, dtime);
                pa.state.co = madd(pa.prev_state.co, pa.state.vel, dtime);
                pa.state.vel = scale(sub(pa.state.co, oldpos), 1.0 / dtime);
            }
            _ => {
                // Euler
                pa.state.co = madd(states[0].co, states[0].vel, dtime);
                pa.state.vel = madd(states[0].vel, acceleration, dtime);
            }
        }
    }
}

/* ------------------------------------------------------------------ */
/* SPH fluid                                                           */

pub fn sph_spring_add(psys: &mut ParticleSystem, spring: ParticleSpring) -> usize {
    psys.fluid_springs.push(spring);
    psys.fluid_springs.len() - 1
}

pub fn sph_spring_delete(psys: &mut ParticleSystem, j: usize) {
    psys.fluid_springs.swap_remove(j);
}

/// Plasticity adjustment of viscoelastic spring rest lengths; springs that
/// stretched past `4 * size` are deleted.
pub fn sph_springs_modify(psys: &mut ParticleSystem, dtime: f32) {
    let fluid = psys.part.fluid.clone();
    if fluid.flag & SPH_VISCOELASTIC_SPRINGS == 0 || fluid.spring_k == 0.0 {
        return;
    }
    let timefix = 25.0 * dtime;
    for spring in &mut psys.fluid_springs {
        let (i1, i2) = (
            spring.particle_index[0] as usize,
            spring.particle_index[1] as usize,
        );
        let rij = len(sub(
            psys.particles[i2].prev_state.co,
            psys.particles[i1].prev_state.co,
        ));
        let lij = spring.rest_length;
        let d = fluid.yield_ratio * timefix * lij;
        if rij > lij + d {
            spring.rest_length += fluid.plasticity_constant * (rij - lij - d) * timefix;
        } else if rij < lij - d {
            spring.rest_length -= fluid.plasticity_constant * (lij - d - rij) * timefix;
        }
        if spring.rest_length > 4.0 * psys.particles[i1].size {
            spring.delete_flag = 1;
        }
    }
    let mut i = psys.fluid_springs.len();
    while i > 0 {
        i -= 1;
        if psys.fluid_springs[i].delete_flag != 0 {
            sph_spring_delete(psys, i);
        }
    }
}

pub fn sph_springhash_build(psys: &ParticleSystem) -> HashMap<(i32, i32), usize> {
    psys.fluid_springs
        .iter()
        .enumerate()
        .map(|(i, s)| ((s.particle_index[0], s.particle_index[1]), i + 1))
        .collect()
}

/// Neighbour indices within `radius` of `co` (brute force; upstream uses a
/// BVH range query), capped at `SPH_NEIGHBORS`, excluding `exclude`.
pub fn sph_neighbors(
    particles: &[ParticleData],
    co: Vec3,
    radius: f32,
    exclude: usize,
    use_prev_state: bool,
) -> Vec<usize> {
    let radius_sq = radius * radius;
    let mut out = Vec::new();
    for (i, pa) in particles.iter().enumerate() {
        if i == exclude || pa.alive != PARS_ALIVE {
            continue;
        }
        let pos = if use_prev_state {
            pa.prev_state.co
        } else {
            pa.state.co
        };
        if dot(sub(pos, co), sub(pos, co)) <= radius_sq {
            out.push(i);
            if out.len() >= SPH_NEIGHBORS {
                break;
            }
        }
    }
    out
}

pub struct SphData {
    pub mass: f32,
    pub hfac: f32,
    pub pass: i32,
    pub element_size: f32,
    pub flow: Vec3,
    pub new_springs: Vec<ParticleSpring>,
}

impl SphData {
    pub fn new(solver: i16) -> Self {
        Self {
            mass: 1.0,
            hfac: if solver == SPH_SOLVER_DDR { 1.0 } else { 0.5 },
            pass: 0,
            element_size: f32::MAX,
            flow: [0.0; 3],
            new_springs: Vec::new(),
        }
    }
}

fn sph_interaction_radius(part: &ParticleSettings, pa_size: f32) -> f32 {
    part.fluid.radius
        * if part.fluid.flag & SPH_FAC_RADIUS != 0 {
            4.0 * pa_size
        } else {
            1.0
        }
}

fn sph_rest_density(part: &ParticleSettings) -> f32 {
    part.fluid.rest_density
        * if part.fluid.flag & SPH_FAC_DENSITY != 0 {
            4.77
        } else {
            1.0
        }
}

/// DDR density accumulation: returns (density, near_density, neighbours).
pub fn sph_density(
    psys: &ParticleSystem,
    index: usize,
    co: Vec3,
    sphdata: &SphData,
) -> (f32, f32, Vec<usize>) {
    let part = &psys.part;
    let pa = &psys.particles[index];
    let radius = sph_interaction_radius(part, pa.size);
    let h = radius * sphdata.hfac;
    let massfac = part.mass / sphdata.mass;
    let mut data = [0.0f32; 2];
    let mut neighbors = Vec::new();
    for i in sph_neighbors(&psys.particles, co, radius, index, true) {
        let npa = &psys.particles[i];
        let dist_sq = dot(
            sub(npa.prev_state.co, co),
            sub(npa.prev_state.co, co),
        );
        if dist_sq < f32::EPSILON {
            continue;
        }
        neighbors.push(i);
        let mut q = (1.0 - dist_sq.sqrt() / h) * massfac;
        if part.flag & PART_SIZEMASS != 0 {
            q *= npa.size;
        }
        data[0] += q * q;
        data[1] += q * q * q;
    }
    (data[0], data[1], neighbors)
}

fn sph_particle_courant(
    psys: &ParticleSystem,
    index: usize,
    neighbors: &[usize],
    sphdata: &mut SphData,
) {
    if neighbors.is_empty() {
        sphdata.element_size = f32::MAX;
        sphdata.flow = [0.0; 3];
        return;
    }
    let pa = &psys.particles[index];
    let mut dist = 0.0;
    let mut flow = [0.0; 3];
    for &i in neighbors {
        let npa = &psys.particles[i];
        dist += len(sub(pa.prev_state.co, npa.prev_state.co));
        flow = add(flow, npa.prev_state.vel);
    }
    dist += psys.part.fluid.radius;
    sphdata.element_size = dist / neighbors.len() as f32;
    sphdata.flow = scale(flow, 1.0 / neighbors.len() as f32);
}

/// Double-density-relaxation force on one particle.
pub fn sph_force(
    psys: &ParticleSystem,
    index: usize,
    state: &ParticleKey,
    gravity: Option<Vec3>,
    springhash: &HashMap<(i32, i32), usize>,
    sphdata: &mut SphData,
) -> Vec3 {
    let part = &psys.part;
    let fluid = &part.fluid;
    let pa = &psys.particles[index];
    let visc = fluid.viscosity_omega;
    let stiff_visc = fluid.viscosity_beta
        * if fluid.flag & SPH_FAC_VISCOSITY != 0 {
            fluid.viscosity_omega
        } else {
            1.0
        };
    let inv_mass = 1.0 / sphdata.mass;
    let radius = sph_interaction_radius(part, pa.size);
    let h = radius * sphdata.hfac;
    let rest_density = sph_rest_density(part);
    let rest_length = fluid.rest_length
        * if fluid.flag & SPH_FAC_REST_LENGTH != 0 {
            2.588 * pa.size
        } else {
            1.0
        };
    let stiffness_near = fluid.stiffness_knear
        * if fluid.flag & SPH_FAC_REPULSION != 0 {
            fluid.stiffness_k
        } else {
            1.0
        };

    let (density, near_density, neighbors) = sph_density(psys, index, state.co, sphdata);
    let pressure = fluid.stiffness_k * (density - rest_density);
    let near_pressure = stiffness_near * near_density;

    let mut force = [0.0; 3];
    for &i in &neighbors {
        let npa = &psys.particles[i];
        let co = madd(npa.prev_state.co, npa.prev_state.vel, state.time);
        let vec = sub(co, state.co);
        let rij = len(vec);
        if rij == 0.0 {
            continue;
        }
        let vec = scale(vec, 1.0 / rij);
        let mut q = (1.0 - rij / h) * part.mass * inv_mass;
        if part.flag & PART_SIZEMASS != 0 {
            q *= npa.size;
        }
        force = madd(force, vec, -(pressure + near_pressure * q) * q);
        if visc > 0.0 || stiff_visc > 0.0 {
            let dv = sub(npa.prev_state.vel, state.vel);
            let u = dot(vec, dv);
            if u < 0.0 && visc > 0.0 {
                force = madd(force, vec, 0.5 * q * visc * u);
            }
            if u > 0.0 && stiff_visc > 0.0 {
                force = madd(force, vec, 0.5 * q * stiff_visc * u);
            }
        }
        if fluid.spring_k > 0.0 {
            if fluid.flag & SPH_VISCOELASTIC_SPRINGS != 0 {
                if let Some(&spring_index) = springhash.get(&(index as i32, i as i32)) {
                    let spring = &psys.fluid_springs[spring_index - 1];
                    force = madd(
                        force,
                        vec,
                        -10.0 * fluid.spring_k * (1.0 - rij / h) * (spring.rest_length - rij),
                    );
                } else if fluid.spring_frames == 0
                    || (pa.prev_state.time - pa.time) <= fluid.spring_frames as f32
                {
                    sphdata.new_springs.push(ParticleSpring {
                        particle_index: [index as i32, i as i32],
                        rest_length: if fluid.flag & SPH_CURRENT_REST_LENGTH != 0 {
                            rij
                        } else {
                            rest_length
                        },
                        delete_flag: 0,
                    });
                }
            } else {
                force = madd(
                    force,
                    vec,
                    -10.0 * fluid.spring_k * (1.0 - rij / h) * (rest_length - rij),
                );
            }
        }
    }
    if fluid.buoyancy > 0.0 {
        if let Some(gravity) = gravity {
            force = madd(force, gravity, fluid.buoyancy * (density - rest_density));
        }
    }
    if sphdata.pass == 0 && part.time_flag & PART_TIME_AUTOSF != 0 {
        sph_particle_courant(psys, index, &neighbors, sphdata);
    }
    sphdata.pass += 1;
    force
}

/// Classical SPH density (Wendland kernel), clamped near rest density.
pub fn sphclassical_calc_density(
    psys: &ParticleSystem,
    index: usize,
    sphdata: &SphData,
) -> f32 {
    let part = &psys.part;
    let fluid = &part.fluid;
    let radius = sph_interaction_radius(part, part.size);
    let h = radius * sphdata.hfac;
    let co = psys.particles[index].state.co;
    let qfac = 21.0 / (256.0 * std::f32::consts::PI);
    let mut density = 0.0;
    for i in sph_neighbors(&psys.particles, co, radius, usize::MAX, false) {
        let npa = &psys.particles[i];
        let rij = len(sub(npa.state.co, co));
        let rij_h = rij / h;
        if rij_h > 2.0 {
            continue;
        }
        let mut q = qfac / h.powi(3) * (2.0 - rij_h).powi(4) * (1.0 + 2.0 * rij_h);
        q *= part.mass;
        if part.flag & PART_SIZEMASS != 0 {
            q *= psys.particles[index].size;
        }
        density += q;
    }
    density.clamp(fluid.rest_density * 0.9, fluid.rest_density * 1.1)
}

/// Classical SPH force (Tait equation of state, Wendland gradient).
pub fn sphclassical_force(
    psys: &ParticleSystem,
    index: usize,
    state: &ParticleKey,
    gravity: Option<Vec3>,
    sphdata: &mut SphData,
) -> Vec3 {
    let part = &psys.part;
    let fluid = &part.fluid;
    let pa = &psys.particles[index];
    let radius = sph_interaction_radius(part, pa.size);
    let h = radius * sphdata.hfac;
    let rest_density = sph_rest_density(part);
    let stiffness = fluid.stiffness_k * fluid.stiffness_k;
    let pressure = stiffness * ((pa.sphdensity / rest_density).powi(7) - 1.0);
    let qfac2 = 42.0 / (256.0 * std::f32::consts::PI) * sphdata.mass / h.powi(3);

    let neighbors = sph_neighbors(&psys.particles, state.co, radius, index, true);
    let mut force = [0.0; 3];
    for &i in &neighbors {
        let npa = &psys.particles[i];
        let co = madd(npa.prev_state.co, npa.prev_state.vel, state.time);
        let vec = sub(co, state.co);
        let rij = len(vec);
        if rij == 0.0 {
            continue;
        }
        let vec = scale(vec, 1.0 / rij);
        let rij_h = rij / h;
        if rij_h > 2.0 {
            continue;
        }
        let npressure = stiffness * ((npa.sphdensity / rest_density).powi(7) - 1.0);
        let mut dq = qfac2
            * (2.0 * (2.0 - rij_h).powi(4) - 4.0 * (2.0 - rij_h).powi(3) * (1.0 + 2.0 * rij_h));
        if part.flag & PART_SIZEMASS != 0 {
            dq *= npa.size;
        }
        let pressure_term =
            pressure / pa.sphdensity.powi(2) + npressure / npa.sphdensity.powi(2);
        force = madd(force, vec, pressure_term * dq);
        if fluid.viscosity_omega > 0.0 {
            let dv = sub(npa.prev_state.vel, pa.prev_state.vel);
            let mut u = dot(vec, dv);
            u *= -dq / h * fluid.viscosity_omega
                / (0.5 * npa.sphdensity + 0.5 * pa.sphdensity);
            force = madd(force, vec, u);
        }
    }
    if fluid.buoyancy > 0.0 {
        if let Some(gravity) = gravity {
            force = madd(
                force,
                gravity,
                fluid.buoyancy * (pa.sphdensity - rest_density),
            );
        }
    }
    if sphdata.pass == 0 && part.time_flag & PART_TIME_AUTOSF != 0 {
        sph_particle_courant(psys, index, &neighbors, sphdata);
    }
    sphdata.pass += 1;
    force
}

pub fn psys_sph_flush_springs(psys: &mut ParticleSystem, sphdata: &mut SphData) {
    for spring in sphdata.new_springs.drain(..) {
        sph_spring_add(psys, spring);
    }
}

/// One SPH integration step for a particle; effector/gravity acceleration
/// already applied to `state.vel` is recovered as external acceleration.
pub fn sph_integrate(
    psys: &mut ParticleSystem,
    index: usize,
    dfra: f32,
    gravity: Option<Vec3>,
    springhash: &HashMap<(i32, i32), usize>,
    sphdata: &mut SphData,
) {
    let part = psys.part.clone();
    let dtime = dfra * psys_get_timestep(&part);
    sphdata.mass = particle_mass(&part, &psys.particles[index]);
    sphdata.pass = 0;
    let effector_acceleration = scale(
        sub(
            psys.particles[index].state.vel,
            psys.particles[index].prev_state.vel,
        ),
        1.0 / dtime,
    );
    psys.particles[index].state = psys.particles[index].prev_state;

    // Force evaluation needs the whole system while the particle mutates;
    // work on a snapshot for neighbour reads.
    let snapshot = psys.clone();
    let solver = part.fluid.solver;
    let mut pa = psys.particles[index].clone();
    {
        let sphdata_ref = &mut *sphdata;
        let mut force_fn = |state: &ParticleKey| -> (Vec3, Vec3) {
            let force = if solver == SPH_SOLVER_DDR {
                sph_force(&snapshot, index, state, gravity, springhash, sphdata_ref)
            } else {
                sphclassical_force(&snapshot, index, state, gravity, sphdata_ref)
            };
            (force, [0.0; 3])
        };
        integrate_particle(
            &part,
            &mut pa,
            dtime,
            Some(effector_acceleration),
            &mut force_fn,
        );
    }
    psys.particles[index] = pa;
}

/* ------------------------------------------------------------------ */
/* Basic physics                                                       */

/// Drag + Brownian force; effector force/impulse supplied by caller and
/// scaled by the texture field factor.
pub fn basic_force(
    part: &ParticleSettings,
    pa: &ParticleData,
    state: &ParticleKey,
    ptex: &ParticleTexture,
    effector_force: Vec3,
    effector_impulse: Vec3,
    rng: &mut dyn FnMut() -> f32,
) -> (Vec3, Vec3) {
    let mut force = scale(effector_force, ptex.field);
    let impulse = scale(effector_impulse, ptex.field);
    if part.dragfac != 0.0 {
        force = madd(
            force,
            state.vel,
            -part.dragfac * pa.size * pa.size * len(state.vel),
        );
    }
    if part.brownfac != 0.0 {
        for i in 0..3 {
            force[i] += (rng() - 0.5) * part.brownfac;
        }
    }
    (force, impulse)
}

#[allow(clippy::too_many_arguments)]
pub fn basic_integrate(
    psys: &mut ParticleSystem,
    index: usize,
    dfra: f32,
    cfra: f32,
    ptex: &ParticleTexture,
    gravity: Option<Vec3>,
    effector: &dyn Fn(&ParticleKey) -> (Vec3, Vec3),
    rng: &mut dyn FnMut() -> f32,
) {
    let part = psys.part.clone();
    let dtime = dfra * psys_get_timestep(&part);
    psys.particles[index].state.ave = psys.particles[index].prev_state.ave;
    let pa_snapshot = psys.particles[index].clone();
    let mut pa = pa_snapshot.clone();
    {
        let mut force_fn = |state: &ParticleKey| -> (Vec3, Vec3) {
            let (ef, ei) = effector(state);
            basic_force(&part, &pa_snapshot, state, ptex, ef, ei, rng)
        };
        integrate_particle(&part, &mut pa, dtime, gravity, &mut force_fn);
    }
    if part.dampfac != 0.0 {
        pa.state.vel = scale(
            pa.state.vel,
            1.0 - part.dampfac * ptex.damp * 25.0 * dtime,
        );
    }
    let _ = cfra;
    psys.particles[index] = pa;
}

pub fn basic_rotate(part: &ParticleSettings, pa: &mut ParticleData, dfra: f32, timestep: f32) {
    let dtime = dfra * timestep;
    if part.flag & PART_ROTATIONS == 0 {
        pa.state.rot = [1.0, 0.0, 0.0, 0.0];
        return;
    }
    let extrotfac = if part.flag & PART_ROT_DYN != 0 {
        len(pa.state.ave)
    } else {
        0.0
    };
    let mut rot2: Quat = [1.0, 0.0, 0.0, 0.0];
    if part.flag & PART_ROT_DYN != 0
        && matches!(
            part.avemode,
            PART_AVE_VELOCITY | PART_AVE_HORIZONTAL | PART_AVE_VERTICAL
        )
    {
        let len1 = len(pa.prev_state.vel);
        let len2 = len(pa.state.vel);
        if len1 == 0.0 || len2 == 0.0 {
            pa.state.ave = [0.0; 3];
        } else {
            let angle_cos = (dot(pa.prev_state.vel, pa.state.vel) / (len1 * len2))
                .clamp(-1.0, 1.0);
            pa.state.ave = scale(
                normalize(cross(pa.prev_state.vel, pa.state.vel)),
                angle_cos.acos() / dtime,
            );
        }
        let vec = get_angular_velocity_vector(part.avemode, &pa.state);
        rot2 = axis_angle_to_quat(vec, dtime * part.avefac);
    }
    let rotfac = len(pa.state.ave);
    let rot1 = if rotfac == 0.0 || part.flag & PART_ROT_DYN == 0 || extrotfac == 0.0 {
        [1.0, 0.0, 0.0, 0.0]
    } else {
        axis_angle_to_quat(pa.state.ave, rotfac * dtime)
    };
    pa.state.rot = quat_normalize(quat_mul(rot2, quat_mul(rot1, pa.prev_state.rot)));
}

/* ------------------------------------------------------------------ */
/* Collision                                                           */

/// A collision triangle with its interpolated velocity/normal data.
#[derive(Clone, Copy, Debug)]
pub struct CollisionElement {
    pub tri: [Vec3; 3],
    pub vel: [Vec3; 3],
    pub nor: Vec3,
}

impl CollisionElement {
    pub fn point_velocity(&self, barycentric: [f32; 3]) -> Vec3 {
        add(
            add(scale(self.vel[0], barycentric[0]), scale(self.vel[1], barycentric[1])),
            scale(self.vel[2], barycentric[2]),
        )
    }
}

pub fn barycentric(p: Vec3, tri: [Vec3; 3]) -> [f32; 3] {
    let v0 = sub(tri[1], tri[0]);
    let v1 = sub(tri[2], tri[0]);
    let v2 = sub(p, tri[0]);
    let d00 = dot(v0, v0);
    let d01 = dot(v0, v1);
    let d11 = dot(v1, v1);
    let d20 = dot(v2, v0);
    let d21 = dot(v2, v1);
    let denom = d00 * d11 - d01 * d01;
    if denom.abs() < 1e-12 {
        return [1.0, 0.0, 0.0];
    }
    let v = (d11 * d20 - d01 * d21) / denom;
    let w = (d00 * d21 - d01 * d20) / denom;
    [1.0 - v - w, v, w]
}

pub fn closest_on_segment(p: Vec3, a: Vec3, b: Vec3) -> Vec3 {
    let ab = sub(b, a);
    let t = if dot(ab, ab) > 0.0 {
        (dot(sub(p, a), ab) / dot(ab, ab)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    madd(a, ab, t)
}

pub fn closest_on_tri(p: Vec3, tri: [Vec3; 3]) -> Vec3 {
    let bary = barycentric(p, tri);
    if bary.iter().all(|&b| b >= 0.0) {
        // Project onto the plane.
        let nor = normalize(cross(sub(tri[1], tri[0]), sub(tri[2], tri[0])));
        return sub(p, scale(nor, dot(sub(p, tri[0]), nor)));
    }
    let candidates = [
        closest_on_segment(p, tri[0], tri[1]),
        closest_on_segment(p, tri[1], tri[2]),
        closest_on_segment(p, tri[2], tri[0]),
    ];
    *candidates
        .iter()
        .min_by(|a, b| {
            dot(sub(p, **a), sub(p, **a))
                .partial_cmp(&dot(sub(p, **b), sub(p, **b)))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap()
}

/// Signed distance from a sphere centre to the element plane, minus radius.
pub fn nr_signed_distance_to_plane(p: Vec3, radius: f32, element: &CollisionElement) -> (f32, Vec3) {
    let nor = normalize(element.nor);
    (dot(sub(p, element.tri[0]), nor) - radius, nor)
}

pub fn nr_distance_to_edge(p: Vec3, radius: f32, a: Vec3, b: Vec3) -> (f32, Vec3) {
    let closest = closest_on_segment(p, a, b);
    let diff = sub(p, closest);
    let dist = len(diff);
    (
        dist - radius,
        if dist > 0.0 {
            scale(diff, 1.0 / dist)
        } else {
            [0.0, 0.0, 1.0]
        },
    )
}

pub fn nr_distance_to_vert(p: Vec3, radius: f32, v: Vec3) -> (f32, Vec3) {
    let diff = sub(p, v);
    let dist = len(diff);
    (
        dist - radius,
        if dist > 0.0 {
            scale(diff, 1.0 / dist)
        } else {
            [0.0, 0.0, 1.0]
        },
    )
}

/// Newton–Raphson search for the time in `[0, 1]` (fraction of the step
/// from `co0` to `co1`) at which the sphere touches the element, using the
/// supplied signed-distance function.
pub fn collision_newton_raphson(
    co0: Vec3,
    co1: Vec3,
    distance_fn: &dyn Fn(Vec3) -> (f32, Vec3),
) -> Option<(f32, Vec3)> {
    let (d0, _) = distance_fn(co0);
    let (d1, nor1) = distance_fn(co1);
    if d0 < -COLLISION_MIN_DISTANCE {
        // Already penetrating at step start.
        return Some((0.0, nor1));
    }
    if d1 > 0.0 {
        return None;
    }
    let mut t = if d0 - d1 > 0.0 { d0 / (d0 - d1) } else { 0.5 };
    let mut nor = nor1;
    for _ in 0..16 {
        let p = madd(co0, sub(co1, co0), t);
        let (d, n) = distance_fn(p);
        nor = n;
        if d.abs() < COLLISION_ZERO {
            break;
        }
        // Numerical derivative along the path.
        let eps = 0.00008;
        let p2 = madd(co0, sub(co1, co0), (t + eps).min(1.0));
        let (d2, _) = distance_fn(p2);
        let deriv = (d2 - d) / eps;
        if deriv.abs() < 1e-9 {
            break;
        }
        t = (t - d / deriv).clamp(0.0, 1.0);
    }
    Some((t, nor))
}

#[derive(Clone, Copy, Debug)]
pub struct CollisionHit {
    /// Fraction of the step at contact.
    pub time: f32,
    pub normal: Vec3,
    pub element_index: usize,
    pub point_velocity: Vec3,
}

/// Earliest sphere-vs-triangles contact along the step, checking face,
/// edges and verts.
pub fn collision_detect(
    co0: Vec3,
    co1: Vec3,
    radius: f32,
    elements: &[CollisionElement],
) -> Option<CollisionHit> {
    let radius = radius.max(COLLISION_MIN_RADIUS);
    let mut best: Option<CollisionHit> = None;
    for (index, element) in elements.iter().enumerate() {
        let mut candidates: Vec<(f32, Vec3)> = Vec::new();
        if let Some(hit) = collision_newton_raphson(co0, co1, &|p| {
            nr_signed_distance_to_plane(p, radius, element)
        }) {
            // Only count plane contact when the contact point is in the tri.
            let p = madd(co0, sub(co1, co0), hit.0);
            let contact = sub(p, scale(hit.1, radius));
            if barycentric(contact, element.tri).iter().all(|&b| b >= -0.001) {
                candidates.push(hit);
            }
        }
        for i in 0..3 {
            let (a, b) = (element.tri[i], element.tri[(i + 1) % 3]);
            if let Some(hit) =
                collision_newton_raphson(co0, co1, &|p| nr_distance_to_edge(p, radius, a, b))
            {
                candidates.push(hit);
            }
            if let Some(hit) =
                collision_newton_raphson(co0, co1, &|p| nr_distance_to_vert(p, radius, a))
            {
                candidates.push(hit);
            }
        }
        for (time, normal) in candidates {
            if best.map(|b| time < b.time).unwrap_or(true) {
                let p = madd(co0, sub(co1, co0), time);
                let contact = sub(p, scale(normal, radius));
                best = Some(CollisionHit {
                    time,
                    normal,
                    element_index: index,
                    point_velocity: element.point_velocity(barycentric(contact, element.tri)),
                });
            }
        }
    }
    best
}

/// Reflect/slide response: move to contact, remove or reflect the normal
/// velocity component relative to the surface, apply friction/damping.
pub fn collision_response(
    pa: &mut ParticleData,
    hit: &CollisionHit,
    damping: f32,
    friction: f32,
) {
    let co0 = pa.prev_state.co;
    let co1 = pa.state.co;
    let contact_co = madd(co0, sub(co1, co0), hit.time);
    let rel_vel = sub(pa.state.vel, hit.point_velocity);
    let vn = dot(rel_vel, hit.normal);
    let mut new_rel = rel_vel;
    if vn < 0.0 {
        // Damping 1 = full bounce, 0 = slide.
        new_rel = madd(rel_vel, hit.normal, -(1.0 + damping) * vn);
        // Friction acts on the tangential component.
        let tangent = sub(new_rel, scale(hit.normal, dot(new_rel, hit.normal)));
        new_rel = sub(new_rel, scale(tangent, friction.clamp(0.0, 1.0)));
    }
    pa.state.vel = add(new_rel, hit.point_velocity);
    // Remaining step travel with the new velocity is approximated by
    // placing the particle at contact plus a small normal offset.
    pa.state.co = madd(contact_co, hit.normal, COLLISION_MIN_DISTANCE);
}

pub fn collision_check(
    pa: &mut ParticleData,
    radius: f32,
    elements: &[CollisionElement],
    damping: f32,
    friction: f32,
    die_on_collision: bool,
) -> bool {
    match collision_detect(pa.prev_state.co, pa.state.co, radius, elements) {
        Some(hit) => {
            if die_on_collision {
                pa.alive = PARS_DEAD;
            } else {
                collision_response(pa, &hit, damping, friction);
            }
            true
        }
        None => false,
    }
}

/* ------------------------------------------------------------------ */
/* Adaptive timestep                                                   */

pub fn update_courant_num(
    courant_num: &mut f32,
    pa: &ParticleData,
    dtime: f32,
    sphdata: &SphData,
) {
    let relative_vel = sub(pa.prev_state.vel, sphdata.flow);
    let num = len(relative_vel) * dtime / sphdata.element_size;
    if *courant_num < num {
        *courant_num = num;
    }
}

pub fn get_base_time_step(part: &ParticleSettings) -> f32 {
    1.0 / (part.subframes + 1) as f32
}

pub fn update_timestep(psys: &mut ParticleSystem, courant_num: f32) {
    let mut dt_target = if courant_num == 0.0 {
        1.0
    } else {
        psys.dt_frac * (psys.part.courant_target / courant_num)
    };
    dt_target = dt_target.clamp(MIN_TIMESTEP, get_base_time_step(&psys.part).max(MIN_TIMESTEP));
    if dt_target > psys.dt_frac {
        // Increase slowly.
        psys.dt_frac += (dt_target - psys.dt_frac) * TIMESTEP_EXPANSION_FACTOR;
    } else {
        psys.dt_frac = dt_target;
    }
}

pub fn sync_timestep(psys: &ParticleSystem, t_frac: f32) -> f32 {
    if t_frac == 1.0 {
        return psys.dt_frac;
    }
    if t_frac + psys.dt_frac * TIMESTEP_EXPANSION_TOLERANCE >= 1.0 {
        return 1.0 - t_frac;
    }
    psys.dt_frac
}

/* ------------------------------------------------------------------ */
/* Cached / fluid step helpers                                         */

pub fn cached_step_particle(
    psys: &ParticleSystem,
    index: usize,
    pa: &mut ParticleData,
    ptex: &ParticleTexture,
    cfra: f32,
    disp: f32,
) {
    pa.size = psys.part.size * ptex.size;
    if psys.part.randsize > 0.0 {
        pa.size *= 1.0 - psys.part.randsize * psys_frand(psys, index as u32 + 1);
    }
    pa.alive = if pa.time > cfra {
        PARS_UNBORN
    } else if pa.dietime <= cfra {
        PARS_DEAD
    } else {
        PARS_ALIVE
    };
    if psys_frand(psys, index as u32) > disp {
        pa.flag |= PARS_NO_DISP;
    } else {
        pa.flag &= !PARS_NO_DISP;
    }
}

pub fn particles_has_flip(parttype: i16) -> bool {
    parttype == PART_FLUID_FLIP
}
pub fn particles_has_tracer(parttype: i16) -> bool {
    parttype == PART_FLUID_TRACER
}
pub fn particles_has_spray(parttype: i16) -> bool {
    matches!(
        parttype,
        PART_FLUID_SPRAY | PART_FLUID_SPRAYFOAM | PART_FLUID_SPRAYFOAMBUBBLE
    )
}
pub fn particles_has_bubble(parttype: i16) -> bool {
    matches!(
        parttype,
        PART_FLUID_BUBBLE | PART_FLUID_FOAMBUBBLE | PART_FLUID_SPRAYFOAMBUBBLE
    )
}
pub fn particles_has_foam(parttype: i16) -> bool {
    matches!(
        parttype,
        PART_FLUID_FOAM | PART_FLUID_SPRAYFOAM | PART_FLUID_SPRAYFOAMBUBBLE
    )
}

pub fn hair_needs_recalc(psys: &ParticleSystem) -> bool {
    psys.flag & PSYS_EDITED == 0
        && (!psys.has_edit || !psys.edit_edited)
        && (psys.flag & PSYS_HAIR_DONE == 0
            || psys.recalc != 0
            || (psys.part.flag & PART_HAIR_REGROW != 0 && !psys.has_edit))
}

pub fn psys_changed_type(psys: &mut ParticleSystem) {
    if psys.part.phystype != PART_PHYS_KEYED {
        psys.flag &= !PSYS_KEYED;
    }
    if psys.part.part_type == PART_HAIR {
        if !matches!(
            psys.part.ren_as,
            PART_DRAW_NOT | PART_DRAW_PATH | PART_DRAW_OB | PART_DRAW_GR
        ) {
            psys.part.ren_as = PART_DRAW_PATH;
        }
        if psys.part.distr == PART_DISTR_GRID {
            psys.part.distr = PART_DISTR_JIT;
        }
        if !matches!(psys.part.draw_as, PART_DRAW_NOT | PART_DRAW_REND | PART_DRAW_PATH) {
            psys.part.draw_as = PART_DRAW_REND;
        }
        psys.part.path_start = psys.part.path_start.clamp(0.0, 100.0);
        psys.part.path_end = psys.part.path_end.clamp(0.0, 100.0);
    } else {
        let max_path = 100.0f32.max(psys.part.end + psys.part.lifetime);
        psys.part.path_start = psys.part.path_start.clamp(0.0, max_path);
        psys.part.path_end = psys.part.path_end.clamp(0.0, max_path);
    }
    psys_reset(psys, PSYS_RESET_ALL);
}

pub fn psys_check_boid_data(psys: &mut ParticleSystem) {
    if psys.particles.is_empty() {
        return;
    }
    if psys.part.phystype == PART_PHYS_BOIDS {
        for pa in &mut psys.particles {
            if pa.boid.is_none() {
                pa.boid = Some(Box::default());
            }
        }
    } else {
        for pa in &mut psys.particles {
            pa.boid = None;
        }
    }
}

pub fn psys_prepare_physics(psys: &mut ParticleSystem) {
    if !matches!(psys.part.phystype, PART_PHYS_NO | PART_PHYS_KEYED) {
        for pa in &mut psys.particles {
            pa.keys.clear();
        }
        psys.flag &= !PSYS_KEYED;
    }
    psys_check_boid_data(psys);
}

pub fn particlesystem_reset_all(systems: &mut [ParticleSystem]) {
    for psys in systems {
        psys_reset(psys, PSYS_RESET_ALL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn system_with_particles(n: usize) -> ParticleSystem {
        let mut psys = ParticleSystem::default();
        psys.part.totpart = n as i32;
        realloc_particles(&mut psys, n as i32);
        psys
    }

    #[test]
    fn display_percentage_and_totals() {
        let mut psys = system_with_particles(10);
        psys.part.disp = 50;
        assert_eq!(psys_get_current_display_percentage(&psys, false), 0.5);
        psys.pointcache_flag |= PTCACHE_BAKING;
        assert_eq!(psys_get_current_display_percentage(&psys, false), 1.0);
        psys.part.distr = PART_DISTR_GRID;
        psys.part.from = PART_FROM_VOLUME;
        psys.part.grid_res = 3;
        psys.totunexist = 2;
        assert_eq!(tot_particles(&psys, None), 25);
    }

    #[test]
    fn tasks_partition() {
        let tasks = psys_tasks_create(4, 0, 100);
        assert_eq!(tasks.first().unwrap().0, 0);
        assert_eq!(tasks.last().unwrap().1, 100);
        let covered: i32 = tasks.iter().map(|(a, b)| b - a).sum();
        assert_eq!(covered, 100);
        assert!(psys_tasks_create(4, 5, 5).is_empty());
    }

    #[test]
    fn euler_and_midpoint_integration() {
        let mut part = ParticleSettings::default();
        part.integrator = PART_INT_EULER;
        let mut pa = ParticleData::default();
        pa.state.vel = [1.0, 0.0, 0.0];
        let mut no_force = |_: &ParticleKey| ([0.0; 3], [0.0; 3]);
        integrate_particle(&part, &mut pa, 0.5, Some([0.0, 0.0, -10.0]), &mut no_force);
        assert_eq!(pa.state.co, [0.5, 0.0, 0.0]);
        assert_eq!(pa.state.vel, [1.0, 0.0, -5.0]);

        // RK4 with constant acceleration is exact.
        part.integrator = PART_INT_RK4;
        let mut pa = ParticleData::default();
        integrate_particle(&part, &mut pa, 1.0, Some([0.0, 0.0, -10.0]), &mut no_force);
        assert!((pa.state.co[2] + 5.0).abs() < 1e-5);
        assert!((pa.state.vel[2] + 10.0).abs() < 1e-5);
    }

    #[test]
    fn birth_coords_normal_velocity() {
        let mut psys = system_with_particles(4);
        psys.part.normfac = 2.0;
        psys.part.rotmode = 0;
        psys.part.avemode = 0;
        let sample = BirthSample {
            loc: [1.0, 2.0, 3.0],
            nor: [0.0, 0.0, 1.0],
            utan: [1.0, 0.0, 0.0],
            vtan: [0.0, 1.0, 0.0],
            object_basis: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            object_location: [0.0; 3],
            object_rotation: [1.0, 0.0, 0.0, 0.0],
        };
        let state = psys_get_birth_coords(
            &psys,
            &psys.particles[0].clone(),
            0,
            &sample,
            &ParticleTexture::default(),
            0.0,
        );
        assert_eq!(state.co, [1.0, 2.0, 3.0]);
        assert_eq!(state.vel, [0.0, 0.0, 2.0]);
    }

    #[test]
    fn sph_density_and_springs() {
        let mut psys = system_with_particles(3);
        for (i, pa) in psys.particles.iter_mut().enumerate() {
            pa.alive = PARS_ALIVE;
            pa.prev_state.co = [i as f32 * 0.1, 0.0, 0.0];
            pa.state.co = pa.prev_state.co;
        }
        let sphdata = SphData::new(SPH_SOLVER_DDR);
        let (density, near, neighbors) =
            sph_density(&psys, 1, psys.particles[1].prev_state.co, &sphdata);
        assert_eq!(neighbors.len(), 2);
        assert!(density > 0.0 && near > 0.0);

        psys.part.fluid.flag |= SPH_VISCOELASTIC_SPRINGS;
        psys.part.fluid.spring_k = 1.0;
        sph_spring_add(
            &mut psys,
            ParticleSpring {
                particle_index: [0, 1],
                rest_length: 10.0,
                delete_flag: 0,
            },
        );
        sph_springs_modify(&mut psys, 0.04);
        // Rest length beyond 4*size is deleted.
        assert!(psys.fluid_springs.is_empty());
    }

    #[test]
    fn collision_with_plane_triangle() {
        let element = CollisionElement {
            tri: [[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [0.0, 1.0, 0.0]],
            vel: [[0.0; 3]; 3],
            nor: [0.0, 0.0, 1.0],
        };
        let mut pa = ParticleData::default();
        pa.prev_state.co = [0.0, 0.0, 1.0];
        pa.state.co = [0.0, 0.0, -1.0];
        pa.state.vel = [0.0, 0.0, -2.0];
        let hit = collision_check(&mut pa, 0.1, &[element], 0.0, 0.0, false);
        assert!(hit);
        assert!(pa.state.co[2] >= 0.0);
        assert!(pa.state.vel[2] >= 0.0);
    }

    #[test]
    fn timestep_adaptation() {
        let mut psys = system_with_particles(1);
        psys.dt_frac = 1.0;
        psys.part.courant_target = 0.1;
        update_timestep(&mut psys, 10.0);
        assert!(psys.dt_frac < 1.0);
        assert!(psys.dt_frac >= MIN_TIMESTEP);
        assert_eq!(sync_timestep(&psys, 1.0), psys.dt_frac);
    }

    #[test]
    fn reset_and_unexisting() {
        let mut psys = system_with_particles(5);
        psys.particles[1].flag |= PARS_UNEXIST;
        psys.particles[3].flag |= PARS_UNEXIST;
        free_unexisting_particles(&mut psys);
        assert_eq!(psys.particles.len(), 3);
        psys_reset(&mut psys, PSYS_RESET_CACHE_MISS);
        assert!(psys.particles.iter().all(|pa| pa.flag & PARS_NO_DISP != 0));
    }
}
