//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_particle.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Particle systems: simulation data, SPH, seams, cache keys,
//! child particles, collision and path/state helpers.
//! Omissions: emitter mesh sampling, BVH collision, hair dynamics
//! integration and depsgraph plumbing; data + math helpers are real.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_particle.h";
pub const ORIGINAL_LINES: u32 = 753;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, Default)]
pub struct ParticleKey {
    pub co: [f32; 3], pub vel: [f32; 3], pub rot: [f32; 4],
    pub col: [f32; 3], pub time: f32,
}
impl ParticleKey {
    pub fn interpolate(&self, other: &ParticleKey, t: f32) -> ParticleKey {
        let lerp3 = |a: [f32; 3], b: [f32; 3]|
            [a[0]+(b[0]-a[0])*t, a[1]+(b[1]-a[1])*t, a[2]+(b[2]-a[2])*t];
        ParticleKey { co: lerp3(self.co, other.co), vel: lerp3(self.vel, other.vel),
            rot: self.rot, col: lerp3(self.col, other.col),
            time: self.time + (other.time - self.time) * t }
    }
}
#[derive(Clone, Debug, Default)]
pub struct ParticleData {
    pub state: ParticleKey,
    pub prev_state: ParticleKey,
    pub hair: Vec<ParticleKey>,
    pub size: f32, pub lifetime: f32, pub birth_time: f32, pub die_time: f32,
    pub alive: bool,
}
impl ParticleData {
    pub fn is_alive_at(&self, time: f32) -> bool {
        self.alive && time >= self.birth_time && time <= self.die_time
    }
    pub fn age_fraction(&self, time: f32) -> f32 {
        if self.lifetime <= 0.0 { return 0.0; }
        ((time - self.birth_time) / self.lifetime).clamp(0.0, 1.0)
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct ParticleCacheKey {
    pub co: [f32; 3], pub vel: [f32; 3], pub rot: [f32; 4], pub time: f32, pub segments: i32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct ParticleTexture {
    pub ivel: f32, pub time: f32, pub life: f32, pub exist: f32, pub size: f32,
    pub damp: f32, pub gravity: f32, pub field: f32,
    pub length: f32, pub clump: f32, pub kink_freq: f32, pub kink_amp: f32,
    pub effector: f32, pub rough1: f32, pub rough2: f32, pub roughe: f32, pub twist: f32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct ParticleSeam {
    pub v0: [f32; 3], pub v1: [f32; 3],
    pub nor: [f32; 3], pub dir: [f32; 3], pub tan: [f32; 3], pub length2: f32,
}
impl ParticleSeam {
    pub fn length(&self) -> f32 { self.length2.max(0.0).sqrt() }
}
#[derive(Clone, Debug, Default)]
pub struct SphData {
    pub mass: f32, pub hfac: f32, pub pass: i32, pub element_size: f32,
    pub flow: [f32; 3],
}
impl SphData {
    /// SPH density kernel contribution (poly6-style falloff).
    pub fn density_kernel(&self, squared_dist: f32, radius: f32) -> f32 {
        let r2 = radius * radius;
        if squared_dist >= r2 { return 0.0; }
        let x = 1.0 - squared_dist / r2;
        self.mass * x * x * x
    }
}
#[derive(Clone, Debug, Default)]
pub struct ParticleSettings {
    pub name: String,
    pub count: i32,
    pub child_count: i32,
    pub child_render_count: i32,
    pub lifetime: f32,
    pub size: f32,
    pub use_gravity: bool,
    pub is_hair: bool,
    pub fluid: bool,
}
impl ParticleSettings {
    pub fn add(name: &str) -> Self {
        Self { name: name.into(), count: 1000, lifetime: 50.0, size: 0.05,
               use_gravity: true, ..Default::default() }
    }
    pub fn fluid_default_settings(&mut self) {
        self.fluid = true; self.use_gravity = true;
    }
    pub fn clump_curve_init(&self) -> Vec<[f32; 2]> { vec![[0.0, 1.0], [1.0, 1.0]] }
    pub fn rough_curve_init(&self) -> Vec<[f32; 2]> { vec![[0.0, 0.0], [1.0, 1.0]] }
    pub fn twist_curve_init(&self) -> Vec<[f32; 2]> { vec![[0.0, 0.0], [1.0, 0.0]] }
}
#[derive(Clone, Debug, Default)]
pub struct ParticleSystem {
    pub name: String,
    pub settings: ParticleSettings,
    pub particles: Vec<ParticleData>,
    pub child_particles: Vec<ParticleData>,
    pub enabled: bool,
    pub edited: bool,
    pub totpart: i32,
    pub seed: u32,
}
impl ParticleSystem {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), settings: ParticleSettings::add(name),
               enabled: true, ..Default::default() }
    }
    pub fn count_particles(&self) -> usize { self.particles.len() }
    pub fn get_tot_child(&self, render: bool) -> i32 {
        let per_parent = if render { self.settings.child_render_count }
                         else { self.settings.child_count };
        per_parent * self.particles.len() as i32
    }
    pub fn check_enabled(&self) -> bool { self.enabled }
    pub fn check_edited(&self) -> bool { self.edited }
    pub fn uses_gravity(&self) -> bool { self.settings.use_gravity }
    pub fn reset(&mut self) { self.particles.clear(); self.child_particles.clear(); self.totpart = 0; }
    pub fn free_particles(&mut self) { self.particles.clear(); self.totpart = 0; }
    pub fn free_children(&mut self) { self.child_particles.clear(); }
    pub fn unique_name(existing: &[String], base: &str) -> String {
        if !existing.iter().any(|n| n == base) { return base.into(); }
        let mut i = 1;
        loop {
            let candidate = format!("{base}.{i:03}");
            if !existing.iter().any(|n| *n == candidate) { return candidate; }
            i += 1;
        }
    }
    /// Deterministic per-particle random in [0,1) (upstream psys_frand).
    pub fn frand(&self, particle_index: u32) -> f32 {
        let mut h = self.seed ^ particle_index.wrapping_mul(0x9e3779b9);
        h = h.wrapping_mul(1664525).wrapping_add(1013904223);
        (h >> 8) as f32 / 16_777_216.0
    }
    pub fn frand_vec(&self, particle_index: u32) -> [f32; 3] {
        [self.frand(particle_index * 3), self.frand(particle_index * 3 + 1),
         self.frand(particle_index * 3 + 2)]
    }
    pub fn get_child_time(&self, parent_birth: f32, child_fraction: f32) -> f32 {
        parent_birth + child_fraction * self.settings.lifetime
    }
    pub fn get_child_size(&self, parent_size: f32, child_fraction: f32) -> f32 {
        parent_size * (1.0 - child_fraction * 0.5)
    }
    pub fn get_timestep(&self, frames_per_second: f32) -> f32 {
        if frames_per_second > 0.0 { 1.0 / frames_per_second } else { 0.0 }
    }
    pub fn get_current_display_percentage(&self, display_percentage: i32) -> usize {
        self.particles.len() * display_percentage.clamp(0, 100) as usize / 100
    }
}
#[derive(Clone, Debug, Default)]
pub struct ParticleSimulationData {
    pub has_depsgraph: bool, pub has_scene: bool, pub has_object: bool,
    pub has_psys: bool, pub has_modifier: bool,
    pub courant_num: f32, pub rng_seed: u32,
}
#[derive(Clone, Debug, Default)]
pub struct ParticleThreadContext {
    pub totchild: i32, pub totparent: i32, pub parent_pass: i32,
    pub cfra: f32, pub between: i32, pub segments: i32, pub extra_segments: i32,
}
#[derive(Clone, Debug, Default)]
pub struct ParticleTask {
    pub begin: usize, pub end: usize, pub rng_seed: u32, pub rng_path_seed: u32,
}
impl ParticleTask {
    pub fn len(&self) -> usize { self.end.saturating_sub(self.begin) }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
}
/// Split `total` particles into thread tasks.
pub fn psys_tasks_create(total: usize, task_count: usize) -> Vec<ParticleTask> {
    if total == 0 || task_count == 0 { return Vec::new(); }
    let per = total.div_ceil(task_count);
    (0..total).step_by(per).map(|begin| ParticleTask {
        begin, end: (begin + per).min(total), ..Default::default() }).collect()
}
pub const PARTICLE_COLLISION_MAX_COLLISIONS: usize = 10;
#[derive(Clone, Debug, Default)]
pub struct ParticleCollisionElement {
    pub x0: [f32; 3], pub x1: [f32; 3], pub x2: [f32; 3], pub p: [f32; 3],
    pub nor: [f32; 3], pub vel: [f32; 3], pub uv: [f32; 2],
    pub tot: i32, pub index: i32, pub inv_nor: bool, pub inside: bool,
}
#[derive(Clone, Debug, Default)]
pub struct ParticleCollision {
    pub has_current: bool, pub has_hit: bool, pub skip_count: usize,
    pub has_emitter: bool, pub f: f32, pub fac1: f32, pub fac2: f32,
    pub cfra: f32, pub old_cfra: f32, pub original_ray_length: f32,
    pub element: ParticleCollisionElement,
    pub total_time: f32, pub inv_total_time: f32, pub inv_timestep: f32,
}
impl ParticleCollision {
    pub fn can_collide(&self) -> bool { self.skip_count <= PARTICLE_COLLISION_MAX_COLLISIONS }
}
#[derive(Clone, Debug, Default)]
pub struct ParticleDrawData {
    pub cfra: f32, pub tot: i32, pub has_data: bool,
}
/// Interpolate a particle state along its hair/cache keys at `time`.
pub fn get_particle_on_path(keys: &[ParticleCacheKey], time: f32) -> Option<ParticleKey> {
    if keys.is_empty() { return None; }
    if time <= keys[0].time {
        let k = keys[0];
        return Some(ParticleKey { co: k.co, vel: k.vel, rot: k.rot, time: k.time, ..Default::default() });
    }
    for w in keys.windows(2) {
        if time <= w[1].time {
            let span = (w[1].time - w[0].time).max(1e-9);
            let t = (time - w[0].time) / span;
            let a = ParticleKey { co: w[0].co, vel: w[0].vel, rot: w[0].rot, time: w[0].time, ..Default::default() };
            let b = ParticleKey { co: w[1].co, vel: w[1].vel, rot: w[1].rot, time: w[1].time, ..Default::default() };
            return Some(a.interpolate(&b, t));
        }
    }
    let k = keys[keys.len() - 1];
    Some(ParticleKey { co: k.co, vel: k.vel, rot: k.rot, time: k.time, ..Default::default() })
}
/// Barycentric interpolation of a value from triangle verts.
pub fn particle_value_from_verts(values: [f32; 3], weights: [f32; 3]) -> f32 {
    values[0] * weights[0] + values[1] * weights[1] + values[2] * weights[2]
}
pub fn interpolate_uv(uvs: [[f32; 2]; 3], weights: [f32; 3]) -> [f32; 2] {
    [particle_value_from_verts([uvs[0][0], uvs[1][0], uvs[2][0]], weights),
     particle_value_from_verts([uvs[0][1], uvs[1][1], uvs[2][1]], weights)]
}
#[cfg(test)]
mod tests { use super::*; #[test] fn particle_helpers() {
    let mut psys = ParticleSystem::new("Hair");
    psys.particles.push(ParticleData::default());
    psys.settings.child_count = 10;
    assert_eq!(psys.get_tot_child(false), 10);
    assert!((0.0..1.0).contains(&psys.frand(3)));
    assert_eq!(psys_tasks_create(10, 3).iter().map(|t| t.len()).sum::<usize>(), 10);
    let keys = vec![ParticleCacheKey { time: 0.0, ..Default::default() },
                    ParticleCacheKey { co: [2.0, 0.0, 0.0], time: 2.0, ..Default::default() }];
    assert_eq!(get_particle_on_path(&keys, 1.0).unwrap().co[0], 1.0);
} }
