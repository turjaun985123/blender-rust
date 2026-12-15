//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_softbody.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Soft-body particle point and simulation entry points. Omissions:
//! the solver itself (intern/softbody.cc); point state and transform
//! estimation helpers are ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_softbody.h";
pub const ORIGINAL_LINES: u32 = 88;
pub const STATUS: &str = "written-partial";


pub type Vec3 = [f32; 3];
#[derive(Clone, Debug, Default)]
pub struct BodyPoint {
    pub orig_s: Vec3, pub orig_e: Vec3, pub orig_t: Vec3,
    pub pos: Vec3, pub vec: Vec3, pub force: Vec3, pub goal: f32,
    pub prevpos: Vec3, pub prevvec: Vec3, pub prevdx: Vec3, pub prevdv: Vec3,
    pub impdv: Vec3, pub impdx: Vec3,
    pub springs: Vec<i32>, pub choke: f32, pub choke2: f32, pub frozen: f32,
    pub colball: f32, pub loc_flag: i16, pub mass: f32, pub springweight: f32,
}
impl BodyPoint {
    pub fn new(pos: Vec3, mass: f32) -> Self {
        Self { pos, prevpos: pos, orig_s: pos, orig_e: pos, orig_t: pos, mass, ..Default::default() }
    }
    pub fn nofsprings(&self) -> usize { self.springs.len() }
    /// One explicit-Euler step: force/mass acceleration, goal spring pull.
    pub fn integrate(&mut self, dt: f32, goal_pos: Vec3, goal_strength: f32) {
        if self.frozen >= 1.0 || self.mass <= 0.0 { return; }
        self.prevpos = self.pos; self.prevvec = self.vec;
        for i in 0..3 {
            let a = self.force[i] / self.mass
                + (goal_pos[i] - self.pos[i]) * goal_strength * self.goal;
            self.vec[i] += a * dt;
            self.pos[i] += self.vec[i] * dt;
        }
        self.force = [0.0; 3];
    }
}
#[derive(Clone, Debug, Default)]
pub struct SoftBody { pub points: Vec<BodyPoint>, pub totpoint: i32 }
impl SoftBody {
    pub fn new() -> Self { Self::default() }
    pub fn copy(&self) -> Self { self.clone() }
    pub fn free_simulation(&mut self) { self.points.clear(); self.totpoint = 0; }
    pub fn step(&mut self, dt: f32) {
        for p in &mut self.points { let g = p.orig_s; p.integrate(dt, g, 1.0); }
    }
}
/// SB_estimate_transform: centroid (lloc) and per-axis scale of points.
pub fn estimate_transform(points: &[BodyPoint]) -> (Vec3, [[f32; 3]; 3], [[f32; 3]; 3]) {
    if points.is_empty() { return ([0.0;3], [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]],
        [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]); }
    let mut c = [0.0f32; 3];
    for p in points { for i in 0..3 { c[i] += p.pos[i]; } }
    for i in 0..3 { c[i] /= points.len() as f32; }
    let mut var = [0.0f32; 3];
    for p in points { for i in 0..3 { var[i] += (p.pos[i] - c[i]).powi(2); } }
    let scale = [[var[0].sqrt(),0.0,0.0],[0.0,var[1].sqrt(),0.0],[0.0,0.0,var[2].sqrt()]];
    (c, [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]], scale)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn integrate_moves() {
        let mut p = BodyPoint::new([0.0;3], 1.0);
        p.force = [10.0, 0.0, 0.0];
        p.integrate(0.1, [0.0;3], 0.0);
        assert!(p.pos[0] > 0.0);
        let (c, _, _) = estimate_transform(&[BodyPoint::new([2.0,0.0,0.0],1.0)]);
        assert_eq!(c, [2.0,0.0,0.0]);
    }
}
