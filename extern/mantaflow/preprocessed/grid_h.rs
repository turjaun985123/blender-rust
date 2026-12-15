//! Grid types: GridBase, Grid<T>, MACGrid, FlagGrid (MantaFlow `grid.h`,
//! preprocessor-generated). Third-party: MantaFlow, Apache License 2.0
//! (see extern/mantaflow/LICENSE). No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/grid.h";
pub const ORIGINAL_LINES: u32 = 2358;
pub const STATUS: &str = "written-partial: Python _W_* wrappers, sparse \
    storage, high-order (interpolHigh) sampling, Grid::load/save bodies \
    (in grid.cpp) not ported";
pub type Real = f32;
pub type IndexInt = i64;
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
    pub fn splat(v: Real) -> Self { Self::new(v, v, v) }
    pub fn dot(self, o: Self) -> Real { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn norm(self) -> Real { self.dot(self).sqrt() }
    pub fn component(self, c: usize) -> Real { [self.x, self.y, self.z][c.min(2)] }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) } }
impl std::ops::Sub for Vec3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) } }
impl std::ops::Mul<Real> for Vec3 { type Output = Self;
    fn mul(self, s: Real) -> Self { Self::new(self.x*s, self.y*s, self.z*s) } }
impl std::ops::Mul<Vec3> for Vec3 { type Output = Self;
    fn mul(self, o: Self) -> Self { Self::new(self.x*o.x, self.y*o.y, self.z*o.z) } }
/// Upstream `GridBase::GridType` bit flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum GridType { None = 0, Real = 1, Int = 2, Vec3 = 4, Mac = 8,
                    Levelset = 16, Flags = 32 }
/// Upstream `GridBase`: size/strides/dx shared by every grid flavour.
/// 2D grids keep size.z == 1 and stride_z == 0 so z neighbours alias.
#[derive(Clone, Debug)]
pub struct GridBase {
    pub grid_type: GridType, pub size: Vec3i, pub dx: Real,
    pub is_3d: bool, pub name: String,
}
impl GridBase {
    pub fn new(size: Vec3i, grid_type: GridType) -> Self {
        Self { grid_type, size, dx: 1.0, is_3d: size.z > 1, name: String::new() }
    }
    pub fn size_x(&self) -> i32 { self.size.x }
    pub fn size_y(&self) -> i32 { self.size.y }
    pub fn size_z(&self) -> i32 { self.size.z }
    pub fn size_t(&self) -> i32 { 1 }
    pub fn total(&self) -> IndexInt { self.size.volume() as IndexInt }
    pub fn stride_x(&self) -> IndexInt { 1 }
    pub fn stride_y(&self) -> IndexInt { self.size.x as IndexInt }
    pub fn stride_z(&self) -> IndexInt {
        if self.is_3d { self.size.x as IndexInt * self.size.y as IndexInt } else { 0 }
    }
    pub fn stride_t(&self) -> IndexInt { 0 }
    pub fn index(&self, i: i32, j: i32, k: i32) -> IndexInt {
        i as IndexInt + j as IndexInt * self.stride_y()
            + k as IndexInt * self.stride_z()
    }
    pub fn is_in_bounds(&self, p: Vec3i, bnd: i32) -> bool {
        p.x >= bnd && p.y >= bnd && p.x < self.size.x - bnd
            && p.y < self.size.y - bnd
            && (!self.is_3d || (p.z >= bnd && p.z < self.size.z - bnd))
    }
    pub fn is_in_bounds_idx(&self, idx: IndexInt) -> bool {
        idx >= 0 && idx < self.total()
    }
    pub fn check_index(&self, i: i32, j: i32, k: i32) -> bool {
        self.is_in_bounds(Vec3i::new(i, j, k), 0)
    }
    pub fn set_name(&mut self, name: &str) { self.name = name.to_string(); }
}
/// Upstream `Grid<T>`: dense cell-centred field. `external` marks borrowed
/// storage upstream (no free); here data is always owned.
#[derive(Clone, Debug)]
pub struct Grid<T> { pub base: GridBase, pub data: Vec<T>, pub external: bool }
impl<T: Copy + Default> Grid<T> {
    pub fn new(size: Vec3i, grid_type: GridType) -> Self {
        Self { base: GridBase::new(size, grid_type),
               data: vec![T::default(); size.volume()], external: false }
    }
    pub fn from_data(size: Vec3i, grid_type: GridType, data: Vec<T>) -> Self {
        assert_eq!(data.len(), size.volume());
        Self { base: GridBase::new(size, grid_type), data, external: true }
    }
    pub fn get(&self, i: i32, j: i32, k: i32) -> T {
        self.data[self.base.index(i, j, k) as usize]
    }
    pub fn set(&mut self, i: i32, j: i32, k: i32, v: T) {
        let idx = self.base.index(i, j, k) as usize; self.data[idx] = v;
    }
    pub fn get_clamped(&self, i: i32, j: i32, k: i32) -> T {
        let s = self.base.size;
        self.get(i.clamp(0, s.x - 1), j.clamp(0, s.y - 1),
                 if self.base.is_3d { k.clamp(0, s.z - 1) } else { 0 })
    }
    pub fn clear(&mut self) { self.data.iter_mut().for_each(|v| *v = T::default()); }
    pub fn swap(&mut self, other: &mut Self) {
        std::mem::swap(&mut self.data, &mut other.data);
        std::mem::swap(&mut self.base, &mut other.base);
    }
    pub fn copy_from(&mut self, other: &Self) {
        assert_eq!(self.data.len(), other.data.len());
        self.data.copy_from_slice(&other.data);
    }
    pub fn set_const(&mut self, v: T) { self.data.iter_mut().for_each(|d| *d = v); }
}
impl<T> Grid<T> where T: Copy + Default
    + std::ops::Add<Output = T> + std::ops::Sub<Output = T>
    + std::ops::Mul<Output = T> + std::ops::Div<Output = T> {
    fn zip_op(&mut self, other: &Self, f: impl Fn(T, T) -> T) {
        assert_eq!(self.data.len(), other.data.len());
        for (d, o) in self.data.iter_mut().zip(&other.data) { *d = f(*d, *o); }
    }
    pub fn add_grid(&mut self, o: &Self) { self.zip_op(o, |a, b| a + b); }
    pub fn sub_grid(&mut self, o: &Self) { self.zip_op(o, |a, b| a - b); }
    pub fn mult_grid(&mut self, o: &Self) { self.zip_op(o, |a, b| a * b); }
    pub fn add_const(&mut self, v: T) {
        self.data.iter_mut().for_each(|d| *d = *d + v);
    }
    pub fn mult_const(&mut self, v: T) {
        self.data.iter_mut().for_each(|d| *d = *d * v);
    }
    pub fn add_scaled(&mut self, o: &Self, factor: T) {
        assert_eq!(self.data.len(), o.data.len());
        for (d, v) in self.data.iter_mut().zip(&o.data) { *d = *d + *v * factor; }
    }
}
impl Grid<Real> {
    pub fn new_real(size: Vec3i) -> Self { Self::new(size, GridType::Real) }
    pub fn get_max(&self) -> Real { self.data.iter().cloned().fold(Real::MIN, Real::max) }
    pub fn get_min(&self) -> Real { self.data.iter().cloned().fold(Real::MAX, Real::min) }
    pub fn get_max_abs(&self) -> Real {
        self.data.iter().map(|v| v.abs()).fold(0.0, Real::max)
    }
    pub fn clamp(&mut self, lo: Real, hi: Real) {
        self.data.iter_mut().for_each(|d| *d = d.clamp(lo, hi));
    }
    pub fn safe_divide(&mut self, o: &Self) {
        for (d, v) in self.data.iter_mut().zip(&o.data) {
            *d = if v.abs() > 1e-12 { *d / *v } else { 0.0 };
        }
    }
    /// Trilinear sample at cell-space position (upstream `getInterpolated`).
    pub fn get_interpolated(&self, pos: Vec3) -> Real {
        let (x0, fx) = split(pos.x); let (y0, fy) = split(pos.y);
        let (z0, fz) = if self.base.is_3d { split(pos.z) } else { (0, 0.0) };
        let mut acc = 0.0;
        for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
            let w = pick(fx, dx) * pick(fy, dy) * pick(fz, dz);
            acc += w * self.get_clamped(x0 + dx, y0 + dy, z0 + dz);
        } } }
        acc
    }
}
fn split(v: Real) -> (i32, Real) { let f = v.floor(); (f as i32, v - f) }
fn pick(f: Real, hi: i32) -> Real { if hi == 0 { 1.0 - f } else { f } }
impl Grid<Vec3> {
    pub fn get_max(&self) -> Real {
        self.data.iter().map(|v| v.norm()).fold(0.0, Real::max)
    }
    pub fn get_interpolated(&self, pos: Vec3) -> Vec3 {
        Vec3::new(sample_comp(self, pos, 0), sample_comp(self, pos, 1),
                  sample_comp(self, pos, 2))
    }
}
fn sample_comp(g: &Grid<Vec3>, pos: Vec3, c: usize) -> Real {
    let (x0, fx) = split(pos.x); let (y0, fy) = split(pos.y);
    let (z0, fz) = if g.base.is_3d { split(pos.z) } else { (0, 0.0) };
    let mut acc = 0.0;
    for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
        acc += pick(fx, dx) * pick(fy, dy) * pick(fz, dz)
            * g.get_clamped(x0 + dx, y0 + dy, z0 + dz).component(c);
    } } }
    acc
}
/// Upstream `MACGrid`: staggered velocities, component c lives on the
/// low face of each cell along axis c.
#[derive(Clone, Debug)]
pub struct MacGrid { pub grid: Grid<Vec3> }
impl MacGrid {
    pub fn new(size: Vec3i) -> Self {
        Self { grid: Grid::new(size, GridType::Mac) }
    }
    /// Staggered sample: shift position by -0.5 along the component axis
    /// before trilinear interpolation (upstream getInterpolatedComponent).
    pub fn get_interpolated_component(&self, pos: Vec3, comp: usize) -> Real {
        let mut p = pos;
        match comp { 0 => p.x -= 0.5, 1 => p.y -= 0.5, _ => p.z -= 0.5 }
        sample_comp(&self.grid, p, comp)
    }
    pub fn get_interpolated(&self, pos: Vec3) -> Vec3 {
        Vec3::new(self.get_interpolated_component(pos, 0),
                  self.get_interpolated_component(pos, 1),
                  self.get_interpolated_component(pos, 2))
    }
    /// Cell-centred velocity: average of the two opposing faces.
    pub fn get_centered(&self, i: i32, j: i32, k: i32) -> Vec3 {
        let c = self.grid.get(i, j, k);
        let ex = self.grid.get_clamped(i + 1, j, k);
        let ey = self.grid.get_clamped(i, j + 1, k);
        let ez = self.grid.get_clamped(i, j, k + 1);
        Vec3::new(0.5 * (c.x + ex.x), 0.5 * (c.y + ey.y), 0.5 * (c.z + ez.z))
    }
}
/// Upstream `FlagGrid::CellType` bit flags.
pub mod cell_type {
    pub const NONE: i32 = 0; pub const FLUID: i32 = 1; pub const OBSTACLE: i32 = 2;
    pub const EMPTY: i32 = 4; pub const INFLOW: i32 = 8; pub const OUTFLOW: i32 = 16;
    pub const OPEN: i32 = 32; pub const STICK: i32 = 64; pub const RESERVED: i32 = 256;
}
#[derive(Clone, Debug)]
pub struct FlagGrid { pub grid: Grid<i32> }
impl FlagGrid {
    pub fn new(size: Vec3i) -> Self { Self { grid: Grid::new(size, GridType::Flags) } }
    pub fn get(&self, i: i32, j: i32, k: i32) -> i32 { self.grid.get(i, j, k) }
    pub fn set(&mut self, i: i32, j: i32, k: i32, v: i32) { self.grid.set(i, j, k, v); }
    fn has(&self, i: i32, j: i32, k: i32, flag: i32) -> bool {
        self.grid.base.is_in_bounds(Vec3i::new(i, j, k), 0)
            && self.get(i, j, k) & flag != 0
    }
    pub fn is_obstacle(&self, i: i32, j: i32, k: i32) -> bool {
        self.has(i, j, k, cell_type::OBSTACLE)
    }
    pub fn is_fluid(&self, i: i32, j: i32, k: i32) -> bool {
        self.has(i, j, k, cell_type::FLUID)
    }
    pub fn is_empty(&self, i: i32, j: i32, k: i32) -> bool {
        self.has(i, j, k, cell_type::EMPTY)
    }
    pub fn is_inflow(&self, i: i32, j: i32, k: i32) -> bool {
        self.has(i, j, k, cell_type::INFLOW)
    }
    pub fn is_outflow(&self, i: i32, j: i32, k: i32) -> bool {
        self.has(i, j, k, cell_type::OUTFLOW)
    }
    pub fn count_cells(&self, flag: i32, bnd: i32) -> usize {
        let s = self.grid.base.size;
        let mut n = 0;
        for k in 0..s.z { for j in bnd..s.y - bnd { for i in bnd..s.x - bnd {
            if self.get(i, j, k) & flag != 0 { n += 1; }
        } } }
        n
    }
}
/// Elementwise grid arithmetic kernels (upstream gridAdd/Sub/Mult/Div,
/// gridAddScalar, gridMultScalar, gridScaledAdd, gridSetConst).
pub fn grid_add(a: &Grid<Real>, b: &Grid<Real>) -> Grid<Real> {
    let mut o = a.clone(); o.add_grid(b); o
}
pub fn grid_sub(a: &Grid<Real>, b: &Grid<Real>) -> Grid<Real> {
    let mut o = a.clone(); o.sub_grid(b); o
}
pub fn grid_mult(a: &Grid<Real>, b: &Grid<Real>) -> Grid<Real> {
    let mut o = a.clone(); o.mult_grid(b); o
}
pub fn grid_div(a: &Grid<Real>, b: &Grid<Real>) -> Grid<Real> {
    let mut o = a.clone(); o.safe_divide(b); o
}
pub fn grid_scaled_add(a: &Grid<Real>, b: &Grid<Real>, s: Real) -> Grid<Real> {
    let mut o = a.clone(); o.add_scaled(b, s); o
}
/// Resample `source` onto `target`'s resolution (upstream interpolGridTempl,
/// linear order; higher orders are the named omission above).
pub fn interpol_grid(target: &mut Grid<Real>, source: &Grid<Real>) {
    let (ts, ss) = (target.base.size, source.base.size);
    let scale = Vec3::new(ss.x as Real / ts.x.max(1) as Real,
                          ss.y as Real / ts.y.max(1) as Real,
                          ss.z as Real / ts.z.max(1) as Real);
    for k in 0..ts.z { for j in 0..ts.y { for i in 0..ts.x {
        let p = Vec3::new((i as Real + 0.5) * scale.x - 0.5,
                          (j as Real + 0.5) * scale.y - 0.5,
                          (k as Real + 0.5) * scale.z - 0.5);
        let v = source.get_interpolated(p);
        target.set(i, j, k, v);
    } } }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn grid_basics() {
        let mut g = Grid::new_real(Vec3i::new(4, 4, 1));
        g.set(1, 1, 0, 2.0); g.add_const(1.0);
        assert_eq!(g.get_max(), 3.0); assert_eq!(g.get_min(), 1.0);
        assert!((g.get_interpolated(Vec3::new(1.0, 1.0, 0.0)) - 3.0).abs() < 1e-6);
        assert_eq!(g.base.stride_z(), 0); // 2D aliasing
        let mut f = FlagGrid::new(Vec3i::new(3, 3, 3));
        f.set(1, 1, 1, cell_type::FLUID);
        assert!(f.is_fluid(1, 1, 1) && !f.is_obstacle(1, 1, 1));
        assert_eq!(f.count_cells(cell_type::FLUID, 0), 1);
        let mut mac = MacGrid::new(Vec3i::new(3, 3, 1));
        mac.grid.set_const(Vec3::new(1.0, 2.0, 0.0));
        assert!((mac.get_interpolated(Vec3::new(1.0, 1.0, 0.0)).x - 1.0).abs() < 1e-6);
    } }
