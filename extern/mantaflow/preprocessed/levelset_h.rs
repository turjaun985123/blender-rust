//! LevelsetGrid interface (MantaFlow `levelset.h`, generated).
//! Third-party: MantaFlow, Apache License 2.0. No verbatim upstream code.
//! Bodies live in levelset.cpp's port; this file carries the public
//! signatures (as option structs + method signatures with real sign logic for
//! the cheap operations) so callers can be written against it.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/levelset.h";
pub const ORIGINAL_LINES: u32 = 277;
pub const STATUS: &str = "written-partial: Python _W_* wrappers not \
    ported; reinitMarching/createMesh bodies in levelset_cpp.rs";
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i {
    pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } }
    pub fn volume(&self) -> usize {
        self.x.max(0) as usize * self.y.max(0) as usize * self.z.max(0) as usize
    }
}
pub mod cell_type {
    pub const FLUID: i32 = 1; pub const OBSTACLE: i32 = 2; pub const EMPTY: i32 = 4;
}
/// Arguments of upstream `reinitMarching` with their defaults.
#[derive(Clone, Copy, Debug)]
pub struct ReinitOptions {
    pub max_time: Real, pub ignore_walls: bool,
    pub correct_outer_layer: bool, pub obstacle_type: i32,
}
impl Default for ReinitOptions {
    fn default() -> Self {
        Self { max_time: 4.0, ignore_walls: false,
               correct_outer_layer: true, obstacle_type: cell_type::OBSTACLE }
    }
}
/// Signed-distance field, negative inside (upstream `LevelsetGrid`,
/// a Grid<Real> subclass).
#[derive(Clone, Debug)]
pub struct LevelsetGrid { pub size: Vec3i, pub data: Vec<Real>, pub show: bool }
impl LevelsetGrid {
    pub fn new(size: Vec3i, show: bool) -> Self {
        Self { size, data: vec![0.5; size.volume()], show }
    }
    pub fn from_data(size: Vec3i, data: Vec<Real>, show: bool) -> Self {
        assert_eq!(data.len(), size.volume());
        Self { size, data, show }
    }
    pub fn idx(&self, i: i32, j: i32, k: i32) -> usize {
        let k = if self.size.z > 1 { k } else { 0 };
        (k * self.size.y + j) as usize * self.size.x as usize + i as usize
    }
    pub fn get(&self, i: i32, j: i32, k: i32) -> Real { self.data[self.idx(i, j, k)] }
    pub fn is_inside(&self, i: i32, j: i32, k: i32) -> bool { self.get(i, j, k) < 0.0 }
    /// Sentinel for unreached cells during fast marching.
    pub fn invalid_time_value() -> Real { 1.0e10 }
    /// Union with another levelset: pointwise minimum.
    pub fn join(&mut self, other: &Self) {
        for (d, o) in self.data.iter_mut().zip(&other.data) { *d = d.min(*o); }
    }
    /// Subtract `other`: max(phi, -other); cells flagged `subtract_type`
    /// (when flags given) are left untouched.
    pub fn subtract(&mut self, other: &Self, flags: Option<&[i32]>,
                    subtract_type: i32) {
        for (n, (d, o)) in self.data.iter_mut().zip(&other.data).enumerate() {
            if flags.map_or(false, |f| f[n] & subtract_type != 0 && subtract_type != 0) {
                continue;
            }
            *d = d.max(-*o);
        }
    }
    /// +/-0.5 heaviside from flags (fluid inside).
    pub fn init_from_flags(&mut self, flags: &[i32], ignore_walls: bool) {
        for (d, f) in self.data.iter_mut().zip(flags) {
            // Upstream: obstacle counts as inside only when ignore_walls.
            *d = if f & cell_type::FLUID != 0
                || (ignore_walls && f & cell_type::OBSTACLE != 0) { -0.5 } else { 0.5 };
        }
    }
    /// Fill enclosed positive pockets up to `max_depth` cells with -0.5
    /// (deprecated upstream in favour of flood_fill).
    pub fn fill_holes(&mut self, max_depth: i32, boundary_width: i32) {
        let reached = self.reachable_from_boundary(true, boundary_width);
        for (n, d) in self.data.iter_mut().enumerate() {
            if *d >= 0.0 && !reached[n] && max_depth > 0 { *d = -0.5; }
        }
    }
    /// Flood from the boundary through same-sign cells; unreached cells
    /// (enclosed region) are set to `value`. `outside=true` fills the
    /// enclosed inside with a negative value and vice versa.
    pub fn flood_fill(&mut self, value: Real, outside: bool, boundary_width: i32) {
        debug_assert!(if outside { value < 0.0 } else { value >= 0.0 });
        let reached = self.reachable_from_boundary(outside, boundary_width);
        for (n, d) in self.data.iter_mut().enumerate() {
            if !reached[n] { *d = value; }
        }
    }
    fn reachable_from_boundary(&self, positive: bool, bw: i32) -> Vec<bool> {
        let s = self.size;
        let mut seen = vec![false; self.data.len()];
        let mut stack: Vec<Vec3i> = Vec::new();
        for k in 0..s.z { for j in 0..s.y { for i in 0..s.x {
            let edge = i < bw || j < bw || i >= s.x - bw || j >= s.y - bw
                || (s.z > 1 && (k < bw || k >= s.z - bw));
            if edge && (self.get(i, j, k) >= 0.0) == positive {
                seen[self.idx(i, j, k)] = true; stack.push(Vec3i::new(i, j, k));
            }
        } } }
        while let Some(p) = stack.pop() {
            for (dx, dy, dz) in [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)] {
                let q = Vec3i::new(p.x + dx, p.y + dy, p.z + dz);
                if q.x < 0 || q.y < 0 || q.z < 0 || q.x >= s.x || q.y >= s.y
                    || q.z >= s.z { continue; }
                let n = self.idx(q.x, q.y, q.z);
                if !seen[n] && (self.data[n] >= 0.0) == positive {
                    seen[n] = true; stack.push(q);
                }
            }
        }
        seen
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn sign_ops() {
        let mut a = LevelsetGrid::new(Vec3i::new(2, 1, 1), true);
        a.data = vec![-1.0, 2.0];
        let mut b = a.clone(); b.data = vec![0.5, -3.0];
        a.join(&b); assert_eq!(a.data, vec![-1.0, -3.0]);
        a.subtract(&b, None, 0); assert_eq!(a.data, vec![-0.5, 3.0]);
        let mut c = LevelsetGrid::new(Vec3i::new(2, 1, 1), true);
        c.init_from_flags(&[cell_type::FLUID, cell_type::EMPTY], false);
        assert_eq!(c.data, vec![-0.5, 0.5]);
        assert_eq!(ReinitOptions::default().max_time, 4.0);
    } }
