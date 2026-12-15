//! Rust mirror of upstream `boids.cc` (commit 7d892b4e): boid particle
//! brain (rules) and body (integration, landing/climbing/falling modes).
//!
//! Self-contained model: particles, effectors, colliders and target systems
//! are plain data. Omitted (named): KD-tree acceleration (neighbour search
//! is a linear scan with identical ordering), BVH ray-casting against
//! deflector meshes (collision/ground hits are supplied as data), and the
//! effector force-field evaluation itself (per-effector data is supplied).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/boids.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1803;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: KD-tree/BVH/effector evaluation replaced by supplied data + linear scan";

pub type Vec3 = [f32; 3];
pub type Quat = [f32; 4];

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
fn len_squared(a: Vec3) -> f32 {
    dot(a, a)
}
fn len(a: Vec3) -> f32 {
    len_squared(a).sqrt()
}
fn normalize(a: Vec3) -> (Vec3, f32) {
    let length = len(a);
    if length > 0.0 {
        (scale(a, 1.0 / length), length)
    } else {
        ([0.0; 3], 0.0)
    }
}
fn project(a: Vec3, onto: Vec3) -> Vec3 {
    let denom = len_squared(onto);
    if denom == 0.0 {
        [0.0; 3]
    } else {
        scale(onto, dot(a, onto) / denom)
    }
}
fn safe_sqrt(x: f32) -> f32 {
    if x > 0.0 {
        x.sqrt()
    } else {
        0.0
    }
}
fn safe_acos(x: f32) -> f32 {
    x.clamp(-1.0, 1.0).acos()
}
/// Rotate `v` around `axis` by `angle` (axis need not be normalised;
/// a zero axis leaves `v` unchanged, as upstream quaternion code does).
fn rotate_axis_angle(v: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let (axis, axis_len) = normalize(axis);
    if axis_len == 0.0 {
        return v;
    }
    let (sin, cos) = angle.sin_cos();
    add(
        add(scale(v, cos), scale(cross(axis, v), sin)),
        scale(axis, dot(axis, v) * (1.0 - cos)),
    )
}
/// Rotate by quaternion `[w, x, y, z]`.
fn rotate_quat(q: Quat, v: Vec3) -> Vec3 {
    let u = [q[1], q[2], q[3]];
    add(
        add(scale(v, q[0] * q[0] - dot(u, u)), scale(cross(u, v), 2.0 * q[0])),
        scale(u, 2.0 * dot(u, v)),
    )
}
/// Rotation matrix (columns are the basis vectors) to quaternion.
fn mat3_to_quat(mat: [Vec3; 3]) -> Quat {
    let (m00, m10, m20) = (mat[0][0], mat[0][1], mat[0][2]);
    let (m01, m11, m21) = (mat[1][0], mat[1][1], mat[1][2]);
    let (m02, m12, m22) = (mat[2][0], mat[2][1], mat[2][2]);
    let trace = m00 + m11 + m22;
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [0.25 * s, (m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s]
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        [(m21 - m12) / s, 0.25 * s, (m01 + m10) / s, (m02 + m20) / s]
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        [(m02 - m20) / s, (m01 + m10) / s, 0.25 * s, (m12 + m21) / s]
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        [(m10 - m01) / s, (m02 + m20) / s, (m12 + m21) / s, 0.25 * s]
    };
    let length = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if length > 0.0 {
        [q[0] / length, q[1] / length, q[2] / length, q[3] / length]
    } else {
        [1.0, 0.0, 0.0, 0.0]
    }
}

/// Deterministic RNG stand-in (`BLI_rng_get_float`).
#[derive(Clone, Debug)]
pub struct Rng {
    state: u32,
}

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self {
            state: seed | 1,
        }
    }
    pub fn next_float(&mut self) -> f32 {
        // xorshift32.
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.state = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
}

/* ------------------------------------------------------------------ */
/* DNA-shaped types.                                                   */

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BoidMode {
    #[default]
    InAir,
    OnLand,
    Climbing,
    Falling,
    Liftoff,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BoidRuleType {
    #[default]
    None = 0,
    Goal = 1,
    Avoid = 2,
    AvoidCollision = 3,
    Separate = 4,
    Flock = 5,
    FollowLeader = 6,
    AverageSpeed = 7,
    Fight = 8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BoidRulesetType {
    #[default]
    Fuzzy,
    Random,
    Average,
}

pub mod flag {
    pub const RULE_IN_AIR: i32 = 1 << 0;
    pub const RULE_ON_LAND: i32 = 1 << 1;
    pub const STATE_CURRENT: i32 = 1 << 0;
    pub const ALLOW_FLIGHT: i32 = 1 << 0;
    pub const ALLOW_LAND: i32 = 1 << 1;
    pub const ALLOW_CLIMB: i32 = 1 << 2;
    pub const GOAL_AVOID_PREDICT: i32 = 1 << 0;
    pub const ACOLL_WITH_DEFLECTORS: i32 = 1 << 0;
    pub const ACOLL_WITH_BOIDS: i32 = 1 << 1;
    pub const LEADER_IN_LINE: i32 = 1 << 0;
}

/// `BoidRule` with the per-type extension fields flattened in.
#[derive(Clone, Debug, PartialEq)]
pub struct BoidRule {
    pub name: String,
    pub rule_type: BoidRuleType,
    pub flag: i32,
    // Goal/avoid.
    pub ob: Option<usize>,
    pub fear_factor: f32,
    pub options: i32,
    // Avoid collision.
    pub look_ahead: f32,
    // Follow leader.
    pub loc: Vec3,
    pub oloc: Vec3,
    pub cfra: f32,
    pub distance: f32,
    pub queue_size: i32,
    // Average speed.
    pub speed: f32,
    pub wander: f32,
    pub level: f32,
    // Fight.
    pub flee_distance: f32,
}

impl Default for BoidRule {
    fn default() -> Self {
        Self {
            name: String::new(),
            rule_type: BoidRuleType::None,
            flag: 0,
            ob: None,
            fear_factor: 0.0,
            options: 0,
            look_ahead: 0.0,
            loc: [0.0; 3],
            oloc: [0.0; 3],
            cfra: 0.0,
            distance: 0.0,
            queue_size: 0,
            speed: 0.0,
            wander: 0.0,
            level: 0.0,
            flee_distance: 0.0,
        }
    }
}

/// `BoidState`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoidState {
    pub name: String,
    pub id: i32,
    pub flag: i32,
    pub ruleset_type: BoidRulesetType,
    pub rule_fuzziness: f32,
    pub volume: f32,
    pub channels: i32,
    pub rules: Vec<BoidRule>,
    pub conditions: Vec<String>,
    pub actions: Vec<String>,
}

/// `BoidSettings`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoidSettings {
    pub options: i32,
    pub landing_smoothness: f32,
    pub height: f32,
    pub banking: f32,
    pub pitch: f32,
    pub health: f32,
    pub aggression: f32,
    pub strength: f32,
    pub accuracy: f32,
    pub range: f32,
    pub air_max_speed: f32,
    pub air_max_acc: f32,
    pub air_max_ave: f32,
    pub air_min_speed: f32,
    pub air_personal_space: f32,
    pub land_max_speed: f32,
    pub land_max_acc: f32,
    pub land_max_ave: f32,
    pub land_personal_space: f32,
    pub land_jump_speed: f32,
    pub land_stick_force: f32,
    pub states: Vec<BoidState>,
    pub last_state_id: i32,
}

/// One particle with its boid data (`ParticleData` + `BoidParticle`).
#[derive(Clone, Debug, PartialEq)]
pub struct Particle {
    pub co: Vec3,
    pub vel: Vec3,
    /// Average direction (`state.ave`).
    pub ave: Vec3,
    pub rot: Quat,
    pub prev_co: Vec3,
    pub prev_vel: Vec3,
    pub prev_ave: Vec3,
    pub prev_rot: Quat,
    pub size: f32,
    pub health: f32,
    pub mode: BoidMode,
    pub state_id: i32,
    pub ground: Option<usize>,
    pub gravity: Vec3,
    pub wander: Vec3,
    pub acc: Vec3,
    pub alive: bool,
    pub dietime: f32,
}

impl Default for Particle {
    fn default() -> Self {
        Self {
            co: [0.0; 3],
            vel: [0.0; 3],
            ave: [1.0, 0.0, 0.0],
            rot: [1.0, 0.0, 0.0, 0.0],
            prev_co: [0.0; 3],
            prev_vel: [0.0; 3],
            prev_ave: [1.0, 0.0, 0.0],
            prev_rot: [1.0, 0.0, 0.0, 0.0],
            size: 1.0,
            health: 1.0,
            mode: BoidMode::InAir,
            state_id: 0,
            ground: None,
            gravity: [0.0, 0.0, -1.0],
            wander: [0.0; 3],
            acc: [0.0; 3],
            alive: true,
            dietime: 0.0,
        }
    }
}

/// Per-effector data (`EffectorData` + force-field settings), supplied by
/// the caller in place of `get_effector_data`/`effector_falloff`.
#[derive(Clone, Debug, PartialEq)]
pub struct Effector {
    pub ob: usize,
    pub loc: Vec3,
    pub nor: Vec3,
    pub vel: Vec3,
    pub distance: f32,
    pub vec_to_point: Vec3,
    /// `PartDeflect::f_strength` (sign encodes goal vs predator).
    pub strength: f32,
    pub falloff: f32,
    pub is_boid_forcefield: bool,
    pub is_surface: bool,
}

/// A deflector collision hit, supplied in place of BVH ray-casting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CollisionHit {
    pub ob: usize,
    pub normal: Vec3,
    /// Fraction along the look-ahead ray, 0..1.
    pub t: f32,
}

/// Another particle system targeted by this one (`ParticleTarget`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TargetSystem {
    pub particles: Vec<Particle>,
    pub is_enemy: bool,
    /// Target system's boid settings, when it has any.
    pub strength: Option<f32>,
}

/// Simulation inputs shared by brain and body (`BoidBrainData` + sim data).
#[derive(Clone, Debug)]
pub struct BoidBrainData {
    pub wanted_co: Vec3,
    pub wanted_speed: f32,
    pub goal_ob: Option<usize>,
    pub goal_co: Vec3,
    pub goal_nor: Vec3,
    pub goal_priority: f32,
    pub timestep: f32,
    pub dfra: f32,
    pub cfra: f32,
    pub gravity: Vec3,
    pub uses_gravity: bool,
    pub effectors: Vec<Effector>,
    pub collision_hit: Option<CollisionHit>,
    pub rng: Rng,
}

impl Default for BoidBrainData {
    fn default() -> Self {
        Self {
            wanted_co: [0.0; 3],
            wanted_speed: 0.0,
            goal_ob: None,
            goal_co: [0.0; 3],
            goal_nor: [0.0, 0.0, 1.0],
            goal_priority: 0.0,
            timestep: 1.0,
            dfra: 1.0,
            cfra: 0.0,
            gravity: [0.0, 0.0, -9.81],
            uses_gravity: true,
            effectors: Vec::new(),
            collision_hit: None,
            rng: Rng::new(1),
        }
    }
}

/// `BoidValues`: per-particle limits derived from settings and health.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoidValues {
    pub max_speed: f32,
    pub max_acc: f32,
    pub max_ave: f32,
    pub min_speed: f32,
    pub personal_space: f32,
    pub jump_speed: f32,
}

/* ------------------------------------------------------------------ */
/* Neighbour search with normal bias.                                  */

/// Squared distance, inflated tenfold for points behind the search normal
/// (avoid head-on collisions).
pub fn len_squared_with_normal_bias(co_search: Vec3, co_test: Vec3, normal: Vec3) -> f32 {
    let d = sub(co_test, co_search);
    let mut dist = len_squared(d);
    if dot(d, normal) < 0.0 {
        dist *= 10.0;
    }
    dist
}

/// Neighbours within `radius` under the biased metric, sorted by biased
/// distance then index. Returns (index, biased distance squared).
pub fn find_in_radius_with_normal_bias(
    positions: &[Vec3],
    position: Vec3,
    radius: f32,
    normal: Vec3,
) -> Vec<(usize, f32)> {
    let radius_sq = radius * radius;
    let mut nearest: Vec<(usize, f32)> = positions
        .iter()
        .enumerate()
        .filter(|(_, pos)| len_squared(sub(**pos, position)) <= radius_sq)
        .map(|(index, pos)| (index, len_squared_with_normal_bias(position, *pos, normal)))
        .filter(|(_, dist_sq)| *dist_sq <= radius_sq)
        .collect();
    nearest.sort_by(|a, b| {
        a.1.partial_cmp(&b.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.0.cmp(&b.0))
    });
    nearest
}

/// Plain radius search, sorted by distance then index.
fn find_in_radius(positions: &[Vec3], position: Vec3, radius: f32) -> Vec<(usize, f32)> {
    let radius_sq = radius * radius;
    let mut nearest: Vec<(usize, f32)> = positions
        .iter()
        .enumerate()
        .map(|(index, pos)| (index, len_squared(sub(*pos, position))))
        .filter(|(_, dist_sq)| *dist_sq <= radius_sq)
        .collect();
    nearest.sort_by(|a, b| {
        a.1.partial_cmp(&b.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.0.cmp(&b.0))
    });
    nearest
}

/// Nearest `n` under the biased metric (`NearestNWithNormalBiasQuery`).
fn nearest_n_with_normal_bias(
    positions: &[Vec3],
    position: Vec3,
    normal: Vec3,
    n: usize,
) -> Vec<(usize, f32)> {
    let mut nearest: Vec<(usize, f32)> = positions
        .iter()
        .enumerate()
        .map(|(index, pos)| (index, len_squared_with_normal_bias(position, *pos, normal)))
        .collect();
    nearest.sort_by(|a, b| {
        a.1.partial_cmp(&b.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.0.cmp(&b.0))
    });
    nearest.truncate(n);
    nearest
}

fn positions_of(particles: &[Particle], prev: bool) -> Vec<Vec3> {
    particles
        .iter()
        .map(|p| if prev { p.prev_co } else { p.co })
        .collect()
}

/* ------------------------------------------------------------------ */
/* Rules. Each returns whether it set a wanted direction/speed.       */

fn rule_none() -> bool {
    false
}

fn rule_goal_avoid(
    rule: &BoidRule,
    settings: &BoidSettings,
    brain: &mut BoidBrainData,
    particle: &Particle,
) -> bool {
    let mul = if rule.rule_type == BoidRuleType::Avoid {
        1.0
    } else {
        -1.0
    };
    let val = set_boid_values(settings, particle);
    let mut priority = 0.0f32;
    let mut len_to_goal = 0.0f32;
    let mut chosen: Option<Effector> = None;

    for effector in &brain.effectors {
        if let Some(rule_ob) = rule.ob {
            if rule.rule_type != BoidRuleType::Goal || Some(rule_ob) != particle.ground {
                if rule_ob == effector.ob {
                    priority = if effector.is_boid_forcefield {
                        mul * effector.strength * effector.falloff
                    } else {
                        1.0
                    };
                    chosen = Some(effector.clone());
                    break;
                }
            }
        } else if rule.rule_type == BoidRuleType::Goal
            && Some(effector.ob) == particle.ground
        {
            // Skip the object we are standing on.
        } else if effector.is_boid_forcefield && mul * effector.strength > 0.0 {
            let temp = mul * effector.strength * effector.falloff;
            if temp == 0.0 {
                // Do nothing.
            } else if temp > priority {
                priority = temp;
                chosen = Some(effector.clone());
                len_to_goal = effector.distance;
            } else if temp == priority {
                if let Some(current) = &chosen {
                    if current.distance < len_to_goal {
                        chosen = Some(effector.clone());
                        len_to_goal = effector.distance;
                    }
                }
            }
        }
    }

    // No effector data for the rule object: fake it from the object itself
    // (the caller supplies it in `effectors`); without it there is no goal.
    let Some(mut eff) = chosen else {
        return false;
    };
    if rule.ob.is_some() && priority == 0.0 {
        priority = 1.0;
    }

    let threshold = if rule.rule_type == BoidRuleType::Avoid {
        rule.fear_factor
    } else {
        0.0
    };
    if priority <= threshold {
        return false;
    }

    let surface = if eff.is_surface { 1.0 } else { 0.0 };
    if rule.options & flag::GOAL_AVOID_PREDICT != 0 && val.max_speed * brain.timestep != 0.0 {
        // Estimate the future location of the target.
        let predicted_vel = scale(eff.vel, eff.distance / (val.max_speed * brain.timestep));
        eff.loc = add(eff.loc, predicted_vel);
        eff.vec_to_point = sub(particle.prev_co, eff.loc);
        eff.distance = len(eff.vec_to_point);
    }

    if rule.rule_type == BoidRuleType::Goal
        && settings.options & flag::ALLOW_CLIMB != 0
        && surface != 0.0
    {
        if brain.goal_ob.is_none() || brain.goal_priority < priority {
            brain.goal_ob = Some(eff.ob);
            brain.goal_co = eff.loc;
            brain.goal_nor = eff.nor;
            brain.goal_priority = priority;
        }
    } else if rule.rule_type == BoidRuleType::Avoid
        && particle.mode == BoidMode::Climbing
        && priority > 2.0 * rule.fear_factor
    {
        // Detach from the surface and fly away from danger.
        eff.vec_to_point = scale(particle.gravity, -1.0);
    }

    brain.wanted_co = scale(eff.vec_to_point, mul);
    brain.wanted_speed = val.max_speed * priority;

    if rule.rule_type == BoidRuleType::Goal && settings.landing_smoothness > 0.0 {
        let mut len2 = 2.0 * len(particle.prev_vel);
        let surface_dist = surface * particle.size * settings.height;
        if len2 > 0.0 && eff.distance - surface_dist < len2 {
            len2 = (eff.distance - surface_dist) / len2;
            brain.wanted_speed *= len2.powf(settings.landing_smoothness);
        }
    }
    true
}

fn rule_avoid_collision(
    rule: &BoidRule,
    settings: &BoidSettings,
    brain: &mut BoidBrainData,
    particles: &[Particle],
    targets: &[TargetSystem],
    index: usize,
) -> bool {
    let particle = &particles[index];
    let val = set_boid_values(settings, particle);
    let mut ret = false;
    let mut t_min = 2.0f32;

    // Deflector objects first (hit supplied by the caller).
    if rule.options & flag::ACOLL_WITH_DEFLECTORS != 0 {
        if let Some(hit) = brain.collision_hit {
            if Some(hit.ob) != particle.ground {
                let t = hit.t;
                if dot(hit.normal, particle.prev_ave) < -0.99 {
                    // Head-on: pick a random-ish escape direction.
                    brain.wanted_co = [
                        brain.rng.next_float(),
                        brain.rng.next_float(),
                        brain.rng.next_float(),
                    ];
                } else {
                    brain.wanted_co = hit.normal;
                }
                brain.wanted_co = scale(
                    brain.wanted_co,
                    (1.0 - t) * val.personal_space * particle.size,
                );
                brain.wanted_speed = (t.sqrt() * len(particle.prev_vel)).max(val.min_speed);
                return true;
            }
        }
    }

    // Closest-approach test against one other boid.
    let mut check_pair = |brain: &mut BoidBrainData, other_co: Vec3, other_vel: Vec3| {
        let loc = sub(particle.prev_co, other_co);
        let vec = sub(particle.prev_vel, other_vel);
        let inp = dot(vec, vec);
        if inp == 0.0 {
            return;
        }
        let t = -dot(loc, vec) / inp;
        if t > 0.0 && t < t_min {
            let co1 = madd(particle.prev_co, particle.prev_vel, t);
            let co2 = madd(other_co, other_vel, t);
            let (dir, dist) = normalize(sub(co2, co1));
            if dist < 2.0 * val.personal_space * particle.size {
                t_min = t;
                let vec = scale(dir, len(particle.prev_vel) * (2.0 - t) / 2.0);
                brain.wanted_co = sub(particle.prev_vel, vec);
                brain.wanted_speed = len(brain.wanted_co);
                ret = true;
            }
        }
    };

    if rule.options & flag::ACOLL_WITH_BOIDS != 0 {
        let positions = positions_of(particles, true);
        let neighbors = find_in_radius_with_normal_bias(
            &positions,
            particle.prev_co,
            rule.look_ahead * len(particle.prev_vel),
            particle.prev_ave,
        );
        if neighbors.len() > 1 {
            for &(other_index, _) in &neighbors[1..] {
                let other = &particles[other_index];
                check_pair(brain, other.prev_co, other.prev_vel);
            }
        }
    }

    for target in targets {
        let positions = positions_of(&target.particles, true);
        let neighbors = find_in_radius_with_normal_bias(
            &positions,
            particle.prev_co,
            rule.look_ahead * len(particle.prev_vel),
            particle.prev_ave,
        );
        for &(other_index, _) in &neighbors {
            let other = &target.particles[other_index];
            check_pair(brain, other.prev_co, other.prev_vel);
        }
    }
    ret
}

fn rule_separate(
    settings: &BoidSettings,
    brain: &mut BoidBrainData,
    particles: &[Particle],
    targets: &[TargetSystem],
    index: usize,
) -> bool {
    let particle = &particles[index];
    let val = set_boid_values(settings, particle);
    let radius = 2.0 * val.personal_space * particle.size;
    let mut closest = radius + 1.0;
    let mut ret = false;

    let positions = positions_of(particles, true);
    let neighbors = find_in_radius(&positions, particle.prev_co, radius);
    if neighbors.len() > 1 && neighbors[1].1 != 0.0 {
        let dist = neighbors[1].1.sqrt();
        let other = &particles[neighbors[1].0];
        let vec = scale(sub(particle.prev_co, other.co), (radius - dist) / dist);
        brain.wanted_co = add(brain.wanted_co, vec);
        brain.wanted_speed = val.max_speed;
        closest = dist;
        ret = true;
    }

    for target in targets {
        let positions = positions_of(&target.particles, true);
        let neighbors = find_in_radius(&positions, particle.prev_co, radius);
        if let Some(&(other_index, dist_sq)) = neighbors.first() {
            let dist = dist_sq.sqrt();
            if dist != 0.0 && dist < closest {
                let vec = scale(
                    sub(particle.prev_co, positions[other_index]),
                    (radius - dist) / dist,
                );
                brain.wanted_co = add(brain.wanted_co, vec);
                brain.wanted_speed = val.max_speed;
                closest = dist;
                ret = true;
            }
        }
    }
    ret
}

fn rule_flock(
    brain: &mut BoidBrainData,
    particles: &[Particle],
    index: usize,
) -> bool {
    let particle = &particles[index];
    let positions = positions_of(particles, false);
    let neighbors =
        nearest_n_with_normal_bias(&positions, particle.co, particle.prev_ave, 11);
    if neighbors.len() <= 1 {
        return false;
    }
    let mut loc = [0.0; 3];
    let mut vec = [0.0; 3];
    for &(other_index, _) in &neighbors[1..] {
        loc = add(loc, particles[other_index].prev_co);
        vec = add(vec, particles[other_index].prev_vel);
    }
    let inv = 1.0 / (neighbors.len() as f32 - 1.0);
    loc = sub(scale(loc, inv), particle.prev_co);
    vec = sub(scale(vec, inv), particle.prev_vel);
    brain.wanted_co = add(brain.wanted_co, add(vec, loc));
    brain.wanted_speed = len(brain.wanted_co);
    true
}

fn rule_follow_leader(
    rule: &BoidRule,
    settings: &BoidSettings,
    brain: &mut BoidBrainData,
    particles: &[Particle],
    index: usize,
) -> bool {
    let particle = &particles[index];
    let val = set_boid_values(settings, particle);
    let queue = if rule.queue_size <= 1 {
        particles.len() as i32
    } else {
        rule.queue_size
    };
    if queue <= 0 {
        return false;
    }
    let personal = 2.0 * val.personal_space * particle.size;

    // Returns Some(true) when blocking a leader and an escape was set.
    let blocking = |brain: &mut BoidBrainData,
                    leader_vel: Vec3,
                    leader_co: Vec3,
                    t_limit: f32,
                    use_loc: bool|
     -> Option<f32> {
        let loc = sub(particle.prev_co, leader_co);
        let mul = dot(leader_vel, leader_vel);
        if mul < 0.01 {
            if len(loc) < personal {
                brain.wanted_co = loc;
                brain.wanted_speed = val.max_speed;
                return Some(0.0);
            }
            return None;
        }
        let t = dot(loc, leader_vel) / mul;
        if t > 0.0 && t < t_limit {
            let offset = sub(loc, scale(leader_vel, t));
            if len(offset) < personal {
                brain.wanted_co = if use_loc { loc } else { offset };
                brain.wanted_speed = val.max_speed * (3.0 - t) / 3.0;
                return Some(t);
            }
        }
        None
    };

    if rule.ob.is_some() {
        if brain.timestep == 0.0 {
            return false;
        }
        let leader_vel = scale(sub(rule.loc, rule.oloc), 1.0 / brain.timestep);
        if blocking(brain, leader_vel, rule.oloc, 3.0, false).is_some() {
            return true;
        }
        let (vec, mut loc) = if index > 0 && rule.options & flag::LEADER_IN_LINE != 0 {
            (
                particles[index - 1].prev_vel,
                particles[index - 1].prev_co,
            )
        } else {
            (leader_vel, rule.oloc)
        };
        loc = madd(loc, vec, -rule.distance);
        brain.wanted_co = sub(loc, particle.prev_co);
        brain.wanted_speed = len(brain.wanted_co);
        return true;
    }

    if index as i32 % queue != 0 {
        let mut t_min = 3.0f32;
        let mut ret = false;
        let mut leader_index = 0usize;
        while leader_index < particles.len() {
            let leader = &particles[leader_index];
            if let Some(t) = blocking(brain, leader.prev_vel, leader.prev_co, t_min, true) {
                if t == 0.0 {
                    return true;
                }
                t_min = t;
                ret = true;
            }
            leader_index += queue as usize;
        }
        if ret {
            return true;
        }
        let (vec, mut loc) = if rule.options & flag::LEADER_IN_LINE != 0 {
            (
                particles[index - 1].prev_vel,
                particles[index - 1].prev_co,
            )
        } else {
            let leader = &particles[index - index % queue as usize];
            (leader.prev_vel, leader.prev_co)
        };
        loc = madd(loc, vec, -rule.distance);
        brain.wanted_co = sub(loc, particle.prev_co);
        brain.wanted_speed = len(brain.wanted_co);
        return true;
    }
    false
}

fn rule_average_speed(
    rule: &BoidRule,
    settings: &BoidSettings,
    brain: &mut BoidBrainData,
    particles: &mut [Particle],
    index: usize,
) -> bool {
    let val = set_boid_values(settings, &particles[index]);
    if rule.wander > 0.0 {
        for component in 0..3 {
            particles[index].wander[component] +=
                rule.wander * (-1.0 + 2.0 * brain.rng.next_float());
        }
        let (wander, _) = normalize(particles[index].wander);
        particles[index].wander = wander;
        let vec = rotate_quat(particles[index].prev_rot, wander);
        brain.wanted_co = add(scale(particles[index].prev_ave, 1.1), vec);
    } else {
        brain.wanted_co = particles[index].prev_ave;
        if brain.wanted_co[0] == 0.0 && brain.wanted_co[1] == 0.0 {
            // May happen at birth.
            brain.wanted_co = [
                2.0 * (0.5 - brain.rng.next_float()),
                2.0 * (0.5 - brain.rng.next_float()),
                2.0 * (0.5 - brain.rng.next_float()),
            ];
        }
    }
    if rule.level > 0.0 && brain.uses_gravity {
        let vec = scale(project(brain.wanted_co, brain.gravity), rule.level);
        brain.wanted_co = sub(brain.wanted_co, vec);
    }
    brain.wanted_speed = rule.speed * val.max_speed;
    true
}

fn rule_fight(
    rule: &BoidRule,
    settings: &BoidSettings,
    brain: &mut BoidBrainData,
    particles: &[Particle],
    targets: &mut [TargetSystem],
    index: usize,
) -> bool {
    let particle = &particles[index];
    let val = set_boid_values(settings, particle);

    let positions = positions_of(particles, true);
    let neighbors = find_in_radius(&positions, particle.prev_co, rule.distance);
    let health: f32 = neighbors.iter().map(|&(i, _)| particles[i].health).sum();
    let mut f_strength = settings.strength * health;
    let mut e_strength = 0.0f32;
    let mut closest_enemy = [0.0; 3];
    let mut closest_dist = rule.distance + 1.0;
    let mut enemy: Option<(usize, usize, f32)> = None; // (target, particle, size)

    for (target_index, target) in targets.iter().enumerate() {
        let Some(target_strength) = target.strength else {
            continue;
        };
        let positions = positions_of(&target.particles, true);
        let neighbors = find_in_radius(&positions, particle.prev_co, rule.distance);
        let health: f32 = neighbors
            .iter()
            .map(|&(i, _)| target.particles[i].health)
            .sum();
        if let Some(&(other_index, dist_sq)) = neighbors.first() {
            let dist = dist_sq.sqrt();
            if target.is_enemy && dist < closest_dist {
                closest_enemy = positions[other_index];
                closest_dist = dist;
                enemy = Some((
                    target_index,
                    other_index,
                    target.particles[other_index].size,
                ));
            }
        }
        if target.is_enemy {
            e_strength += target_strength * health;
        } else {
            f_strength += target_strength * health;
        }
    }

    if e_strength <= 0.0 {
        return false;
    }
    let Some((target_index, enemy_index, enemy_size)) = enemy else {
        return false;
    };
    brain.wanted_co = sub(closest_enemy, particle.prev_co);

    if closest_dist <= settings.range + particle.size + enemy_size {
        // Attack if in range; must face the enemy to fight.
        let damage = brain.rng.next_float();
        let (enemy_dir, _) = normalize(brain.wanted_co);
        brain.wanted_speed = 0.0;
        if dot(particle.prev_ave, enemy_dir) > 0.5 {
            targets[target_index].particles[enemy_index].health -= settings.strength
                * brain.timestep
                * ((1.0 - settings.accuracy) * damage + settings.accuracy);
        }
    } else {
        brain.wanted_speed = val.max_speed;
    }

    if settings.health != 0.0
        && f_strength != 0.0
        && particle.health / settings.health * settings.aggression < e_strength / f_strength
    {
        if closest_dist < rule.flee_distance * rule.distance {
            brain.wanted_co = scale(brain.wanted_co, -1.0);
            brain.wanted_speed = val.max_speed;
        } else {
            brain.wanted_speed = 0.0;
        }
    }
    true
}

/* ------------------------------------------------------------------ */
/* Values, ground, climbing.                                           */

/// `set_boid_values`.
pub fn set_boid_values(settings: &BoidSettings, particle: &Particle) -> BoidValues {
    let health_factor = if settings.health != 0.0 {
        particle.health / settings.health
    } else {
        0.0
    };
    if matches!(particle.mode, BoidMode::OnLand | BoidMode::Climbing) {
        let max_speed = settings.land_max_speed * health_factor;
        BoidValues {
            max_speed,
            max_acc: settings.land_max_acc * max_speed,
            max_ave: settings.land_max_ave * std::f32::consts::PI * health_factor,
            min_speed: 0.0,
            personal_space: settings.land_personal_space,
            jump_speed: settings.land_jump_speed * health_factor,
        }
    } else {
        let max_speed = settings.air_max_speed * health_factor;
        BoidValues {
            max_speed,
            max_acc: settings.air_max_acc * max_speed,
            max_ave: settings.air_max_ave * std::f32::consts::PI * health_factor,
            min_speed: settings.air_min_speed * settings.air_max_speed,
            personal_space: settings.air_personal_space,
            jump_speed: 0.0,
        }
    }
}

/// A horizontal ground plane supplied in place of collider BVHs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundPlane {
    pub ob: Option<usize>,
    pub height: f32,
    pub normal: Vec3,
}

/// `boid_find_ground`: highest plane at or below the boid, else the lowest
/// plane overall, else the z=0 plane with no object. While climbing, the
/// caller-supplied surface point is used directly.
pub fn boid_find_ground(
    particle: &Particle,
    planes: &[GroundPlane],
    climbing_surface: Option<(Vec3, Vec3)>,
) -> (Option<usize>, Vec3, Vec3) {
    if particle.mode == BoidMode::Climbing {
        if let Some((co, nor)) = climbing_surface {
            return (particle.ground, co, nor);
        }
    }
    let below = planes
        .iter()
        .filter(|plane| plane.height <= particle.co[2])
        .max_by(|a, b| a.height.partial_cmp(&b.height).unwrap_or(std::cmp::Ordering::Equal));
    let chosen = below.or_else(|| {
        planes
            .iter()
            .min_by(|a, b| a.height.partial_cmp(&b.height).unwrap_or(std::cmp::Ordering::Equal))
    });
    match chosen {
        Some(plane) => {
            let (nor, _) = normalize(plane.normal);
            (
                plane.ob,
                [particle.co[0], particle.co[1], plane.height],
                nor,
            )
        }
        None => (
            None,
            [particle.co[0], particle.co[1], 0.0],
            [0.0, 0.0, 1.0],
        ),
    }
}

/// `boid_rule_applies`.
pub fn boid_rule_applies(particle: &Particle, rule: Option<&BoidRule>) -> bool {
    let Some(rule) = rule else {
        return false;
    };
    if matches!(particle.mode, BoidMode::OnLand | BoidMode::Climbing)
        && rule.flag & flag::RULE_ON_LAND != 0
    {
        return true;
    }
    particle.mode == BoidMode::InAir && rule.flag & flag::RULE_IN_AIR != 0
}

/// `boids_precalc_rules`: refresh follow-leader object locations.
/// `object_locations` maps object id to world location.
pub fn boids_precalc_rules(
    settings: &mut BoidSettings,
    cfra: f32,
    object_locations: &dyn Fn(usize) -> Option<Vec3>,
) {
    for state in &mut settings.states {
        for rule in &mut state.rules {
            if rule.rule_type == BoidRuleType::FollowLeader {
                if let Some(ob) = rule.ob {
                    if rule.cfra != cfra {
                        if let Some(location) = object_locations(ob) {
                            rule.oloc = rule.loc;
                            rule.loc = location;
                            rule.cfra = cfra;
                        }
                    }
                }
            }
        }
    }
}

/// `boid_climb`: stick to a surface, removing normal velocity.
pub fn boid_climb(
    settings: &BoidSettings,
    particle: &mut Particle,
    surface_co: Vec3,
    surface_nor: Vec3,
) {
    particle.gravity = normalize(scale(surface_nor, -1.0)).0;
    particle.co = add(
        surface_co,
        scale(surface_nor, particle.size * settings.height),
    );
    let normal_vel = project(particle.vel, surface_nor);
    particle.vel = sub(particle.vel, normal_vel);
}

/// `boid_goal_signed_dist`.
pub fn boid_goal_signed_dist(boid_co: Vec3, goal_co: Vec3, goal_nor: Vec3) -> f32 {
    dot(sub(boid_co, goal_co), goal_nor)
}

fn apply_boid_rule(
    settings: &BoidSettings,
    brain: &mut BoidBrainData,
    particles: &mut [Particle],
    targets: &mut [TargetSystem],
    index: usize,
    rule: &BoidRule,
    fuzziness: f32,
) -> bool {
    if !boid_rule_applies(&particles[index], Some(rule)) {
        return false;
    }
    let applied = match rule.rule_type {
        BoidRuleType::None => rule_none(),
        BoidRuleType::Goal | BoidRuleType::Avoid => {
            let particle = particles[index].clone();
            rule_goal_avoid(rule, settings, brain, &particle)
        }
        BoidRuleType::AvoidCollision => {
            rule_avoid_collision(rule, settings, brain, particles, targets, index)
        }
        BoidRuleType::Separate => rule_separate(settings, brain, particles, targets, index),
        BoidRuleType::Flock => rule_flock(brain, particles, index),
        BoidRuleType::FollowLeader => {
            rule_follow_leader(rule, settings, brain, particles, index)
        }
        BoidRuleType::AverageSpeed => {
            rule_average_speed(rule, settings, brain, particles, index)
        }
        BoidRuleType::Fight => rule_fight(rule, settings, brain, particles, targets, index),
    };
    if !applied {
        return false;
    }
    if fuzziness < 0.0 {
        return true;
    }
    // Fuzzy acceptance: wanted direction close enough to current velocity.
    let prev_vel = particles[index].prev_vel;
    len(sub(brain.wanted_co, prev_vel)) <= fuzziness * len(prev_vel)
}

/// `get_boid_state`: state by id, falling back to (and repairing to) the
/// first state. Returns the state index.
pub fn get_boid_state(settings: &BoidSettings, particle: &mut Particle) -> Option<usize> {
    if let Some(index) = settings
        .states
        .iter()
        .position(|state| state.id == particle.state_id)
    {
        return Some(index);
    }
    if let Some(first) = settings.states.first() {
        particle.state_id = first.id;
        return Some(0);
    }
    None
}

/* ------------------------------------------------------------------ */
/* Brain.                                                              */

/// `boid_brain`: pick wanted direction/speed by ruleset, then decide
/// jumping and liftoff for boids on land. `rand` is the per-particle,
/// per-frame random integer upstream derives from the system seed.
pub fn boid_brain(
    settings: &BoidSettings,
    brain: &mut BoidBrainData,
    particles: &mut [Particle],
    targets: &mut [TargetSystem],
    index: usize,
    rand: i32,
) {
    if particles[index].health <= 0.0 {
        particles[index].alive = false;
        particles[index].dietime = brain.cfra;
        return;
    }
    let Some(state_index) = get_boid_state(settings, &mut particles[index]) else {
        return;
    };
    let state = settings.states[state_index].clone();

    brain.wanted_co = [0.0; 3];
    brain.wanted_speed = 0.0;
    let val = set_boid_values(settings, &particles[index]);

    match state.ruleset_type {
        BoidRulesetType::Fuzzy => {
            for rule in &state.rules {
                if apply_boid_rule(
                    settings,
                    brain,
                    particles,
                    targets,
                    index,
                    rule,
                    state.rule_fuzziness,
                ) {
                    break;
                }
            }
        }
        BoidRulesetType::Random => {
            let count = state.rules.len();
            if count > 0 {
                let rule = state.rules[(rand.rem_euclid(count as i32)) as usize].clone();
                apply_boid_rule(settings, brain, particles, targets, index, &rule, -1.0);
            }
        }
        BoidRulesetType::Average => {
            let mut wanted_co = [0.0; 3];
            let mut wanted_speed = 0.0f32;
            let mut count = 0;
            for rule in &state.rules {
                if apply_boid_rule(settings, brain, particles, targets, index, rule, -1.0) {
                    wanted_co = add(wanted_co, brain.wanted_co);
                    wanted_speed += brain.wanted_speed;
                    count += 1;
                    brain.wanted_co = [0.0; 3];
                    brain.wanted_speed = 0.0;
                }
            }
            if count > 1 {
                wanted_co = scale(wanted_co, 1.0 / count as f32);
                wanted_speed /= count as f32;
            }
            brain.wanted_co = wanted_co;
            brain.wanted_speed = wanted_speed;
        }
    }

    // Jumping and liftoff.
    if particles[index].mode == BoidMode::OnLand {
        let mul = 1.0 + state.rule_fuzziness;
        let particle = particles[index].clone();
        if settings.options & flag::ALLOW_FLIGHT != 0 && brain.wanted_co[2] > 0.0 {
            let dir = normalize2(particle.prev_ave);
            let cvel = normalize2(brain.wanted_co);
            if dot2(cvel, dir) > 0.95 / mul {
                particles[index].mode = BoidMode::Liftoff;
            }
        } else if val.jump_speed > 0.0 && brain.wanted_co[2] > 0.0 {
            let dir = normalize2(particle.prev_ave);
            let cvel = normalize2(brain.wanted_co);
            let ground_speed = len2(particle.prev_vel);
            if dot2(cvel, dir) > 0.95 / mul || ground_speed <= state.rule_fuzziness {
                let cur_v = ground_speed;
                let z_v = safe_sqrt(-2.0 * brain.gravity[2] * brain.wanted_co[2]);
                let ground_v = len2(brain.wanted_co)
                    * safe_sqrt(-0.5 * brain.gravity[2] / brain.wanted_co[2]);
                let mut jump_len =
                    safe_sqrt((ground_v - cur_v) * (ground_v - cur_v) + z_v * z_v);
                if jump_len < val.jump_speed * mul
                    || settings.options & flag::ALLOW_FLIGHT != 0
                {
                    jump_len = jump_len.min(val.jump_speed);
                    let mut jump_v = dir;
                    jump_v[2] = z_v;
                    jump_v = scale(jump_v, ground_v);
                    jump_v = scale(normalize(jump_v).0, jump_len);
                    jump_v[0] += particle.prev_vel[0];
                    jump_v[1] += particle.prev_vel[1];
                    particles[index].prev_vel = jump_v;
                    particles[index].mode = BoidMode::Falling;
                }
            }
        }
    }
}

fn len2(v: Vec3) -> f32 {
    (v[0] * v[0] + v[1] * v[1]).sqrt()
}
fn normalize2(v: Vec3) -> Vec3 {
    let length = len2(v);
    if length > 0.0 {
        [v[0] / length, v[1] / length, v[2]]
    } else {
        [0.0, 0.0, v[2]]
    }
}
fn dot2(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

/* ------------------------------------------------------------------ */
/* Body.                                                               */

/// Inputs for `boid_body` that upstream reads from the simulation.
#[derive(Clone, Debug)]
pub struct BoidBodyInputs {
    pub planes: Vec<GroundPlane>,
    pub climbing_surface: Option<(Vec3, Vec3)>,
    /// Accumulated effector force (`BKE_effectors_apply` result).
    pub effector_force: Vec3,
    pub particle_mass: f32,
    pub size_mass: bool,
    pub dampfac: f32,
}

impl Default for BoidBodyInputs {
    fn default() -> Self {
        Self {
            planes: Vec::new(),
            climbing_surface: None,
            effector_force: [0.0; 3],
            particle_mass: 1.0,
            size_mass: false,
            dampfac: 0.0,
        }
    }
}

/// `boid_body`: constrain direction/speed, integrate, resolve ground
/// contact and mode transitions, update banking gravity and rotation.
pub fn boid_body(
    settings: &BoidSettings,
    brain: &mut BoidBrainData,
    particle: &mut Particle,
    inputs: &BoidBodyInputs,
) {
    let val = set_boid_values(settings, particle);
    particle.co = particle.prev_co;
    particle.vel = particle.prev_vel;
    particle.ave = particle.prev_ave;
    particle.rot = particle.prev_rot;

    let mut pa_mass = inputs.particle_mass;
    if inputs.size_mass {
        pa_mass *= particle.size;
    }
    if pa_mass == 0.0 {
        pa_mass = 1.0;
    }
    let dtime = brain.dfra * brain.timestep;

    if settings.options & flag::ALLOW_FLIGHT == 0
        && !matches!(particle.mode, BoidMode::OnLand | BoidMode::Climbing)
        && brain.uses_gravity
    {
        particle.mode = BoidMode::Falling;
    }

    let mut acc = [0.0; 3];
    let mut ground_co = [0.0; 3];
    let mut ground_nor = [0.0, 0.0, 1.0];

    if particle.mode == BoidMode::Falling {
        acc[2] = brain.gravity[2];
    } else {
        let mut landing_level = 2.0f32;
        let mut level = landing_level + 1.0;

        if particle.mode == BoidMode::Liftoff {
            particle.mode = BoidMode::InAir;
            let (ground, co, nor) =
                boid_find_ground(particle, &inputs.planes, inputs.climbing_surface);
            particle.ground = ground;
            ground_co = co;
            ground_nor = nor;
        } else if particle.mode == BoidMode::InAir
            && settings.options & flag::ALLOW_LAND != 0
        {
            let (ground, co, nor) =
                boid_find_ground(particle, &inputs.planes, inputs.climbing_surface);
            particle.ground = ground;
            ground_co = co;
            ground_nor = nor;
            if particle.size != 0.0 {
                level = (particle.prev_co[2] - ground_co[2]) / (2.0 * particle.size) - 0.5;
            }
            landing_level = -settings.landing_smoothness * particle.prev_vel[2] * pa_mass;
            if particle.prev_vel[2] < 0.0 {
                if level < 1.0 {
                    brain.wanted_co = [0.0; 3];
                    brain.wanted_speed = 0.0;
                    particle.mode = BoidMode::Falling;
                } else if level < landing_level && landing_level != 0.0 {
                    let factor = (level - 1.0) / landing_level;
                    brain.wanted_speed *= factor;
                    brain.wanted_co[2] *= factor;
                }
            }
        }

        let old_dir = particle.prev_ave;
        let (mut wanted_dir, wanted_len) = normalize(brain.wanted_co);
        let new_dir = if wanted_len == 0.0 {
            old_dir
        } else {
            let old_dir2 = normalize2(old_dir);
            let wanted_dir2 = normalize2(wanted_dir);
            if dot2(old_dir2, wanted_dir2) < -0.99 {
                wanted_dir = normalize([
                    2.0 * (0.5 - brain.rng.next_float()),
                    2.0 * (0.5 - brain.rng.next_float()),
                    2.0 * (0.5 - brain.rng.next_float()),
                ])
                .0;
            }
            let angle = safe_acos(dot(old_dir, wanted_dir)).min(val.max_ave);
            let axis = cross(old_dir, wanted_dir);
            let dir = normalize(rotate_axis_angle(old_dir, axis, angle)).0;
            particle.ave = normalize(rotate_axis_angle(old_dir, axis, angle * dtime)).0;
            dir
        };

        let old_speed = len(particle.prev_vel);
        let mut new_speed = if brain.wanted_speed < old_speed {
            brain.wanted_speed.max(old_speed - val.max_acc)
        } else {
            brain.wanted_speed.min(old_speed + val.max_acc)
        };
        let mut new_vel = scale(new_dir, new_speed);

        // Maintain minimum flying velocity if not landing.
        if level >= landing_level {
            let mut len2_sq = dot2(new_vel, new_vel);
            len2_sq = len2_sq.max(val.min_speed * val.min_speed);
            let root = safe_sqrt(new_speed * new_speed - len2_sq);
            new_vel[2] = if new_vel[2] < 0.0 { -root } else { root };
            let horizontal = normalize2(new_vel);
            new_vel[0] = horizontal[0] * safe_sqrt(len2_sq);
            new_vel[1] = horizontal[1] * safe_sqrt(len2_sq);
        }

        let (dir, speed) = normalize(new_vel);
        new_speed = speed.min(val.max_speed);
        new_vel = scale(dir, new_speed);
        acc = sub(new_vel, particle.prev_vel);
    }

    // Effectors, with land stick-force reduction.
    let mut force = inputs.effector_force;
    if matches!(particle.mode, BoidMode::OnLand | BoidMode::Climbing) {
        let (dir, length) = normalize(force);
        force = scale(dir, (length - settings.land_stick_force).max(0.0));
    }
    acc = add(acc, force);

    // Smoothed acceleration for banking.
    particle.acc = scale(
        madd(particle.acc, acc, dtime),
        1.0 / (1.0 + dtime),
    );

    // Integrate (acceleration treated as force, as upstream).
    let acc = scale(acc, 1.0 / pa_mass);
    let dvec = add(
        scale(acc, dtime * dtime * 0.5),
        scale(particle.prev_vel, dtime),
    );
    particle.co = add(particle.co, dvec);
    particle.vel = madd(particle.vel, acc, dtime);

    let (ground, co, nor) =
        boid_find_ground(particle, &inputs.planes, inputs.climbing_surface);
    particle.ground = ground;
    ground_co = co;
    ground_nor = nor;

    let stick_to_goal = |particle: &mut Particle| -> bool {
        if let Some(goal_ob) = brain.goal_ob {
            if boid_goal_signed_dist(particle.co, brain.goal_co, brain.goal_nor)
                <= particle.size * settings.height
            {
                particle.mode = BoidMode::Climbing;
                particle.ground = Some(goal_ob);
                let (_, co, nor) =
                    boid_find_ground(particle, &inputs.planes, inputs.climbing_surface);
                boid_climb(settings, particle, co, nor);
                return true;
            }
        }
        false
    };

    match particle.mode {
        BoidMode::Liftoff => {}
        BoidMode::InAir => {
            let grav = [
                0.0,
                0.0,
                if brain.gravity[2] < 0.0 { -1.0 } else { 0.0 },
            ];
            let dvec = if dot(particle.acc, particle.vel) > 0.0 {
                sub(particle.acc, project(particle.acc, particle.vel))
            } else {
                particle.acc
            };
            particle.gravity = normalize(madd(grav, dvec, -settings.banking)).0;
            if !stick_to_goal(particle)
                && particle.co[2] <= ground_co[2] + particle.size * settings.height
            {
                if settings.options & flag::ALLOW_LAND != 0 {
                    particle.co[2] = ground_co[2] + particle.size * settings.height;
                    particle.vel[2] = 0.0;
                    particle.mode = BoidMode::OnLand;
                } else if particle.ground.is_some() {
                    particle.co[2] = ground_co[2] + particle.size * settings.height;
                    particle.vel[2] = 0.0;
                }
            }
        }
        BoidMode::Falling => {
            let grav = [
                0.0,
                0.0,
                if brain.gravity[2] < 0.0 { -1.0 } else { 0.0 },
            ];
            particle.gravity = normalize(madd(particle.gravity, grav, dtime)).0;
            if settings.options & flag::ALLOW_LAND != 0 {
                if !stick_to_goal(particle) {
                    if particle.co[2]
                        <= ground_co[2] + 1.01 * particle.size * settings.height
                    {
                        particle.co[2] = ground_co[2] + particle.size * settings.height;
                        particle.vel[2] = 0.0;
                        particle.mode = BoidMode::OnLand;
                    } else if settings.options & flag::ALLOW_FLIGHT != 0
                        && brain.wanted_co[2] > 0.0
                    {
                        particle.mode = BoidMode::InAir;
                    }
                }
            } else {
                particle.mode = BoidMode::InAir;
            }
        }
        BoidMode::Climbing => {
            boid_climb(settings, particle, ground_co, ground_nor);
        }
        BoidMode::OnLand => {
            if !stick_to_goal(particle) {
                if particle.co[2] - ground_co[2] > 1.1 * particle.size * settings.height {
                    particle.mode = BoidMode::Falling;
                } else {
                    particle.co[2] = ground_co[2] + particle.size * settings.height;
                    particle.vel[2] = 0.0;
                }
            }
            if settings.banking > 0.0 {
                let grav = scale(ground_nor, -1.0);
                let dvec = sub(particle.acc, project(particle.acc, particle.vel));
                particle.gravity = normalize(madd(grav, dvec, -settings.banking)).0;
            } else {
                particle.gravity = normalize(scale(ground_nor, -1.0)).0;
            }
        }
    }

    if particle.mode != BoidMode::Falling && len(particle.vel) > 0.1 * particle.size {
        particle.ave = particle.vel;
        particle.ave[2] *= settings.pitch;
        particle.ave = normalize(particle.ave).0;
    }

    if matches!(particle.mode, BoidMode::OnLand | BoidMode::Climbing) {
        particle.vel = scale(particle.vel, 1.0 - 0.2 * inputs.dampfac);
    }

    // Rotation from forward and down vectors.
    let mut mat = [[0.0; 3]; 3];
    if particle.mode == BoidMode::InAir {
        mat[0] = particle.ave;
        mat[2] = normalize(sub(
            particle.gravity,
            project(particle.gravity, particle.ave),
        ))
        .0;
    } else {
        mat[0] = normalize(sub(
            particle.ave,
            project(particle.ave, particle.gravity),
        ))
        .0;
        mat[2] = particle.gravity;
    }
    mat[2] = scale(mat[2], -1.0);
    mat[1] = cross(mat[2], mat[0]);
    particle.rot = mat3_to_quat(mat);
}

/* ------------------------------------------------------------------ */
/* Construction / settings management.                                 */

/// `boid_new_rule`: `None` for the none type, defaults per rule type.
pub fn boid_new_rule(rule_type: BoidRuleType) -> Option<BoidRule> {
    if rule_type == BoidRuleType::None {
        return None;
    }
    let mut rule = BoidRule {
        rule_type,
        flag: flag::RULE_IN_AIR | flag::RULE_ON_LAND,
        name: match rule_type {
            BoidRuleType::Goal => "Goal",
            BoidRuleType::Avoid => "Avoid",
            BoidRuleType::AvoidCollision => "Avoid Collision",
            BoidRuleType::Separate => "Separate",
            BoidRuleType::Flock => "Flock",
            BoidRuleType::FollowLeader => "Follow Leader",
            BoidRuleType::AverageSpeed => "Average Speed",
            BoidRuleType::Fight => "Fight",
            BoidRuleType::None => "",
        }
        .to_owned(),
        ..Default::default()
    };
    match rule_type {
        BoidRuleType::AvoidCollision => rule.look_ahead = 2.0,
        BoidRuleType::FollowLeader => rule.distance = 1.0,
        BoidRuleType::AverageSpeed => rule.speed = 0.5,
        BoidRuleType::Fight => {
            rule.distance = 100.0;
            rule.flee_distance = 100.0;
        }
        _ => {}
    }
    Some(rule)
}

/// `boid_default_settings`.
pub fn boid_default_settings() -> BoidSettings {
    BoidSettings {
        air_max_speed: 10.0,
        air_max_acc: 0.5,
        air_max_ave: 0.5,
        air_personal_space: 1.0,
        land_max_speed: 5.0,
        land_max_acc: 0.5,
        land_max_ave: 0.5,
        land_personal_space: 1.0,
        options: flag::ALLOW_FLIGHT,
        landing_smoothness: 3.0,
        banking: 1.0,
        pitch: 1.0,
        height: 1.0,
        health: 1.0,
        accuracy: 1.0,
        aggression: 2.0,
        range: 1.0,
        strength: 0.1,
        ..Default::default()
    }
}

/// `boid_new_state`: appends and returns the new state's index.
pub fn boid_new_state(settings: &mut BoidSettings) -> usize {
    let id = settings.last_state_id;
    settings.last_state_id += 1;
    settings.states.push(BoidState {
        name: if id != 0 {
            format!("State {id}")
        } else {
            "State".to_owned()
        },
        id,
        rule_fuzziness: 0.5,
        volume: 1.0,
        channels: -1,
        ..Default::default()
    });
    settings.states.len() - 1
}

/// `boid_duplicate_state`: deep copy with a fresh id.
pub fn boid_duplicate_state(settings: &mut BoidSettings, state_index: usize) -> Option<usize> {
    let mut copy = settings.states.get(state_index)?.clone();
    copy.id = settings.last_state_id;
    settings.last_state_id += 1;
    settings.states.push(copy);
    Some(settings.states.len() - 1)
}

/// `boid_free_settings`.
pub fn boid_free_settings(settings: Option<BoidSettings>) {
    drop(settings);
}

/// `boid_copy_settings`: deep copy.
pub fn boid_copy_settings(settings: Option<&BoidSettings>) -> Option<BoidSettings> {
    settings.cloned()
}

/// `boid_get_current_state`: index of the state flagged current.
pub fn boid_get_current_state(settings: &BoidSettings) -> Option<usize> {
    settings
        .states
        .iter()
        .position(|state| state.flag & flag::STATE_CURRENT != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings_with_rule(rule: BoidRule) -> BoidSettings {
        let mut settings = boid_default_settings();
        let state = boid_new_state(&mut settings);
        settings.states[state].rules.push(rule);
        settings
    }

    #[test]
    fn defaults_and_new_rule() {
        let settings = boid_default_settings();
        assert_eq!(settings.air_max_speed, 10.0);
        assert_eq!(settings.land_max_speed, 5.0);
        assert_eq!(settings.options, flag::ALLOW_FLIGHT);
        assert!(boid_new_rule(BoidRuleType::None).is_none());
        let fight = boid_new_rule(BoidRuleType::Fight).unwrap();
        assert_eq!(fight.distance, 100.0);
        assert_eq!(fight.flag, flag::RULE_IN_AIR | flag::RULE_ON_LAND);
        let avoid = boid_new_rule(BoidRuleType::AvoidCollision).unwrap();
        assert_eq!(avoid.look_ahead, 2.0);
    }

    #[test]
    fn normal_bias_inflates_behind() {
        let ahead = len_squared_with_normal_bias([0.0; 3], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let behind = len_squared_with_normal_bias([0.0; 3], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        assert_eq!(ahead, 1.0);
        assert_eq!(behind, 10.0);
    }

    #[test]
    fn separate_pushes_away_from_neighbour() {
        let rule = boid_new_rule(BoidRuleType::Separate).unwrap();
        let settings = settings_with_rule(rule);
        let mut particles = vec![
            Particle {
                prev_co: [0.0, 0.0, 0.0],
                co: [0.0, 0.0, 0.0],
                prev_vel: [-1.0, 0.0, 0.0],
                vel: [-1.0, 0.0, 0.0],
                ..Default::default()
            },
            Particle {
                prev_co: [0.5, 0.0, 0.0],
                co: [0.5, 0.0, 0.0],
                ..Default::default()
            },
        ];
        let mut brain = BoidBrainData::default();
        boid_brain(&settings, &mut brain, &mut particles, &mut [], 0, 0);
        assert!(brain.wanted_co[0] < 0.0);
        assert_eq!(brain.wanted_speed, 10.0);
    }

    #[test]
    fn dead_boid_dies() {
        let settings = settings_with_rule(boid_new_rule(BoidRuleType::Flock).unwrap());
        let mut particles = vec![Particle {
            health: 0.0,
            ..Default::default()
        }];
        let mut brain = BoidBrainData {
            cfra: 12.0,
            ..Default::default()
        };
        boid_brain(&settings, &mut brain, &mut particles, &mut [], 0, 0);
        assert!(!particles[0].alive);
        assert_eq!(particles[0].dietime, 12.0);
    }

    #[test]
    fn body_lands_on_ground() {
        let mut settings = boid_default_settings();
        settings.options |= flag::ALLOW_LAND;
        let mut particle = Particle {
            mode: BoidMode::InAir,
            co: [0.0, 0.0, 1.05],
            prev_co: [0.0, 0.0, 1.05],
            vel: [1.0, 0.0, -1.0],
            prev_vel: [1.0, 0.0, -1.0],
            ave: [1.0, 0.0, 0.0],
            prev_ave: [1.0, 0.0, 0.0],
            ..Default::default()
        };
        let mut brain = BoidBrainData {
            wanted_co: [1.0, 0.0, -1.0],
            wanted_speed: 2.0,
            ..Default::default()
        };
        let inputs = BoidBodyInputs {
            planes: vec![GroundPlane {
                ob: Some(1),
                height: 0.0,
                normal: [0.0, 0.0, 1.0],
            }],
            ..Default::default()
        };
        boid_body(&settings, &mut brain, &mut particle, &inputs);
        assert_eq!(particle.mode, BoidMode::OnLand);
        assert_eq!(particle.co[2], 1.0); // size * height above ground
        assert_eq!(particle.vel[2], 0.0);
    }

    #[test]
    fn state_management() {
        let mut settings = boid_default_settings();
        let first = boid_new_state(&mut settings);
        let second = boid_new_state(&mut settings);
        assert_eq!(settings.states[first].name, "State");
        assert_eq!(settings.states[second].name, "State 1");
        settings.states[second].flag |= flag::STATE_CURRENT;
        assert_eq!(boid_get_current_state(&settings), Some(second));
        let copy = boid_duplicate_state(&mut settings, second).unwrap();
        assert_eq!(settings.states[copy].id, 2);
        let copied = boid_copy_settings(Some(&settings)).unwrap();
        assert_eq!(copied.states.len(), 3);
        boid_free_settings(Some(copied));
        assert!(boid_copy_settings(None).is_none());
    }
}
