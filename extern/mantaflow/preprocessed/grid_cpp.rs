//! Grid operations (MantaFlow `grid.cpp`, preprocessor-generated).
//! Third-party: MantaFlow, Apache License 2.0. No verbatim upstream code;
//! generated kernels become plain loops over the same data layouts.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/grid.cpp";
pub const ORIGINAL_LINES: u32 = 3462;
pub const STATUS: &str = "written-partial: Grid::load/save file format, \
    printGrid formatting, exact knResample* stencils, getDataPointer \
    Python glue not ported";
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i {
    pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } }
    pub fn volume(&self) -> usize {
        self.x.max(0) as usize * self.y.max(0) as usize * self.z.max(0) as usize
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
impl Vec3 {
    pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } }
    pub fn norm(self) -> Real { (self.x*self.x + self.y*self.y + self.z*self.z).sqrt() }
    pub fn comp(self, c: usize) -> Real { [self.x, self.y, self.z][c.min(2)] }
    pub fn set_comp(&mut self, c: usize, v: Real) {
        match c { 0 => self.x = v, 1 => self.y = v, _ => self.z = v }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum GridType { None = 0, Real = 1, Int = 2, Vec3 = 4, Mac = 8,
                    Levelset = 16, Flags = 32 }
/// Upstream `typeList<T>` specialisations.
pub fn grid_type_real() -> GridType { GridType::Real }
pub fn grid_type_int() -> GridType { GridType::Int }
pub fn grid_type_vec3() -> GridType { GridType::Vec3 }
#[derive(Clone, Debug)]
pub struct Grid<T> { pub size: Vec3i, pub data: Vec<T> }
impl<T: Copy + Default> Grid<T> {
    pub fn new(size: Vec3i) -> Self { Self { size, data: vec![T::default(); size.volume()] } }
    pub fn is_3d(&self) -> bool { self.size.z > 1 }
    pub fn idx(&self, i: i32, j: i32, k: i32) -> usize {
        let k = if self.is_3d() { k } else { 0 };
        (k * self.size.y + j) as usize * self.size.x as usize + i as usize
    }
    pub fn get(&self, i: i32, j: i32, k: i32) -> T { self.data[self.idx(i, j, k)] }
    pub fn set(&mut self, i: i32, j: i32, k: i32, v: T) {
        let n = self.idx(i, j, k); self.data[n] = v;
    }
    pub fn get_clamped(&self, i: i32, j: i32, k: i32) -> T {
        self.get(i.clamp(0, self.size.x - 1), j.clamp(0, self.size.y - 1),
                 k.clamp(0, self.size.z - 1))
    }
    pub fn clear(&mut self) { self.data.iter_mut().for_each(|v| *v = T::default()); }
    pub fn swap(&mut self, o: &mut Self) {
        std::mem::swap(&mut self.size, &mut o.size);
        std::mem::swap(&mut self.data, &mut o.data);
    }
    pub fn copy_from(&mut self, o: &Self) { self.data.copy_from_slice(&o.data); }
    pub fn set_const(&mut self, v: T) { self.data.iter_mut().for_each(|d| *d = v); }
    fn for_each_cell(&self, bnd: i32, mut f: impl FnMut(i32, i32, i32)) {
        let (z0, z1) = if self.is_3d() { (bnd, self.size.z - bnd) } else { (0, 1) };
        for k in z0..z1 { for j in bnd..self.size.y - bnd {
            for i in bnd..self.size.x - bnd { f(i, j, k); } } }
    }
}
impl Grid<Real> {
    pub fn get_max(&self) -> Real { self.data.iter().cloned().fold(Real::MIN, Real::max) }
    pub fn get_min(&self) -> Real { self.data.iter().cloned().fold(Real::MAX, Real::min) }
    pub fn get_max_abs(&self) -> Real {
        self.data.iter().map(|v| v.abs()).fold(0.0, Real::max)
    }
    pub fn add(&mut self, o: &Self) { zip(&mut self.data, &o.data, |a, b| a + b); }
    pub fn sub(&mut self, o: &Self) { zip(&mut self.data, &o.data, |a, b| a - b); }
    pub fn mult(&mut self, o: &Self) { zip(&mut self.data, &o.data, |a, b| a * b); }
    pub fn add_scaled(&mut self, o: &Self, f: Real) {
        for (d, v) in self.data.iter_mut().zip(&o.data) { *d += *v * f; }
    }
    pub fn add_const(&mut self, v: Real) { self.data.iter_mut().for_each(|d| *d += v); }
    pub fn mult_const(&mut self, v: Real) { self.data.iter_mut().for_each(|d| *d *= v); }
    pub fn safe_divide(&mut self, o: &Self) {
        for (d, v) in self.data.iter_mut().zip(&o.data) {
            *d = if v.abs() > 1e-12 { *d / *v } else { 0.0 };
        }
    }
    pub fn clamp(&mut self, lo: Real, hi: Real) {
        self.data.iter_mut().for_each(|d| *d = d.clamp(lo, hi));
    }
    /// Upstream `stomp`: zero values whose magnitude is below threshold.
    pub fn stomp(&mut self, threshold: Real) {
        self.data.iter_mut().for_each(|d| if d.abs() < threshold { *d = 0.0 });
    }
    /// Union of two levelsets (keep_max=false) or intersection (true).
    pub fn join(&mut self, o: &Self, keep_max: bool) {
        for (d, v) in self.data.iter_mut().zip(&o.data) {
            *d = if keep_max { d.max(*v) } else { d.min(*v) };
        }
    }
    pub fn get_l1(&self, bnd: i32) -> Real {
        let mut s = 0.0; self.for_each_cell(bnd, |i, j, k| s += self.get(i, j, k).abs()); s
    }
    pub fn get_l2(&self, bnd: i32) -> Real {
        let mut s = 0.0;
        self.for_each_cell(bnd, |i, j, k| { let v = self.get(i, j, k); s += v * v; });
        s.sqrt()
    }
    pub fn total_sum(&self, flags: Option<&Grid<i32>>, flag: i32) -> Real {
        self.data.iter().enumerate()
            .filter(|(n, _)| flags.map_or(true, |f| f.data[*n] & flag != 0))
            .map(|(_, v)| *v).sum()
    }
    /// Dirichlet boundary layer of width `bw` set to `value` (knSetBoundary).
    pub fn set_bound(&mut self, value: Real, bw: i32) {
        let s = self.size;
        for k in 0..s.z { for j in 0..s.y { for i in 0..s.x {
            if i < bw || j < bw || i >= s.x - bw || j >= s.y - bw
                || (self.is_3d() && (k < bw || k >= s.z - bw)) {
                self.set(i, j, k, value);
            }
        } } }
    }
    /// Neumann boundary: copy nearest interior value outward.
    pub fn set_bound_neumann(&mut self, bw: i32) {
        let s = self.size;
        for k in 0..s.z { for j in 0..s.y { for i in 0..s.x {
            let ci = i.clamp(bw, s.x - 1 - bw); let cj = j.clamp(bw, s.y - 1 - bw);
            let ck = if self.is_3d() { k.clamp(bw, s.z - 1 - bw) } else { 0 };
            if (ci, cj, ck) != (i, j, k) { let v = self.get(ci, cj, ck); self.set(i, j, k, v); }
        } } }
    }
    pub fn permute_axes(&self, axis: [usize; 3]) -> Self {
        let dims = [self.size.x, self.size.y, self.size.z];
        let mut out = Self::new(Vec3i::new(dims[axis[0]], dims[axis[1]], dims[axis[2]]));
        for k in 0..self.size.z { for j in 0..self.size.y { for i in 0..self.size.x {
            let c = [i, j, k];
            out.set(c[axis[0]], c[axis[1]], c[axis[2]], self.get(i, j, k));
        } } }
        out
    }
}
fn zip(a: &mut [Real], b: &[Real], f: impl Fn(Real, Real) -> Real) {
    for (d, v) in a.iter_mut().zip(b) { *d = f(*d, *v); }
}
impl Grid<i32> {
    pub fn get_max(&self) -> i32 { self.data.iter().cloned().max().unwrap_or(0) }
    pub fn get_min(&self) -> i32 { self.data.iter().cloned().min().unwrap_or(0) }
    pub fn join(&mut self, o: &Self, keep_max: bool) {
        for (d, v) in self.data.iter_mut().zip(&o.data) {
            *d = if keep_max { (*d).max(*v) } else { (*d).min(*v) };
        }
    }
    /// knCountCells: cells carrying `flag` (optionally weighted by mask).
    pub fn count_cells(&self, flag: i32, bnd: i32, mask: Option<&Grid<Real>>) -> Real {
        let mut n = 0.0;
        self.for_each_cell(bnd, |i, j, k| {
            if self.get(i, j, k) & flag != 0 {
                n += mask.map_or(1.0, |m| m.get(i, j, k));
            }
        });
        n
    }
    pub fn count_fluid_cells(&self, fluid_flag: i32) -> usize {
        self.data.iter().filter(|v| **v & fluid_flag != 0).count()
    }
    pub fn fill_grid(&mut self, value: i32) { self.set_const(value); }
    /// knMarkIsolatedFluidCell: fluid cells with no fluid neighbour become
    /// `mark` (typically empty), preventing isolated pressure islands.
    pub fn mark_isolated_fluid(&mut self, fluid: i32, mark: i32) {
        let old = self.clone();
        let s = self.size;
        for k in 0..s.z { for j in 0..s.y { for i in 0..s.x {
            if old.get(i, j, k) & fluid == 0 { continue; }
            let dirs = [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)];
            let any = dirs.iter().any(|(dx, dy, dz)| {
                let (x, y, z) = (i + dx, j + dy, k + dz);
                x >= 0 && y >= 0 && z >= 0 && x < s.x && y < s.y && z < s.z
                    && old.get(x, y, z) & fluid != 0
            });
            if !any { self.set(i, j, k, mark); }
        } } }
    }
    /// updateFromLevelset: inside (phi<0) becomes fluid, outside empty,
    /// obstacle cells are preserved.
    pub fn update_from_levelset(&mut self, phi: &Grid<Real>,
                                fluid: i32, empty: i32, obstacle: i32) {
        for (d, p) in self.data.iter_mut().zip(&phi.data) {
            if *d & obstacle == 0 { *d = if *p < 0.0 { fluid } else { empty }; }
        }
    }
    /// initDomain/initBoundaries: wall band of width `bw` gets `wall_type`
    /// per face (types order: -x,+x,-y,+y,-z,+z; 0 leaves cells alone),
    /// interior keeps its value. Returns wall distance field phiWalls.
    pub fn init_boundaries(&mut self, bw: i32, types: [i32; 6]) -> Grid<Real> {
        let s = self.size;
        let mut phi = Grid::new(s);
        for k in 0..s.z { for j in 0..s.y { for i in 0..s.x {
            let d = [i, s.x - 1 - i, j, s.y - 1 - j, k, s.z - 1 - k];
            let face = (0..6).min_by_key(|f| d[*f]).unwrap_or(0);
            phi.set(i, j, k, d[face] as Real - bw as Real + 0.5);
            if d[face] < bw && types[face] != 0 { self.set(i, j, k, types[face]); }
        } } }
        phi
    }
}
impl Grid<Vec3> {
    pub fn get_max(&self) -> Real { self.data.iter().map(|v| v.norm()).fold(0.0, Real::max) }
    pub fn get_min(&self) -> Real {
        self.data.iter().map(|v| v.norm()).fold(Real::MAX, Real::min)
    }
    pub fn join(&mut self, o: &Self, keep_max: bool) {
        for (d, v) in self.data.iter_mut().zip(&o.data) {
            let take = if keep_max { v.norm() > d.norm() } else { v.norm() < d.norm() };
            if take { *d = *v; }
        }
    }
    pub fn stomp(&mut self, threshold: Real) {
        self.data.iter_mut().for_each(|d| if d.norm() < threshold { *d = Vec3::default() });
    }
    /// knResetUvGrid: zero the z component (2D velocity cleanup).
    pub fn reset_uv(&mut self) { self.data.iter_mut().for_each(|d| d.z = 0.0); }
    pub fn get_component(&self, comp: usize) -> Grid<Real> {
        let mut out = Grid::new(self.size);
        for (d, v) in out.data.iter_mut().zip(&self.data) { *d = v.comp(comp); }
        out
    }
    pub fn set_component(&mut self, comp: usize, src: &Grid<Real>) {
        for (d, v) in self.data.iter_mut().zip(&src.data) { d.set_comp(comp, *v); }
    }
    /// MAC boundary: boundary faces get `value`; with normal_only only the
    /// wall-normal component is overwritten (knSetBoundaryMAC/Norm).
    pub fn set_bound_mac(&mut self, value: Vec3, bw: i32, normal_only: bool) {
        let s = self.size;
        for k in 0..s.z { for j in 0..s.y { for i in 0..s.x {
            let faces = [(i < bw, 0), (i >= s.x - bw, 0), (j < bw, 1),
                         (j >= s.y - bw, 1),
                         (self.is_3d() && k < bw, 2),
                         (self.is_3d() && k >= s.z - bw, 2)];
            for (hit, comp) in faces {
                if hit {
                    if normal_only {
                        let mut v = self.get(i, j, k);
                        v.set_comp(comp, value.comp(comp));
                        self.set(i, j, k, v);
                    } else { self.set(i, j, k, value); }
                }
            }
        } } }
    }
}
/// knCopyMacToVec3: face velocities averaged to cell centres.
pub fn copy_mac_to_vec3(mac: &Grid<Vec3>) -> Grid<Vec3> {
    let mut out = Grid::new(mac.size);
    let s = mac.size;
    for k in 0..s.z { for j in 0..s.y { for i in 0..s.x {
        let c = mac.get(i, j, k);
        out.set(i, j, k, Vec3::new(
            0.5 * (c.x + mac.get_clamped(i + 1, j, k).x),
            0.5 * (c.y + mac.get_clamped(i, j + 1, k).y),
            0.5 * (c.z + mac.get_clamped(i, j, k + 1).z)));
    } } }
    out
}
/// Inverse of copy_mac_to_vec3 (knResampleVec3ToMac, centred stencil).
pub fn copy_vec3_to_mac(centered: &Grid<Vec3>) -> Grid<Vec3> {
    let mut out = Grid::new(centered.size);
    let s = centered.size;
    for k in 0..s.z { for j in 0..s.y { for i in 0..s.x {
        let c = centered.get(i, j, k);
        out.set(i, j, k, Vec3::new(
            0.5 * (c.x + centered.get_clamped(i - 1, j, k).x),
            0.5 * (c.y + centered.get_clamped(i, j - 1, k).y),
            0.5 * (c.z + centered.get_clamped(i, j, k - 1).z)));
    } } }
    out
}
/// knCopyVec3ToReal / knCopyRealToVec3 / knCopyLevelsetToReal.
pub fn copy_vec3_to_real(src: &Grid<Vec3>) -> [Grid<Real>; 3] {
    [src.get_component(0), src.get_component(1), src.get_component(2)]
}
pub fn copy_real_to_vec3(src: [&Grid<Real>; 3]) -> Grid<Vec3> {
    let mut out = Grid::new(src[0].size);
    for c in 0..3 { out.set_component(c, src[c]); }
    out
}
pub fn copy_levelset_to_real(src: &Grid<Real>) -> Grid<Real> { src.clone() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn grid_ops() {
        let mut g = Grid::new(Vec3i::new(4, 4, 1));
        g.set_const(2.0); g.mult_const(3.0);
        assert_eq!(g.get_max(), 6.0);
        assert!((g.get_l1(1) - 24.0).abs() < 1e-5);
        g.set_bound(0.0, 1);
        assert_eq!(g.get(0, 0, 0), 0.0); assert_eq!(g.get(1, 1, 0), 6.0);
        let p = g.permute_axes([1, 0, 2]);
        assert_eq!(p.size, Vec3i::new(4, 4, 1));
        let mut f = Grid::<i32>::new(Vec3i::new(3, 3, 1));
        f.set(1, 1, 0, 1);
        f.mark_isolated_fluid(1, 4);
        assert_eq!(f.get(1, 1, 0), 4);
        let mac = { let mut m = Grid::new(Vec3i::new(2, 2, 1));
                    m.set_const(Vec3::new(1.0, 2.0, 0.0)); m };
        assert_eq!(copy_mac_to_vec3(&mac).get(0, 0, 0), Vec3::new(1.0, 2.0, 0.0));
    } }
