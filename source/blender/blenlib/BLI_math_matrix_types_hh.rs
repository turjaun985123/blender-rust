//! Rust equivalent of upstream Blender `source/blender/blenlib/BLI_math_matrix_types.hh`
//! (commit 7d892b4e). `MatBase<T, NumCol, NumRow>` is column-major: `cols[c][r]`.
//! Omissions: explicit alignment parameter, raw-pointer constructors/accessors,
//! `UniqueHashBytes`, SoA struct reconstruction, and view arithmetic beyond
//! conversion/`+`/`-`/scalar-`*`/matrix-`*`/vector-`*` (via materializing the view).
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_matrix_types.hh";
pub const ORIGINAL_LINES: u32 = 1063;
pub const STATUS: &str = "written-partial";

use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{Add, AddAssign, Index, IndexMut, Mul, MulAssign, Neg, Sub, SubAssign};

/// Original: `blender::MatBase<T, NumCol, NumRow, Alignment>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct MatBase<T, const C: usize, const R: usize> { pub cols: [[T; R]; C] }

impl<T: Copy, const C: usize, const R: usize> MatBase<T, C, R> {
    pub const COL_LEN: usize = C;
    pub const ROW_LEN: usize = R;
    pub const fn from_cols(cols: [[T; R]; C]) -> Self { Self { cols } }
    pub fn all(value: T) -> Self { Self { cols: [[value; R]; C] } }
    pub fn map<U: Copy>(self, mut f: impl FnMut(T) -> U) -> MatBase<U, C, R> {
        MatBase { cols: self.cols.map(|col| col.map(|v| f(v))) }
    }
    pub fn zip_map<U: Copy, V: Copy>(self, other: MatBase<U, C, R>,
                                      mut f: impl FnMut(T, U) -> V) -> MatBase<V, C, R> {
        let mut cols = [[f(self.cols[0][0], other.cols[0][0]); R]; C];
        for c in 0..C { for r in 0..R { cols[c][r] = f(self.cols[c][r], other.cols[c][r]); } }
        MatBase { cols }
    }
    /// Original: masking/enlarging conversion constructor (GLSL-style identity fill).
    pub fn resized<const C2: usize, const R2: usize>(self, zero: T, one: T) -> MatBase<T, C2, R2> {
        let mut cols = [[zero; R2]; C2];
        for c in 0..C2 { for r in 0..R2 {
            cols[c][r] = if c < C && r < R { self.cols[c][r] } else if c == r { one } else { zero };
        } }
        MatBase { cols }
    }
    pub fn transpose(self) -> MatBase<T, R, C> {
        let mut cols = [[self.cols[0][0]; C]; R];
        for c in 0..C { for r in 0..R { cols[r][c] = self.cols[c][r]; } }
        MatBase { cols }
    }
    pub fn row(self, r: usize) -> [T; C] {
        let mut out = [self.cols[0][r]; C];
        for c in 1..C { out[c] = self.cols[c][r]; }
        out
    }
    /// Original: `x_axis()`/`y_axis()`/`z_axis()` (first 3 rows of a column).
    pub fn axis(self, c: usize) -> [T; 3] { [self.cols[c][0], self.cols[c][1], self.cols[c][2]] }
    pub fn x_axis(self) -> [T; 3] { self.axis(0) }
    pub fn y_axis(self) -> [T; 3] { self.axis(1) }
    pub fn z_axis(self) -> [T; 3] { self.axis(2) }
    /// Original: `location()` — last column without its final component.
    pub fn location(self) -> [T; 3] { self.axis(C - 1) }
    pub fn hash_value(&self) -> u64 where T: Hash {
        use std::collections::hash_map::DefaultHasher;
        let mut h = DefaultHasher::new();
        self.cols.hash(&mut h);
        h.finish()
    }
    /// Original: `view<ViewNumCol, ViewNumRow, SrcStartCol, SrcStartRow>()` (const).
    pub fn view<const VC: usize, const VR: usize, const SC: usize, const SR: usize>(
        &self) -> MatView<'_, T, VC, VR, C, R, SC, SR> { MatView { src: self } }
    /// Original: mutable `view<...>()`.
    pub fn view_mut<const VC: usize, const VR: usize, const SC: usize, const SR: usize>(
        &mut self) -> MutableMatView<'_, T, VC, VR, C, R, SC, SR> { MutableMatView { src: self } }
}
impl<T: Copy + Default, const C: usize, const R: usize> Default for MatBase<T, C, R> {
    fn default() -> Self { Self::all(T::default()) }
}
impl<T: Copy> MatBase<T, 2, 2> { pub fn new(x: [T; 2], y: [T; 2]) -> Self { Self::from_cols([x, y]) } }
impl<T: Copy> MatBase<T, 3, 3> {
    pub fn new(x: [T; 3], y: [T; 3], z: [T; 3]) -> Self { Self::from_cols([x, y, z]) } }
impl<T: Copy> MatBase<T, 4, 4> {
    pub fn new(x: [T; 4], y: [T; 4], z: [T; 4], w: [T; 4]) -> Self {
        Self::from_cols([x, y, z, w]) } }
/// Original: `diagonal`, `identity`, `zero` (need a zero/one, hence this bound set).
pub trait MatScalar: Copy + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self>
    + Neg<Output = Self> { const ZERO: Self; const ONE: Self; }
macro_rules! ms { ($($t:ty),*) => { $(impl MatScalar for $t {
    const ZERO: Self = 0 as $t; const ONE: Self = 1 as $t; })* } }
ms!(f32, f64, i32, i64);
impl<T: MatScalar, const C: usize, const R: usize> MatBase<T, C, R> {
    pub fn diagonal(value: T) -> Self {
        let mut m = Self::all(T::ZERO);
        for i in 0..C.min(R) { m.cols[i][i] = value; }
        m
    }
    pub fn identity() -> Self { Self::diagonal(T::ONE) }
    pub fn zero() -> Self { Self::all(T::ZERO) }
    /// Original: `MatBase * row_type` (matrix times column vector).
    pub fn mul_vec(self, v: [T; C]) -> [T; R] {
        let mut out = [T::ZERO; R];
        for c in 0..C { for r in 0..R { out[r] = out[r] + self.cols[c][r] * v[c]; } }
        out
    }
    /// Original: `col_type * MatBase` (row vector times matrix).
    pub fn vec_mul(self, v: [T; R]) -> [T; C] {
        let mut out = [T::ZERO; C];
        for c in 0..C { for r in 0..R { out[c] = out[c] + self.cols[c][r] * v[r]; } }
        out
    }
}
impl<T, const C: usize, const R: usize> Index<usize> for MatBase<T, C, R> {
    type Output = [T; R];
    fn index(&self, i: usize) -> &[T; R] { &self.cols[i] }
}
impl<T, const C: usize, const R: usize> IndexMut<usize> for MatBase<T, C, R> {
    fn index_mut(&mut self, i: usize) -> &mut [T; R] { &mut self.cols[i] }
}
macro_rules! mat_binop { ($trait:ident, $method:ident) => {
    impl<T: Copy + $trait<Output = T>, const C: usize, const R: usize> $trait for MatBase<T, C, R> {
        type Output = Self;
        fn $method(self, rhs: Self) -> Self { self.zip_map(rhs, |a, b| a.$method(b)) }
    }
    impl<T: Copy + $trait<Output = T>, const C: usize, const R: usize> $trait<T> for MatBase<T, C, R> {
        type Output = Self;
        fn $method(self, rhs: T) -> Self { self.map(|a| a.$method(rhs)) }
    }
};}
mat_binop!(Add, add); mat_binop!(Sub, sub);
impl<T: Copy + Mul<Output = T>, const C: usize, const R: usize> Mul<T> for MatBase<T, C, R> {
    type Output = Self;
    fn mul(self, rhs: T) -> Self { self.map(|a| a * rhs) }
}
/// Original: matrix multiplication `MatBase<C,R> * MatBase<C2,C>`.
impl<T: MatScalar, const C: usize, const R: usize, const C2: usize>
    Mul<MatBase<T, C2, C>> for MatBase<T, C, R> {
    type Output = MatBase<T, C2, R>;
    fn mul(self, rhs: MatBase<T, C2, C>) -> Self::Output {
        let mut cols = [[T::ZERO; R]; C2];
        for c in 0..C2 { cols[c] = self.mul_vec(rhs.cols[c]); }
        MatBase { cols }
    }
}
impl<T: Copy + Neg<Output = T>, const C: usize, const R: usize> Neg for MatBase<T, C, R> {
    type Output = Self;
    fn neg(self) -> Self { self.map(|a| -a) }
}
macro_rules! mat_assign { ($trait:ident, $method:ident, $op:tt) => {
    impl<T: Copy + $trait, const C: usize, const R: usize> $trait for MatBase<T, C, R> {
        fn $method(&mut self, rhs: Self) {
            for c in 0..C { for r in 0..R { self.cols[c][r] $op rhs.cols[c][r]; } } }
    }
    impl<T: Copy + $trait, const C: usize, const R: usize> $trait<T> for MatBase<T, C, R> {
        fn $method(&mut self, rhs: T) {
            for col in &mut self.cols { for v in col { *v $op rhs; } } }
    }
};}
mat_assign!(AddAssign, add_assign, +=); mat_assign!(SubAssign, sub_assign, -=);
impl<T: MatScalar, const N: usize> MulAssign for MatBase<T, N, N> {
    fn mul_assign(&mut self, rhs: Self) { *self = *self * rhs; }
}
impl<T: Copy + MulAssign, const C: usize, const R: usize> MulAssign<T> for MatBase<T, C, R> {
    fn mul_assign(&mut self, rhs: T) {
        for col in &mut self.cols { for v in col { *v *= rhs; } } }
}
impl<T: fmt::Display, const C: usize, const R: usize> fmt::Display for MatBase<T, C, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "(")?;
        for r in 0..R {
            write!(f, "(")?;
            for c in 0..C {
                if c > 0 { write!(f, ", ")?; }
                write!(f, "{}", self.cols[c][r])?;
            }
            write!(f, ")")?;
            if r + 1 < R { writeln!(f)?; }
        }
        write!(f, "\n)")
    }
}

/// Original: `MatView<T, NumCol, NumRow, SrcNumCol, SrcNumRow, SrcStartCol, SrcStartRow, _>`.
#[derive(Clone, Copy, Debug)]
pub struct MatView<'a, T, const C: usize, const R: usize, const SC: usize, const SR: usize,
                   const START_C: usize, const START_R: usize> {
    src: &'a MatBase<T, SC, SR>,
}
impl<'a, T: Copy, const C: usize, const R: usize, const SC: usize, const SR: usize,
     const START_C: usize, const START_R: usize>
    MatView<'a, T, C, R, SC, SR, START_C, START_R> {
    pub fn get(&self, c: usize, r: usize) -> T { self.src.cols[START_C + c][START_R + r] }
    pub fn col(&self, c: usize) -> [T; R] {
        let mut out = [self.get(c, 0); R];
        for r in 1..R { out[r] = self.get(c, r); }
        out
    }
    /// Original: implicit conversion to `MatBase`.
    pub fn to_mat(&self) -> MatBase<T, C, R> {
        let mut cols = [[self.get(0, 0); R]; C];
        for c in 0..C { cols[c] = self.col(c); }
        MatBase { cols }
    }
}
impl<'a, T: MatScalar, const C: usize, const R: usize, const SC: usize, const SR: usize,
     const START_C: usize, const START_R: usize>
    MatView<'a, T, C, R, SC, SR, START_C, START_R> {
    pub fn mul_vec(&self, v: [T; C]) -> [T; R] { self.to_mat().mul_vec(v) }
    pub fn vec_mul(&self, v: [T; R]) -> [T; C] { self.to_mat().vec_mul(v) }
}
macro_rules! view_binop { ($trait:ident, $method:ident) => {
    impl<'a, T: Copy + $trait<Output = T>, const C: usize, const R: usize, const SC: usize,
         const SR: usize, const START_C: usize, const START_R: usize>
        $trait<T> for MatView<'a, T, C, R, SC, SR, START_C, START_R> {
        type Output = MatBase<T, C, R>;
        fn $method(self, rhs: T) -> Self::Output { self.to_mat().$method(rhs) }
    }
};}
view_binop!(Add, add); view_binop!(Sub, sub); view_binop!(Mul, mul);
impl<'a, T: Copy + Neg<Output = T>, const C: usize, const R: usize, const SC: usize,
     const SR: usize, const START_C: usize, const START_R: usize>
    Neg for MatView<'a, T, C, R, SC, SR, START_C, START_R> {
    type Output = MatBase<T, C, R>;
    fn neg(self) -> Self::Output { -self.to_mat() }
}
impl<'a, T: MatScalar, const C: usize, const R: usize, const SC: usize, const SR: usize,
     const START_C: usize, const START_R: usize, const C2: usize>
    Mul<MatBase<T, C2, C>> for MatView<'a, T, C, R, SC, SR, START_C, START_R> {
    type Output = MatBase<T, C2, R>;
    fn mul(self, rhs: MatBase<T, C2, C>) -> Self::Output { self.to_mat() * rhs }
}
impl<'a, T: Copy + PartialEq, const C: usize, const R: usize, const SC: usize, const SR: usize,
     const START_C: usize, const START_R: usize>
    PartialEq for MatView<'a, T, C, R, SC, SR, START_C, START_R> {
    fn eq(&self, other: &Self) -> bool { self.to_mat() == other.to_mat() }
}

/// Original: `MutableMatView<...>` — writable view into a source matrix.
#[derive(Debug)]
pub struct MutableMatView<'a, T, const C: usize, const R: usize, const SC: usize, const SR: usize,
                          const START_C: usize, const START_R: usize> {
    src: &'a mut MatBase<T, SC, SR>,
}
impl<'a, T: Copy, const C: usize, const R: usize, const SC: usize, const SR: usize,
     const START_C: usize, const START_R: usize>
    MutableMatView<'a, T, C, R, SC, SR, START_C, START_R> {
    pub fn get(&self, c: usize, r: usize) -> T { self.src.cols[START_C + c][START_R + r] }
    pub fn set(&mut self, c: usize, r: usize, value: T) {
        self.src.cols[START_C + c][START_R + r] = value;
    }
    pub fn to_mat(&self) -> MatBase<T, C, R> {
        let mut cols = [[self.get(0, 0); R]; C];
        for c in 0..C { for r in 0..R { cols[c][r] = self.get(c, r); } }
        MatBase { cols }
    }
    /// Original: assignment from a matrix into the view.
    pub fn assign(&mut self, mat: MatBase<T, C, R>) {
        for c in 0..C { for r in 0..R { self.set(c, r, mat.cols[c][r]); } }
    }
}

/// Original: `fetch_soa_component<I>(MatBase)`; component count is `C * R`.
pub fn fetch_soa_component<T: Copy, const C: usize, const R: usize, const I: usize>(
    mat: &MatBase<T, C, R>) -> T { mat.cols[I / R][I % R] }

pub type Float2x2 = MatBase<f32, 2, 2>; pub type Float2x3 = MatBase<f32, 2, 3>;
pub type Float2x4 = MatBase<f32, 2, 4>; pub type Float3x2 = MatBase<f32, 3, 2>;
pub type Float3x3 = MatBase<f32, 3, 3>; pub type Float3x4 = MatBase<f32, 3, 4>;
pub type Float4x2 = MatBase<f32, 4, 2>; pub type Float4x3 = MatBase<f32, 4, 3>;
pub type Float4x4 = MatBase<f32, 4, 4>;
pub type Double2x2 = MatBase<f64, 2, 2>; pub type Double2x3 = MatBase<f64, 2, 3>;
pub type Double2x4 = MatBase<f64, 2, 4>; pub type Double3x2 = MatBase<f64, 3, 2>;
pub type Double3x3 = MatBase<f64, 3, 3>; pub type Double3x4 = MatBase<f64, 3, 4>;
pub type Double4x2 = MatBase<f64, 4, 2>; pub type Double4x3 = MatBase<f64, 4, 3>;
pub type Double4x4 = MatBase<f64, 4, 4>;

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn multiply_and_identity() {
        let m = Float3x3::new([1.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 3.0]);
        assert_eq!(m * Float3x3::identity(), m);
        assert_eq!(m.mul_vec([1.0, 1.0, 1.0]), [1.0, 2.0, 3.0]);
        assert_eq!(m.vec_mul([1.0, 1.0, 1.0]), [1.0, 2.0, 3.0]);
        assert_eq!(m.transpose(), m);
    }
    #[test] fn views_and_resize() {
        let mut m = Float4x4::identity();
        m[3] = [1.0, 2.0, 3.0, 1.0];
        assert_eq!(m.location(), [1.0, 2.0, 3.0]);
        assert_eq!(m.view::<3, 3, 0, 0>().to_mat(), Float3x3::identity());
        m.view_mut::<3, 3, 0, 0>().assign(Float3x3::diagonal(2.0));
        assert_eq!(m[1][1], 2.0);
        let big: Float4x4 = Float3x3::identity().resized(0.0, 1.0);
        assert_eq!(big, Float4x4::identity());
    }
}
