//! Fast marching interface (`fastmarch.h`): heap entries, value transport,
//! and the `FastMarch` solver shell used for level-set redistancing and
//! velocity extrapolation.
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/fastmarch.h";
pub const ORIGINAL_LINES: u32 = 241;
pub const STATUS: &str = "written";
use std::cmp::Ordering;
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i {
    pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } }
    pub fn volume(&self) -> usize {
        (self.x.max(0) as usize) * (self.y.max(0) as usize) * (self.z.max(0) as usize)
    }
    pub fn is_3d(&self) -> bool { self.z > 1 }
}
impl std::ops::Add for Vec3i {
    type Output = Self;
    fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y, self.z + o.z) }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
impl Vec3 {
    pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } }
    pub fn scale(self, s: Real) -> Self { Self::new(self.x * s, self.y * s, self.z * s) }
}
impl std::ops::Add for Vec3 {
    type Output = Self;
    fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y, self.z + o.z) }
}
/// Cell classification the marcher consults (subset of upstream flag bits).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellKind { Fluid, Empty, Obstacle, Outflow, Inflow }
/// March direction (upstream template parameter `TDIR`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarchDir { Outward, Inward }
impl MarchDir {
    /// Sign applied to distances: outward grows positive phi, inward negative.
    pub fn sign(&self) -> Real {
        match self { MarchDir::Outward => 1.0, MarchDir::Inward => -1.0 }
    }
}
/// Heap entry marching away from the interface (upstream `FmHeapEntryOut`):
/// smallest tentative distance pops first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FmHeapEntryOut { pub dist: Real, pub pos: Vec3i, pub src: Vec3i }
impl Eq for FmHeapEntryOut {}
impl PartialOrd for FmHeapEntryOut {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) }
}
impl Ord for FmHeapEntryOut {
    fn cmp(&self, o: &Self) -> Ordering {
        o.dist.partial_cmp(&self.dist).unwrap_or(Ordering::Equal)
    }
}
/// Heap entry marching into the fluid (upstream `FmHeapEntryIn`): the
/// most-negative tentative distance pops first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FmHeapEntryIn { pub dist: Real, pub pos: Vec3i, pub src: Vec3i }
impl Eq for FmHeapEntryIn {}
impl PartialOrd for FmHeapEntryIn {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) }
}
impl Ord for FmHeapEntryIn {
    fn cmp(&self, o: &Self) -> Ordering {
        self.dist.partial_cmp(&o.dist).unwrap_or(Ordering::Equal)
    }
}
/// Value carried along the march (upstream `FmValueTransportScalar`):
/// extrapolates a scalar field into newly accepted cells.
#[derive(Clone, Debug, Default)]
pub struct FmValueTransportScalar { pub values: Vec<Real> }
impl FmValueTransportScalar {
    pub fn new(n: usize) -> Self { Self { values: vec![0.0; n] } }
    /// Weighted neighbour interpolation (upstream `fmInterpolateNeighbors`).
    pub fn interpolate(&self, samples: &[(usize, Real)]) -> Real {
        let (mut sum, mut wsum) = (0.0f32, 0.0f32);
        for &(idx, w) in samples {
            if let Some(&v) = self.values.get(idx) { sum += v * w; wsum += w; }
        }
        if wsum > 0.0 { sum / wsum } else { 0.0 }
    }
}
/// Vector twin (upstream `FmValueTransportVec3`).
#[derive(Clone, Debug, Default)]
pub struct FmValueTransportVec3 { pub values: Vec<Vec3> }
impl FmValueTransportVec3 {
    pub fn new(n: usize) -> Self { Self { values: vec![Vec3::default(); n] } }
    pub fn interpolate(&self, samples: &[(usize, Real)]) -> Vec3 {
        let (mut sum, mut wsum) = (Vec3::default(), 0.0f32);
        for &(idx, w) in samples {
            if let Some(&v) = self.values.get(idx) {
                sum = sum + v.scale(w);
                wsum += w;
            }
        }
        if wsum > 0.0 { sum.scale(1.0 / wsum) } else { Vec3::default() }
    }
}
/// Solver shell (upstream `FastMarch<COMP, TDIR>`): grid extent, march
/// direction, distance cap, and per-cell accepted state. The marching
/// loop itself lives in the fastmarch.cpp port.
#[derive(Clone, Debug)]
pub struct FastMarch {
    pub size: Vec3i,
    pub dir: MarchDir,
    pub max_dist: Real,
    pub accepted: Vec<bool>,
    pub dist: Vec<Real>,
}
impl FastMarch {
    pub fn new(size: Vec3i, dir: MarchDir, max_dist: Real) -> Self {
        let n = size.volume();
        Self { size, dir, max_dist, accepted: vec![false; n],
               dist: vec![Real::INFINITY * dir.sign(); n] }
    }
    pub fn lin_idx(&self, p: Vec3i) -> Option<usize> {
        if p.x < 0 || p.y < 0 || p.z < 0 || p.x >= self.size.x
            || p.y >= self.size.y || p.z >= self.size.z { return None; }
        Some((p.z as usize * self.size.y as usize + p.y as usize)
            * self.size.x as usize + p.x as usize)
    }
    pub fn vec_idx(&self, idx: usize) -> Vec3i {
        let sx = self.size.x.max(1) as usize;
        let sy = self.size.y.max(1) as usize;
        Vec3i::new((idx % sx) as i32, ((idx / sx) % sy) as i32,
                   (idx / (sx * sy)) as i32)
    }
    pub fn in_grid(&self, p: Vec3i) -> bool { self.lin_idx(p).is_some() }
    /// Six face neighbours inside the grid.
    pub fn neighbours(&self, p: Vec3i) -> Vec<Vec3i> {
        const D: [(i32, i32, i32); 6] =
            [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)];
        D.iter().map(|&(dx, dy, dz)| Vec3i::new(p.x + dx, p.y + dy, p.z + dz))
            .filter(|&q| self.in_grid(q)).collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BinaryHeap;
    #[test]
    fn heap_orders() {
        let mut h = BinaryHeap::new();
        h.push(FmHeapEntryOut { dist: 2.0, pos: Vec3i::default(), src: Vec3i::default() });
        h.push(FmHeapEntryOut { dist: 0.5, pos: Vec3i::default(), src: Vec3i::default() });
        assert_eq!(h.pop().unwrap().dist, 0.5);
        let mut h = BinaryHeap::new();
        h.push(FmHeapEntryIn { dist: -0.5, pos: Vec3i::default(), src: Vec3i::default() });
        h.push(FmHeapEntryIn { dist: -2.0, pos: Vec3i::default(), src: Vec3i::default() });
        assert_eq!(h.pop().unwrap().dist, -2.0);
    }
    #[test]
    fn transport_and_shell() {
        let mut t = FmValueTransportScalar::new(2);
        t.values = vec![0.0, 4.0];
        assert_eq!(t.interpolate(&[(0, 1.0), (1, 1.0)]), 2.0);
        let fm = FastMarch::new(Vec3i::new(4, 4, 1), MarchDir::Outward, 3.0);
        assert_eq!(fm.neighbours(Vec3i::new(0, 0, 0)).len(), 2);
        assert_eq!(fm.vec_idx(fm.lin_idx(Vec3i::new(1, 2, 0)).unwrap()),
                   Vec3i::new(1, 2, 0));
    }
}
