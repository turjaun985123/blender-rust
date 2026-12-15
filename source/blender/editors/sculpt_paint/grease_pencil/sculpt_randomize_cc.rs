//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/sculpt_randomize.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/sculpt_randomize.cc";
pub const ORIGINAL_LINES: u32 = 199;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 { pub x: f32, pub y: f32 }
impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}
    pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}
    pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}
    pub fn length(self)->f32{(self.x*self.x+self.y*self.y).sqrt()}
    pub fn distance(self,o:Self)->f32{self.sub(o).length()}
    pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y}
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
    pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
    pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
    pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
    pub fn length(self)->f32{(self.x*self.x+self.y*self.y+self.z*self.z).sqrt()}
}
pub const GRAIN_SIZE: usize = 4096;
/// Screen delta -> layer-space delta stand-in (identity in XY).
pub fn project_delta(delta: Vec2) -> Vec3 { Vec3::new(delta.x, delta.y, 0.0) }

pub const APPLY_POSITION: u32 = 1 << 0;
pub const APPLY_STRENGTH: u32 = 1 << 1;
pub const APPLY_THICKNESS: u32 = 1 << 2;
pub const APPLY_UV: u32 = 1 << 3;

pub const SEED_POSITION: u32 = 5678;
pub const SEED_HANDLE_LEFT: u32 = 3621;
pub const SEED_HANDLE_RIGHT: u32 = 9754;
pub const SEED_ATTRIBUTE: u32 = 1212;
/// Deterministic hash to [0,1) stand-in for BLI_hash_int_01(hash_int_3d).
pub fn hash_rng(seed1: u32, seed2: u32, index: usize) -> f32 {
    let mut h = seed1 ^ seed2.wrapping_mul(0x9E3779B1) ^ (index as u32).wrapping_mul(0x85EBCA6B);
    h ^= h >> 13; h = h.wrapping_mul(0xC2B2AE35); h ^= h >> 16;
    (h >> 8) as f32 / (1u32 << 24) as f32
}
pub fn noise(seed: u32, stream: u32, index: usize) -> f32 {
    2.0 * hash_rng(seed, stream, index) - 1.0
}
#[derive(Clone, Debug, Default)]
pub struct RandomizeOperation { pub prev: Vec2, pub seed_counter: u32 }
impl RandomizeOperation {
    pub fn new() -> Self { Self::default() }
    pub fn unique_seed(&mut self) -> u32 {
        self.seed_counter = self.seed_counter.wrapping_add(0x9E3779B9);
        self.seed_counter
    }
    pub fn on_stroke_begin(&mut self, mouse: Vec2) { self.prev = mouse; }
    pub fn on_stroke_done(&mut self) {}
    /// Jitter perpendicular to mouse movement; attributes per mode flags.
    #[allow(clippy::too_many_arguments)]
    pub fn on_stroke_extended(&mut self, mode_flag: u32, mouse: Vec2,
        positions: &mut [Vec3], influences: &[f32], mask: &[usize],
        handles_left: &mut [Vec3], influences_left: &[f32],
        handles_right: &mut [Vec3], influences_right: &[f32],
        opacities: &mut [f32], radii: &mut [f32], rotations: &mut [f32]) -> bool {
        let seed = self.unique_seed();
        let delta = mouse.sub(self.prev);
        let len = delta.length();
        let sideways = if len > 0.0 { Vec2::new(-delta.y / len, delta.x / len) }
                       else { Vec2::new(0.0, 1.0) };
        let mut changed = false;
        if mode_flag & APPLY_POSITION != 0 {
            for &i in mask {
                if i < positions.len() && i < influences.len() && influences[i] > 0.0 {
                    let n = noise(seed, SEED_POSITION, i);
                    positions[i] = positions[i]
                        .add(project_delta(sideways.scale(influences[i] * n)));
                }
                if i < handles_left.len() && i < influences_left.len() {
                    let n = noise(seed, SEED_HANDLE_LEFT, i);
                    handles_left[i] = handles_left[i]
                        .add(project_delta(sideways.scale(influences_left[i] * n)));
                }
                if i < handles_right.len() && i < influences_right.len() {
                    let n = noise(seed, SEED_HANDLE_RIGHT, i);
                    handles_right[i] = handles_right[i]
                        .add(project_delta(sideways.scale(influences_right[i] * n)));
                }
            }
            changed = true;
        }
        for &i in mask {
            if i >= influences.len() || influences[i] <= 0.0 { continue; }
            let n = noise(seed, SEED_ATTRIBUTE, i);
            if mode_flag & APPLY_STRENGTH != 0 && i < opacities.len() {
                opacities[i] = (opacities[i] + influences[i] * n).clamp(0.0, 1.0);
                changed = true;
            }
            if mode_flag & APPLY_THICKNESS != 0 && i < radii.len() {
                radii[i] = (radii[i] + influences[i] * n * 0.001).max(0.0);
                changed = true;
            }
            if mode_flag & APPLY_UV != 0 && i < rotations.len() {
                let half_pi = std::f32::consts::FRAC_PI_2;
                rotations[i] = (rotations[i] + influences[i] * n).clamp(-half_pi, half_pi);
                changed = true;
            }
        }
        self.prev = mouse;
        changed
    }
}
pub fn new_randomize_operation() -> RandomizeOperation { RandomizeOperation::new() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn hash_range_and_clamps() {
        for i in 0..100 { let v = hash_rng(1, 5678, i); assert!((0.0..1.0).contains(&v)); }
        let mut op = new_randomize_operation();
        let mut o = vec![0.5]; let mut r = vec![0.0]; let mut rot = vec![0.0];
        op.on_stroke_extended(APPLY_STRENGTH|APPLY_THICKNESS|APPLY_UV, Vec2::new(1.0,0.0),
            &mut [], &[10.0], &[0], &mut [], &[], &mut [], &[], &mut o, &mut r, &mut rot);
        assert!((0.0..=1.0).contains(&o[0])); assert!(r[0] >= 0.0);
        assert!(rot[0].abs() <= std::f32::consts::FRAC_PI_2);
    } }
