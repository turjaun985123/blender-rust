//! 4D grid interface (`grid4d.h`): `Grid4dBase` / `Grid4d<T>` — a 3D
//! grid with a fourth (time) dimension, elementwise arithmetic kernels,
//! and quadrilinear interpolation.
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/grid4d.h";
pub const ORIGINAL_LINES: u32 = 1558;
pub const STATUS: &str =
    "written-partial: KernelBase/OpenMP kernel plumbing and generated \
     Python wrappers unported; arithmetic/interpolation logic ported";
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i {
    pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } }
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
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4 { pub x: Real, pub y: Real, pub z: Real, pub w: Real }
impl Vec4 {
    pub fn new(x: Real, y: Real, z: Real, w: Real) -> Self { Self { x, y, z, w } }
    pub fn scale(self, s: Real) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s, self.w * s)
    }
}
impl std::ops::Add for Vec4 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z, self.w + o.w)
    }
}
/// Upstream `Grid4dBase::Grid4dType` (bit-flag values preserved).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Grid4dType {
    TypeNone = 0, TypeReal = 1, TypeInt = 2, TypeVec3 = 4, TypeVec4 = 8,
}
impl Grid4dType {
    pub fn from_bits(v: i32) -> Self {
        match v {
            1 => Self::TypeReal, 2 => Self::TypeInt,
            4 => Self::TypeVec3, 8 => Self::TypeVec4,
            _ => Self::TypeNone,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            Self::TypeNone => "None", Self::TypeReal => "Real",
            Self::TypeInt => "Int", Self::TypeVec3 => "Vec3",
            Self::TypeVec4 => "Vec4",
        }
    }
}
/// Element types a `Grid4d` can hold (upstream `typeList<T>`).
pub trait Grid4dElem: Clone + Default {
    fn grid_type() -> Grid4dType;
    fn magnitude(&self) -> Real;
}
impl Grid4dElem for Real {
    fn grid_type() -> Grid4dType { Grid4dType::TypeReal }
    fn magnitude(&self) -> Real { *self }
}
impl Grid4dElem for i32 {
    fn grid_type() -> Grid4dType { Grid4dType::TypeInt }
    fn magnitude(&self) -> Real { *self as Real }
}
impl Grid4dElem for Vec3 {
    fn grid_type() -> Grid4dType { Grid4dType::TypeVec3 }
    fn magnitude(&self) -> Real {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
}
impl Grid4dElem for Vec4 {
    fn grid_type() -> Grid4dType { Grid4dType::TypeVec4 }
    fn magnitude(&self) -> Real {
        (self.x * self.x + self.y * self.y + self.z * self.z
            + self.w * self.w).sqrt()
    }
}
/// Shared base state (upstream `Grid4dBase`): extents and element type.
#[derive(Clone, Copy, Debug)]
pub struct Grid4dBase {
    pub size: Vec3i,
    pub size_t: i32,
    pub ty: Grid4dType,
}
impl Grid4dBase {
    pub fn new(size: Vec3i, size_t: i32, ty: Grid4dType) -> Self {
        Self { size, size_t, ty }
    }
    pub fn is_3d(&self) -> bool { self.size.z > 1 }
    pub fn is_4d(&self) -> bool { self.size_t > 1 }
    pub fn cell_count(&self) -> usize {
        (self.size.x.max(0) as usize) * (self.size.y.max(0) as usize)
            * (self.size.z.max(0) as usize) * (self.size_t.max(0) as usize)
    }
}
/// Upstream `Grid4d<T>`: dense x-fastest storage, t outermost.
#[derive(Clone, Debug)]
pub struct Grid4d<T: Grid4dElem> {
    pub base: Grid4dBase,
    pub data: Vec<T>,
}
impl<T: Grid4dElem> Grid4d<T> {
    pub fn new(size: Vec3i, size_t: i32) -> Self {
        let base = Grid4dBase::new(size, size_t, T::grid_type());
        Self { data: vec![T::default(); base.cell_count()], base }
    }
    pub fn get_size(&self) -> Vec3i { self.base.size }
    pub fn get_size_t(&self) -> i32 { self.base.size_t }
    pub fn get_grid_type(&self) -> Grid4dType { self.base.ty }
    pub fn is_3d(&self) -> bool { self.base.is_3d() }
    pub fn is_4d(&self) -> bool { self.base.is_4d() }
    pub fn lin_idx(&self, x: i32, y: i32, z: i32, t: i32) -> Option<usize> {
        let s = self.base.size;
        if x < 0 || y < 0 || z < 0 || t < 0 || x >= s.x || y >= s.y
            || z >= s.z || t >= self.base.size_t { return None; }
        Some(((t as usize * s.z as usize + z as usize) * s.y as usize
            + y as usize) * s.x as usize + x as usize)
    }
    pub fn get(&self, x: i32, y: i32, z: i32, t: i32) -> Option<&T> {
        self.lin_idx(x, y, z, t).map(|i| &self.data[i])
    }
    pub fn set(&mut self, x: i32, y: i32, z: i32, t: i32, v: T) {
        if let Some(i) = self.lin_idx(x, y, z, t) { self.data[i] = v; }
    }
    /// Clamped access used by interpolation stencils.
    pub fn get_clamped(&self, x: i32, y: i32, z: i32, t: i32) -> T {
        let s = self.base.size;
        let cx = x.clamp(0, (s.x - 1).max(0));
        let cy = y.clamp(0, (s.y - 1).max(0));
        let cz = z.clamp(0, (s.z - 1).max(0));
        let ct = t.clamp(0, (self.base.size_t - 1).max(0));
        self.lin_idx(cx, cy, cz, ct)
            .map(|i| self.data[i].clone()).unwrap_or_default()
    }
    pub fn clear(&mut self) {
        for v in &mut self.data { *v = T::default(); }
    }
    pub fn swap(&mut self, other: &mut Grid4d<T>) {
        std::mem::swap(&mut self.base, &mut other.base);
        std::mem::swap(&mut self.data, &mut other.data);
    }
    pub fn copy_from(&mut self, other: &Grid4d<T>, copy_type: bool) {
        if self.data.len() == other.data.len() {
            self.data.clone_from(&other.data);
        }
        if copy_type { self.base.ty = other.base.ty; }
    }
    /// Reduction over element magnitudes (upstream getMax/getMin/getMaxAbs
    /// specialisations reduce per-component; magnitude form kept here).
    pub fn get_max(&self) -> Real {
        self.data.iter().map(|v| v.magnitude())
            .fold(Real::NEG_INFINITY, Real::max)
    }
    pub fn get_min(&self) -> Real {
        self.data.iter().map(|v| v.magnitude())
            .fold(Real::INFINITY, Real::min)
    }
    pub fn get_max_abs(&self) -> Real {
        self.data.iter().map(|v| v.magnitude().abs())
            .fold(0.0, Real::max)
    }
}
/// Scalar-grid arithmetic (upstream Grid4dAdd/Sub/Mult/Div, scalar
/// variants, Grid4dSafeDiv, Grid4dSetConst kernels).
impl Grid4d<Real> {
    fn zip_op(&mut self, other: &Grid4d<Real>, f: impl Fn(Real, Real) -> Real) {
        for (a, b) in self.data.iter_mut().zip(other.data.iter()) {
            *a = f(*a, *b);
        }
    }
    pub fn add(&mut self, o: &Grid4d<Real>) { self.zip_op(o, |a, b| a + b); }
    pub fn sub(&mut self, o: &Grid4d<Real>) { self.zip_op(o, |a, b| a - b); }
    pub fn mult(&mut self, o: &Grid4d<Real>) { self.zip_op(o, |a, b| a * b); }
    pub fn div(&mut self, o: &Grid4d<Real>) { self.zip_op(o, |a, b| a / b); }
    /// Upstream `safeDivide`: zero denominator yields zero.
    pub fn safe_divide(&mut self, o: &Grid4d<Real>) {
        self.zip_op(o, |a, b| if b == 0.0 { 0.0 } else { a / b });
    }
    pub fn add_scaled(&mut self, o: &Grid4d<Real>, factor: Real) {
        self.zip_op(o, |a, b| a + b * factor);
    }
    pub fn set_const(&mut self, v: Real) {
        for a in &mut self.data { *a = v; }
    }
    pub fn add_const(&mut self, v: Real) {
        for a in &mut self.data { *a += v; }
    }
    pub fn mult_const(&mut self, v: Real) {
        for a in &mut self.data { *a *= v; }
    }
    pub fn clamp(&mut self, lo: Real, hi: Real) {
        for a in &mut self.data { *a = a.clamp(lo, hi); }
    }
    /// Quadrilinear sample (upstream `KnInterpolateGrid4dTempl`).
    pub fn interpolate(&self, px: Real, py: Real, pz: Real, pt: Real) -> Real {
        let (x0, fx) = (px.floor() as i32, px - px.floor());
        let (y0, fy) = (py.floor() as i32, py - py.floor());
        let (z0, fz) = (pz.floor() as i32, pz - pz.floor());
        let (t0, ft) = (pt.floor() as i32, pt - pt.floor());
        let mut sum = 0.0;
        for dt in 0..2 { for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
            let w = (if dx == 0 { 1.0 - fx } else { fx })
                * (if dy == 0 { 1.0 - fy } else { fy })
                * (if dz == 0 { 1.0 - fz } else { fz })
                * (if dt == 0 { 1.0 - ft } else { ft });
            sum += w * self.get_clamped(x0 + dx, y0 + dy, z0 + dz, t0 + dt);
        }}}}
        sum
    }
}
impl std::ops::AddAssign<&Grid4d<Real>> for Grid4d<Real> {
    fn add_assign(&mut self, o: &Grid4d<Real>) { self.add(o); }
}
impl std::ops::SubAssign<&Grid4d<Real>> for Grid4d<Real> {
    fn sub_assign(&mut self, o: &Grid4d<Real>) { self.sub(o); }
}
impl std::ops::MulAssign<&Grid4d<Real>> for Grid4d<Real> {
    fn mul_assign(&mut self, o: &Grid4d<Real>) { self.mult(o); }
}
impl std::ops::DivAssign<&Grid4d<Real>> for Grid4d<Real> {
    fn div_assign(&mut self, o: &Grid4d<Real>) { self.div(o); }
}
impl std::ops::AddAssign<Real> for Grid4d<Real> {
    fn add_assign(&mut self, v: Real) { self.add_const(v); }
}
impl std::ops::MulAssign<Real> for Grid4d<Real> {
    fn mul_assign(&mut self, v: Real) { self.mult_const(v); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexing_and_type() {
        let mut g = Grid4d::<Real>::new(Vec3i::new(3, 2, 2), 4);
        assert_eq!(g.get_grid_type(), Grid4dType::TypeReal);
        assert!(g.is_4d() && g.is_3d());
        g.set(2, 1, 1, 3, 7.0);
        assert_eq!(g.get(2, 1, 1, 3), Some(&7.0));
        assert_eq!(g.data.len(), 48);
        assert_eq!(Grid4dType::from_bits(8), Grid4dType::TypeVec4);
    }
    #[test]
    fn arithmetic_and_interp() {
        let mut a = Grid4d::<Real>::new(Vec3i::new(2, 1, 1), 2);
        a.data = vec![0.0, 2.0, 4.0, 6.0];
        let mut b = a.clone();
        b.add_const(1.0);
        a += &b;
        assert_eq!(a.data, vec![1.0, 5.0, 9.0, 13.0]);
        a.clamp(0.0, 10.0);
        assert_eq!(a.get_max(), 10.0);
        let mut c = Grid4d::<Real>::new(Vec3i::new(2, 1, 1), 1);
        c.data = vec![0.0, 2.0];
        assert!((c.interpolate(0.5, 0.0, 0.0, 0.0) - 1.0).abs() < 1e-6);
        let mut d = Grid4d::<Real>::new(Vec3i::new(1, 1, 1), 1);
        d.data = vec![3.0];
        let mut z = Grid4d::<Real>::new(Vec3i::new(1, 1, 1), 1);
        d.safe_divide(&z);
        assert_eq!(d.data[0], 0.0);
        z.clear();
    }
}
