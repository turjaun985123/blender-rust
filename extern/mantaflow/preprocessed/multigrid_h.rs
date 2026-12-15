//! Multigrid pressure solver interface (MantaFlow `multigrid.h`).
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE);
//! solver after Dick et al., IEEE TVCG 2015. No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/multigrid.h";
pub const ORIGINAL_LINES: u32 = 186;
pub const STATUS: &str = "written";
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i {
    pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } }
    pub fn volume(&self) -> usize {
        (self.x.max(0) as usize) * (self.y.max(0) as usize) * (self.z.max(0) as usize)
    }
    pub fn is_3d(&self) -> bool { self.z > 1 }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum VertexType { Interior = 0, Dirichlet = 1, Neumann = 2, Inactive = 3, Coarse = 4, Fine = 5 }
/// One interpolation path fine->coarse (upstream `CoarseningPath`).
#[derive(Clone, Copy, Debug, Default)]
pub struct CoarseningPath {
    pub u: Vec3i, pub w: Vec3i, pub n: Vec3i,
    pub sc: i32, pub sf: i32, pub rw: Real, pub iw: Real, pub in_u_stencil: bool,
}
/// One hierarchy level: regular grid, symmetric 7-point operator stored as
/// centre + three positive-direction coefficients.
#[derive(Clone, Debug)]
pub struct MgLevel {
    pub size: Vec3i,
    pub a0: Vec<Real>, pub ai: Vec<Real>, pub aj: Vec<Real>, pub ak: Vec<Real>,
    pub rhs: Vec<Real>, pub x: Vec<Real>, pub residual: Vec<Real>,
    pub vertex: Vec<VertexType>,
}
impl MgLevel {
    pub fn new(size: Vec3i) -> Self {
        let n = size.volume();
        Self { size, a0: vec![0.0; n], ai: vec![0.0; n], aj: vec![0.0; n],
               ak: vec![0.0; n], rhs: vec![0.0; n], x: vec![0.0; n],
               residual: vec![0.0; n], vertex: vec![VertexType::Interior; n] }
    }
    pub fn lin_idx(&self, v: Vec3i) -> Option<usize> {
        if v.x < 0 || v.y < 0 || v.z < 0 || v.x >= self.size.x
            || v.y >= self.size.y || v.z >= self.size.z { return None; }
        Some((v.z as usize * self.size.y as usize + v.y as usize)
             * self.size.x as usize + v.x as usize)
    }
    pub fn vec_idx(&self, idx: usize) -> Vec3i {
        let sx = self.size.x.max(1) as usize;
        let sy = self.size.y.max(1) as usize;
        Vec3i::new((idx % sx) as i32, ((idx / sx) % sy) as i32, (idx / (sx * sy)) as i32)
    }
    pub fn in_grid(&self, v: Vec3i) -> bool { self.lin_idx(v).is_some() }
    pub fn apply_at(&self, v: Vec3i) -> Real {
        let Some(i) = self.lin_idx(v) else { return 0.0 };
        let mut s = self.a0[i] * self.x[i];
        let dirs: [(i32,i32,i32,&Vec<Real>); 6] = [
            (1,0,0,&self.ai),(-1,0,0,&self.ai),(0,1,0,&self.aj),
            (0,-1,0,&self.aj),(0,0,1,&self.ak),(0,0,-1,&self.ak)];
        for (dx, dy, dz, coeff) in dirs {
            if let Some(j) = self.lin_idx(Vec3i::new(v.x+dx, v.y+dy, v.z+dz)) {
                let c = if dx + dy + dz > 0 { coeff[i] } else { coeff[j] };
                s += c * self.x[j];
            }
        }
        s
    }
}
/// Multigrid solver state (upstream `GridMg`).
#[derive(Clone, Debug)]
pub struct GridMg {
    pub levels: Vec<MgLevel>,
    pub num_pre_smooth: i32, pub num_post_smooth: i32,
    pub coarsest_level_accuracy: Real, pub trivial_equation_scale: Real,
    pub is_3d: bool, pub dim: i32, a_set: bool, rhs_set: bool,
}
impl GridMg {
    pub fn new(grid_size: Vec3i) -> Self {
        let mut levels = Vec::new();
        let mut s = grid_size;
        loop {
            levels.push(MgLevel::new(s));
            let next = Vec3i::new((s.x + 1) / 2, (s.y + 1) / 2,
                                  if s.z > 1 { (s.z + 1) / 2 } else { 1 });
            if next.x < 2 || next.y < 2 || next == s || levels.len() >= 12 { break; }
            s = next;
        }
        Self { is_3d: grid_size.is_3d(), dim: if grid_size.is_3d() { 3 } else { 2 },
               levels, num_pre_smooth: 2, num_post_smooth: 2,
               coarsest_level_accuracy: 1e-4, trivial_equation_scale: 1.0,
               a_set: false, rhs_set: false }
    }
    pub fn is_a_set(&self) -> bool { self.a_set }
    pub fn is_rhs_set(&self) -> bool { self.rhs_set }
    pub fn mark_a_set(&mut self) { self.a_set = true; }
    pub fn mark_rhs_set(&mut self) { self.rhs_set = true; }
    pub fn set_smoothing(&mut self, pre: i32, post: i32) {
        self.num_pre_smooth = pre.max(0); self.num_post_smooth = post.max(0);
    }
    pub fn set_coarsest_level_accuracy(&mut self, a: Real) {
        self.coarsest_level_accuracy = a.abs().max(1e-12);
    }
    pub fn set_trivial_equation_scale(&mut self, s: Real) { self.trivial_equation_scale = s; }
    pub fn num_levels(&self) -> usize { self.levels.len() }
    pub fn vec_idx(&self, v: usize, level: usize) -> Vec3i {
        self.levels.get(level).map(|l| l.vec_idx(v)).unwrap_or_default()
    }
    pub fn lin_idx(&self, v: Vec3i, level: usize) -> Option<usize> {
        self.levels.get(level).and_then(|l| l.lin_idx(v))
    }
    pub fn in_grid(&self, v: Vec3i, level: usize) -> bool { self.lin_idx(v, level).is_some() }
    /// (row-sum non-zero, equation trivial i.e. diagonal only)
    pub fn analyze_stencil(&self, level: usize, idx: usize) -> (bool, bool) {
        let Some(l) = self.levels.get(level) else { return (false, true) };
        if idx >= l.a0.len() { return (false, true); }
        let off = l.ai[idx].abs() + l.aj[idx].abs() + l.ak[idx].abs();
        let sum = l.a0[idx] + l.ai[idx] + l.aj[idx] + l.ak[idx];
        (sum.abs() > 1e-12, off <= 1e-12)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn hierarchy_halves() {
        let mg = GridMg::new(Vec3i::new(64, 32, 1));
        assert_eq!(mg.levels[0].size, Vec3i::new(64, 32, 1));
        assert!(mg.num_levels() >= 4); assert_eq!(mg.dim, 2);
    }
    #[test] fn idx_roundtrip() {
        let l = MgLevel::new(Vec3i::new(4, 3, 2));
        for i in 0..l.a0.len() { assert_eq!(l.lin_idx(l.vec_idx(i)), Some(i)); }
        assert_eq!(l.lin_idx(Vec3i::new(4, 0, 0)), None);
    }
    #[test] fn trivial_stencil() {
        let mut mg = GridMg::new(Vec3i::new(4, 4, 1));
        mg.levels[0].a0[0] = 1.0;
        assert_eq!(mg.analyze_stencil(0, 0), (true, true));
    }
}
