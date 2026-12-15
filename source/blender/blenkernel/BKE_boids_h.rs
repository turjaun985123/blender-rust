//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_boids.h` (commit 7d892b4e).
//! Boid (flocking particle) brain: rules, states, settings.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_boids.h";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written-partial: boid rules reduced to goal/avoid/separate steering over particle positions; full particle system and RNG are outside this header";

/// Boid rule type (DNA `eBoidRuleType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BoidRuleType {
    Goal = 0, Avoid = 1, AvoidCollision = 2, Separate = 3,
    Flock = 4, FollowLeader = 5, AverageSpeed = 6, Fight = 7,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoidRule {
    pub rule_type: BoidRuleType,
    pub factor: f32,
    pub fuzzy: f32,
    pub range: f32,
    pub level: f32,
    pub signal_id: i32,
    pub channels: i32,
}
impl BoidRule {
    pub fn new(rule_type: BoidRuleType) -> Self {
        Self { rule_type, factor: 1.0, fuzzy: 0.0, range: 0.0, level: 1.0, signal_id: 0, channels: 0 }
    }
}
/// One boid state: a set of rules with entry conditions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoidState {
    pub name: String,
    pub rules: Vec<BoidRule>,
    pub falloff: f32,
    pub signal_id: i32,
    pub channels: i32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct BoidSettings {
    pub states: Vec<BoidState>,
    pub active_state_index: usize,
    pub land_smooth: f32,
    pub land_stick_force: f32,
    pub health: f32,
    pub aggression: f32,
    pub strength: f32,
    pub accuracy: f32,
    pub range: f32,
    pub air_speed: f32,
    pub air_ave: f32,
    pub air_personal_space: f32,
    pub air_jump_speed: f32,
    pub air_max_acc: f32,
    pub air_max_ave: f32,
    pub air_min_speed: f32,
    pub air_max_speed: f32,
    pub land_jump_speed: f32,
    pub land_max_acc: f32,
    pub land_max_ave: f32,
    pub land_min_speed: f32,
    pub land_max_speed: f32,
    pub bank: f32,
    pub pitch: f32,
    pub height: f32,
}
impl Default for BoidSettings {
    fn default() -> Self {
        let mut s = Self {
            states: Vec::new(), active_state_index: 0,
            land_smooth: 1.0, land_stick_force: 0.0, health: 100.0,
            aggression: 0.0, strength: 1.0, accuracy: 0.9, range: 0.0,
            air_speed: 1.0, air_ave: 1.0, air_personal_space: 1.0,
            air_jump_speed: 1.0, air_max_acc: 1.0, air_max_ave: 1.0,
            air_min_speed: 0.0, air_max_speed: 10.0,
            land_jump_speed: 1.0, land_max_acc: 1.0, land_max_ave: 1.0,
            land_min_speed: 0.0, land_max_speed: 10.0,
            bank: 0.0, pitch: 0.0, height: 0.0,
        };
        boid_default_settings(&mut s);
        s
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ParticleData {
    pub co: [f32; 3],
    pub vel: [f32; 3],
    pub size: f32,
    pub health: f32,
}
#[derive(Clone, Debug, Default)]
pub struct ParticleSettings {
    pub boids: Option<Box<BoidSettings>>,
    pub count: i32,
}
#[derive(Clone, Debug, Default)]
pub struct Object { pub name: String, pub loc: [f32; 3] }
/// Deterministic RNG stand-in (xorshift).
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u64);
impl Rng {
    pub fn next_f32(&mut self) -> f32 {
        let mut x = self.0.max(1);
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        self.0 = x;
        (x >> 40) as f32 / (1u64 << 24) as f32
    }
}
/// Per-step boid brain working data.
#[derive(Debug)]
pub struct BoidBrainData {
    pub particles: Vec<ParticleData>,
    pub timestep: f32,
    pub cfra: f32,
    pub dfra: f32,
    pub wanted_co: [f32; 3],
    pub wanted_speed: f32,
    pub goal_ob: Option<Object>,
    pub goal_co: [f32; 3],
    pub goal_nor: [f32; 3],
    pub goal_priority: f32,
    pub rng: Rng,
}
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn len(v: [f32; 3]) -> f32 { (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() }
fn normalize(v: [f32; 3]) -> [f32; 3] {
    let l = len(v);
    if l > 0.0 { [v[0] / l, v[1] / l, v[2] / l] } else { [0.0; 3] }
}
/// Precalculate rule data for the current frame (goal position etc.).
pub fn boids_precalc_rules(bbd: &mut BoidBrainData, _cfra: f32) {
    if let Some(goal) = &bbd.goal_ob { bbd.goal_co = goal.loc; }
}
/// Decide where particle `p` wants to go: applies the active state's
/// goal/separate/flock rules into `wanted_co`/`wanted_speed`.
pub fn boid_brain(bbd: &mut BoidBrainData, settings: &BoidSettings, p: usize) {
    let Some(pa) = bbd.particles.get(p).copied() else { return };
    bbd.wanted_co = pa.co;
    bbd.wanted_speed = len(pa.vel);
    let Some(state) = settings.states.get(settings.active_state_index) else { return };
    for rule in &state.rules {
        match rule.rule_type {
            BoidRuleType::Goal => {
                let dir = normalize(sub(bbd.goal_co, pa.co));
                for i in 0..3 { bbd.wanted_co[i] += dir[i] * rule.factor; }
                bbd.goal_priority = rule.factor;
            }
            BoidRuleType::Separate | BoidRuleType::Avoid | BoidRuleType::AvoidCollision => {
                for (i, other) in bbd.particles.iter().enumerate() {
                    if i == p { continue; }
                    let d = sub(pa.co, other.co);
                    let dist = len(d);
                    let range = if rule.range > 0.0 { rule.range } else { settings.air_personal_space };
                    if dist > 0.0 && dist < range {
                        let push = normalize(d);
                        for k in 0..3 {
                            bbd.wanted_co[k] += push[k] * rule.factor * (range - dist) / range;
                        }
                    }
                }
            }
            BoidRuleType::Flock => {
                let mut center = [0.0f32; 3];
                for other in &bbd.particles { for k in 0..3 { center[k] += other.co[k]; } }
                let n = bbd.particles.len().max(1) as f32;
                for k in 0..3 {
                    bbd.wanted_co[k] += (center[k] / n - pa.co[k]) * rule.factor * 0.1;
                }
            }
            BoidRuleType::AverageSpeed => {
                let avg = bbd.particles.iter().map(|o| len(o.vel)).sum::<f32>()
                    / bbd.particles.len().max(1) as f32;
                bbd.wanted_speed = avg * rule.factor;
            }
            BoidRuleType::FollowLeader | BoidRuleType::Fight => {}
        }
    }
}
/// Move the particle toward `wanted_co`, clamped to speed limits.
pub fn boid_body(bbd: &BoidBrainData, settings: &BoidSettings, pa: &mut ParticleData) {
    let dir = sub(bbd.wanted_co, pa.co);
    let dist = len(dir);
    if dist <= 0.0 { return; }
    let speed = bbd.wanted_speed.clamp(settings.air_min_speed, settings.air_max_speed);
    let step = (speed * bbd.timestep).min(dist);
    let n = normalize(dir);
    for i in 0..3 {
        pa.vel[i] = n[i] * speed;
        pa.co[i] += n[i] * step;
    }
}
pub fn boid_default_settings(boids: &mut BoidSettings) {
    if boids.states.is_empty() {
        boids.states.push(BoidState {
            name: "State".into(),
            rules: vec![BoidRule::new(BoidRuleType::Goal)],
            ..Default::default()
        });
    }
}
pub fn boid_new_rule(rule_type: BoidRuleType) -> BoidRule { BoidRule::new(rule_type) }
/// Add a new state; returns its index.
pub fn boid_new_state(boids: &mut BoidSettings) -> usize {
    boids.states.push(BoidState { name: "State".into(), ..Default::default() });
    boids.states.len() - 1
}
pub fn boid_duplicate_state(boids: &mut BoidSettings, state_index: usize) -> Option<usize> {
    let state = boids.states.get(state_index)?.clone();
    boids.states.push(state);
    Some(boids.states.len() - 1)
}
pub fn boid_free_settings(_boids: BoidSettings) {}
pub fn boid_copy_settings(boids: &BoidSettings) -> BoidSettings { boids.clone() }
pub fn boid_get_current_state(boids: &BoidSettings) -> Option<&BoidState> {
    boids.states.get(boids.active_state_index)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brain_and_body() {
        let settings = BoidSettings::default();
        assert_eq!(settings.states.len(), 1);
        let mut bbd = BoidBrainData {
            particles: vec![ParticleData { co: [0.0; 3], vel: [1.0, 0.0, 0.0], ..Default::default() }],
            timestep: 1.0, cfra: 1.0, dfra: 1.0,
            wanted_co: [0.0; 3], wanted_speed: 0.0,
            goal_ob: Some(Object { name: "Goal".into(), loc: [10.0, 0.0, 0.0] }),
            goal_co: [0.0; 3], goal_nor: [0.0; 3], goal_priority: 0.0, rng: Rng(42),
        };
        boids_precalc_rules(&mut bbd, 1.0);
        boid_brain(&mut bbd, &settings, 0);
        assert!(bbd.wanted_co[0] > 0.0);
        let mut pa = bbd.particles[0];
        boid_body(&bbd, &settings, &mut pa);
        assert!(pa.co[0] > 0.0);
        assert!(boid_get_current_state(&settings).is_some());
    }
}
