//! VecMat.h: Vec/Vec2/HVec3/Vec3/Matrix/SquareMatrix over f64 stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/VecMat.h";
pub const ORIGINAL_LINES: u32 = 955;
pub const STATUS: &str = "written";
pub const CLASSES: &[&str] = &["Vec","Vec2","HVec3","Vec3","Matrix","SquareMatrix"];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VecN<const N: usize> { pub coord: [f64; N] }
impl<const N: usize> Default for VecN<N> {
    fn default() -> Self { Self { coord: [0.0; N] } } }
impl<const N: usize> VecN<N> {
    pub fn new(coord: [f64; N]) -> Self { Self { coord } }
    pub fn dim() -> usize { N }
    pub fn square_norm(&self) -> f64 { self.dot(*self) }
    /// Upstream norm casts through float sqrt.
    pub fn norm(&self) -> f64 { (self.square_norm() as f32).sqrt() as f64 }
    pub fn normalize(&mut self) -> &mut Self { let n = self.norm();
        for c in &mut self.coord { *c /= n; } self }
    pub fn normalize_safe(&mut self) -> &mut Self { let n = self.norm();
        if n != 0.0 { for c in &mut self.coord { *c /= n; } } self }
    pub fn add(self, o: Self) -> Self { let mut r = [0.0; N];
        for i in 0..N { r[i] = self.coord[i] + o.coord[i]; } Self::new(r) }
    pub fn sub(self, o: Self) -> Self { let mut r = [0.0; N];
        for i in 0..N { r[i] = self.coord[i] - o.coord[i]; } Self::new(r) }
    pub fn scale(self, s: f64) -> Self { Self::new(self.coord.map(|c| c * s)) }
    /// Division by zero is a no-op upstream (Vec2/Vec3 operator/).
    pub fn div_scalar(self, s: f64) -> Self {
        if s != 0.0 { Self::new(self.coord.map(|c| c / s)) } else { self } }
    pub fn dot(self, o: Self) -> f64 {
        (0..N).map(|i| self.coord[i] * o.coord[i]).sum() }
    pub fn cmp_lex(&self, o: &Self) -> std::cmp::Ordering {
        for i in 0..N { match self.coord[i].partial_cmp(&o.coord[i]) {
            Some(std::cmp::Ordering::Equal) | None => continue,
            Some(ord) => return ord } }
        std::cmp::Ordering::Equal }
}
impl<const N: usize> PartialOrd for VecN<N> {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp_lex(o)) } }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 { pub v: VecN<2> }
impl Vec2 {
    pub fn new(x: f64, y: f64) -> Self { Self { v: VecN::new([x, y]) } }
    pub fn x(&self) -> f64 { self.v.coord[0] } pub fn y(&self) -> f64 { self.v.coord[1] }
    pub fn set_x(&mut self, x: f64) { self.v.coord[0] = x; }
    pub fn set_y(&mut self, y: f64) { self.v.coord[1] = y; }
    pub fn add(self, o: Self) -> Self { Self { v: self.v.add(o.v) } }
    pub fn sub(self, o: Self) -> Self { Self { v: self.v.sub(o.v) } }
    pub fn dot(self, o: Self) -> f64 { self.v.dot(o.v) }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HVec3 { pub v: VecN<4> }
impl Default for HVec3 { fn default() -> Self { Self { v: VecN::default() } } }
impl HVec3 {
    pub fn new(sx: f64, sy: f64, sz: f64, s: f64) -> Self {
        Self { v: VecN::new([sx, sy, sz, s]) } }
    pub fn from_vec3(sv: [f64; 3], s: f64) -> Self {
        Self::new(sv[0], sv[1], sv[2], s) }
    pub fn sx(&self) -> f64 { self.v.coord[0] } pub fn sy(&self) -> f64 { self.v.coord[1] }
    pub fn sz(&self) -> f64 { self.v.coord[2] } pub fn s(&self) -> f64 { self.v.coord[3] }
    pub fn x(&self) -> f64 { self.v.coord[0] / self.v.coord[3] }
    pub fn y(&self) -> f64 { self.v.coord[1] / self.v.coord[3] }
    pub fn z(&self) -> f64 { self.v.coord[2] / self.v.coord[3] }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub v: VecN<3> }
impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self { Self { v: VecN::new([x, y, z]) } }
    pub fn from_hvec3(h: HVec3) -> Self { Self::new(h.x(), h.y(), h.z()) }
    pub fn x(&self) -> f64 { self.v.coord[0] } pub fn y(&self) -> f64 { self.v.coord[1] }
    pub fn z(&self) -> f64 { self.v.coord[2] }
    pub fn set_x(&mut self, x: f64) { self.v.coord[0] = x; }
    pub fn set_y(&mut self, y: f64) { self.v.coord[1] = y; }
    pub fn set_z(&mut self, z: f64) { self.v.coord[2] = z; }
    pub fn add(self, o: Self) -> Self { Self { v: self.v.add(o.v) } }
    pub fn sub(self, o: Self) -> Self { Self { v: self.v.sub(o.v) } }
    pub fn scale(self, s: f64) -> Self { Self { v: self.v.scale(s) } }
    pub fn dot(self, o: Self) -> f64 { self.v.dot(o.v) }
    pub fn cross(self, o: Self) -> Self { let (a, b) = (self.v.coord, o.v.coord);
        Self::new(a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]) }
    pub fn norm(&self) -> f64 { self.v.norm() }
    pub fn normalize(&mut self) { self.v.normalize(); }
}
/// Row-major M x N matrix, coord[i*N+j] upstream.
#[derive(Clone, Debug, PartialEq)]
pub struct Matrix<const M: usize, const N: usize> { pub coord: Vec<f64> }
impl<const M: usize, const N: usize> Default for Matrix<M, N> {
    fn default() -> Self { Self { coord: vec![0.0; M * N] } } }
impl<const M: usize, const N: usize> Matrix<M, N> {
    pub fn from_slice(tab: &[f64]) -> Self { let mut m = Self::default();
        for (i, v) in tab.iter().take(M * N).enumerate() { m.coord[i] = *v; } m }
    pub fn rows() -> usize { M } pub fn cols() -> usize { N }
    pub fn get(&self, i: usize, j: usize) -> f64 { self.coord[i * N + j] }
    pub fn set(&mut self, i: usize, j: usize, v: f64) { self.coord[i * N + j] = v; }
    pub fn transpose(&self) -> Matrix<N, M> { let mut r = Matrix::<N, M>::default();
        for i in 0..M { for j in 0..N { r.set(j, i, self.get(i, j)); } } r }
    pub fn add(&self, o: &Self) -> Self {
        Self { coord: self.coord.iter().zip(&o.coord).map(|(a, b)| a + b).collect() } }
    pub fn sub(&self, o: &Self) -> Self {
        Self { coord: self.coord.iter().zip(&o.coord).map(|(a, b)| a - b).collect() } }
    pub fn scale(&self, s: f64) -> Self {
        Self { coord: self.coord.iter().map(|a| a * s).collect() } }
    pub fn div_scalar(&self, s: f64) -> Self {
        if s != 0.0 { self.scale(1.0 / s) } else { self.clone() } }
    pub fn mul_vec(&self, v: &VecN<N>) -> VecN<M> { let mut r = [0.0; M];
        for i in 0..M { for j in 0..N { r[i] += self.get(i, j) * v.coord[j]; } }
        VecN::new(r) }
}
pub fn mat_mul<const M: usize, const N: usize, const P: usize>(
    a: &Matrix<M, N>, b: &Matrix<N, P>) -> Matrix<M, P> {
    let mut r = Matrix::<M, P>::default();
    for i in 0..M { for j in 0..P { let mut s = 0.0;
        for k in 0..N { s += a.get(i, k) * b.get(k, j); } r.set(i, j, s); } }
    r }
#[derive(Clone, Debug, PartialEq)]
pub struct SquareMatrix<const N: usize> { pub m: Matrix<N, N> }
impl<const N: usize> Default for SquareMatrix<N> {
    fn default() -> Self { Self { m: Matrix::default() } } }
impl<const N: usize> SquareMatrix<N> {
    pub fn identity() -> Self { let mut s = Self::default();
        for i in 0..N { s.m.set(i, i, 1.0); } s }
    pub fn from_slice(tab: &[f64]) -> Self { Self { m: Matrix::from_slice(tab) } }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let a = Vec3::new(1.0, 0.0, 0.0);
        assert_eq!(a.cross(Vec3::new(0.0, 1.0, 0.0)), Vec3::new(0.0, 0.0, 1.0));
        assert_eq!(Vec3::new(3.0, 4.0, 0.0).norm(), 5.0);
        let mut z = VecN::<3>::default(); z.normalize_safe();
        assert_eq!(z.coord, [0.0; 3]);
        assert_eq!(HVec3::new(2.0, 4.0, 6.0, 2.0).x(), 1.0);
        assert_eq!(Vec2::new(1.0, 2.0).dot(Vec2::new(3.0, 4.0)), 11.0);
        let m = Matrix::<2, 3>::from_slice(&[1.0,2.0,3.0,4.0,5.0,6.0]);
        assert_eq!(m.get(1, 2), 6.0);
        assert_eq!(m.transpose().get(2, 1), 6.0);
        assert_eq!(m.mul_vec(&VecN::new([1.0, 0.0, 0.0])).coord, [1.0, 4.0]);
        let id = SquareMatrix::<3>::identity();
        assert_eq!(mat_mul(&id.m, &id.m).coord, id.m.coord);
        assert_eq!(m.div_scalar(0.0).coord, m.coord); } }
