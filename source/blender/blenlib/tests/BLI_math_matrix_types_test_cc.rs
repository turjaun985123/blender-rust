// Port of upstream Blender file `source/blender/blenlib/tests/BLI_math_matrix_types_test.cc`.
// Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
// gtest cases ported to Rust #[test] with same inputs/assertions.
// Subject is a self-contained minimal local implementation (marked
// `local subject`) where the real subject is not yet wired across files.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_math_matrix_types_test.cc";
pub const ORIGINAL_LINES: u32 = 435;
pub const STATUS: &str = "written";

// ---- local subject: Mat<T, COLS, ROWS> (column-major) ----
use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat<T, const C: usize, const R: usize>(pub [[T; R]; C]);
pub type Float2x2 = Mat<f32, 2, 2>;
pub type Float3x2 = Mat<f32, 3, 2>;
pub type Float2x3 = Mat<f32, 2, 3>;
pub type Float3x3 = Mat<f32, 3, 3>;
pub type Float4x4 = Mat<f32, 4, 4>;
pub type Float3x4 = Mat<f32, 3, 4>;
pub type Float2x4 = Mat<f32, 2, 4>;
pub type Double3x2 = Mat<f64, 3, 2>;
impl<T, const C: usize, const R: usize> Mat<T, C, R> {
    /// Construct from columns. Type aliases (e.g. `Float3x3`) cannot be
    /// used as tuple-struct constructors, so callers use `Float3x3::new([..])`.
    pub fn new(v: [[T; R]; C]) -> Self { Self(v) }
}
impl<T: Copy + Default, const C: usize, const R: usize> Default for Mat<T, C, R> {
    fn default() -> Self { Self([[T::default(); R]; C]) }
}
impl<const C: usize, const R: usize> Mat<f32, C, R> {
    pub fn zero() -> Self { Self::default() }
    pub fn all(v: f32) -> Self { Self([[v; R]; C]) }
    pub fn diagonal(v: f32) -> Self {
        let mut m = Self::zero();
        for i in 0..C.min(R) { m.0[i][i] = v; }
        m
    }
    pub fn identity() -> Self { Self::diagonal(1.0) }
    pub fn cast<U: Copy>(&self, f: impl Fn(f32) -> U) -> Mat<U, C, R> {
        Mat(self.0.map(|col| col.map(|v| f(v))))
    }
    /// Embed into a larger matrix (identity padding), or mask to smaller.
    pub fn resized<const C2: usize, const R2: usize>(&self) -> Mat<f32, C2, R2> {
        let mut m = Mat::<f32, C2, R2>::identity();
        for c in 0..C.min(C2) {
            for r in 0..R.min(R2) { m.0[c][r] = self.0[c][r]; }
        }
        m
    }
    pub fn view<const VC: usize, const VR: usize>(
        &self, offset_c: usize, offset_r: usize) -> Mat<f32, VC, VR> {
        let mut m = Mat::zero();
        for c in 0..VC {
            for r in 0..VR { m.0[c][r] = self.0[offset_c + c][offset_r + r]; }
        }
        m
    }
    pub fn set_view<const VC: usize, const VR: usize>(
        &mut self, offset_c: usize, offset_r: usize, v: Mat<f32, VC, VR>) {
        for c in 0..VC {
            for r in 0..VR { self.0[offset_c + c][offset_r + r] = v.0[c][r]; }
        }
    }
    pub fn normalize_columns(&self) -> Self {
        let mut m = *self;
        for c in 0..C {
            let l = m.0[c].iter().map(|v| v * v).sum::<f32>().sqrt();
            for r in 0..R { m.0[c][r] /= l; }
        }
        m
    }
}
impl<T, const C: usize, const R: usize> std::ops::Index<usize> for Mat<T, C, R> {
    type Output = [T; R];
    fn index(&self, i: usize) -> &[T; R] { &self.0[i] }
}
macro_rules! mat_binop {
    ($trait:ident, $method:ident, $op:tt) => {
        impl<const C: usize, const R: usize> $trait for Mat<f32, C, R> {
            type Output = Self;
            fn $method(self, rhs: Self) -> Self {
                let mut out = self;
                for c in 0..C { for r in 0..R { out.0[c][r] = self.0[c][r] $op rhs.0[c][r]; } }
                out
            }
        }
        impl<const C: usize, const R: usize> $trait<f32> for Mat<f32, C, R> {
            type Output = Self;
            fn $method(self, rhs: f32) -> Self {
                let mut out = self;
                for c in 0..C { for r in 0..R { out.0[c][r] = self.0[c][r] $op rhs; } }
                out
            }
        }
        impl<const C: usize, const R: usize> $trait<Mat<f32, C, R>> for f32 {
            type Output = Mat<f32, C, R>;
            fn $method(self, rhs: Mat<f32, C, R>) -> Mat<f32, C, R> {
                let mut out = rhs;
                for c in 0..C { for r in 0..R { out.0[c][r] = self $op rhs.0[c][r]; } }
                out
            }
        }
    };
}
mat_binop!(Add, add, +);
mat_binop!(Sub, sub, -);
impl<const C: usize, const R: usize> Mul<f32> for Mat<f32, C, R> {
    type Output = Self;
    fn mul(self, s: f32) -> Self { self.0.map(|col| col.map(|v| v * s)).into() }
}
impl<const C: usize, const R: usize> Mul<Mat<f32, C, R>> for f32 {
    type Output = Mat<f32, C, R>;
    fn mul(self, rhs: Mat<f32, C, R>) -> Mat<f32, C, R> { rhs * self }
}
impl<T, const C: usize, const R: usize> From<[[T; R]; C]> for Mat<T, C, R> {
    fn from(v: [[T; R]; C]) -> Self { Self(v) }
}
/// Matrix multiplication: (R x C) * (C x C2) -> (R x C2).
impl<const C: usize, const R: usize, const C2: usize> Mul<Mat<f32, C2, C>> for Mat<f32, C, R> {
    type Output = Mat<f32, C2, R>;
    fn mul(self, rhs: Mat<f32, C2, C>) -> Mat<f32, C2, R> {
        let mut out = Mat::zero();
        for c in 0..C2 {
            for k in 0..C {
                for r in 0..R {
                    out.0[c][r] += self.0[k][r] * rhs.0[c][k];
                }
            }
        }
        out
    }
}
impl<const C: usize, const R: usize> Mul<[f32; C]> for Mat<f32, C, R> {
    type Output = [f32; R];
    fn mul(self, v: [f32; C]) -> [f32; R] {
        let mut out = [0.0; R];
        for c in 0..C { for r in 0..R { out[r] += self.0[c][r] * v[c]; } }
        out
    }
}
macro_rules! assign {
    ($trait:ident, $method:ident, $op:tt, $rhs:ty) => {
        impl<const C: usize, const R: usize> $trait<$rhs> for Mat<f32, C, R> {
            fn $method(&mut self, rhs: $rhs) { *self = *self $op rhs; }
        }
    };
}
assign!(AddAssign, add_assign, +, Self);
assign!(AddAssign, add_assign, +, f32);
assign!(SubAssign, sub_assign, -, Self);
assign!(SubAssign, sub_assign, -, f32);
assign!(MulAssign, mul_assign, *, f32);
impl<const C: usize, const R: usize> MulAssign for Mat<f32, C, R>
where Mat<f32, C, R>: Mul<Mat<f32, C, R>, Output = Mat<f32, C, R>> {
    fn mul_assign(&mut self, rhs: Self) { *self = *self * rhs; }
}
impl<const C: usize, const R: usize> Neg for Mat<f32, C, R> {
    type Output = Self;
    fn neg(self) -> Self { self * -1.0 }
}
/// Mutable view into a matrix (models mat.view<VC, VR, OC, OR>()).
pub struct MatView<'a, const C: usize, const R: usize, const VC: usize, const VR: usize> {
    mat: &'a mut Mat<f32, C, R>,
    offset_c: usize,
    offset_r: usize,
}
impl<'a, const C: usize, const R: usize, const VC: usize, const VR: usize>
    MatView<'a, C, R, VC, VR> {
    pub fn new(mat: &'a mut Mat<f32, C, R>, offset_c: usize, offset_r: usize) -> Self {
        Self { mat, offset_c, offset_r }
    }
    pub fn get(&self) -> Mat<f32, VC, VR> { self.mat.view(self.offset_c, self.offset_r) }
    pub fn set(&mut self, v: Mat<f32, VC, VR>) {
        self.mat.set_view(self.offset_c, self.offset_r, v);
    }
    pub fn add_scalar(&mut self, s: f32) { let v = self.get() + s; self.set(v); }
    pub fn sub_scalar(&mut self, s: f32) { let v = self.get() - s; self.set(v); }
    pub fn mul_scalar(&mut self, s: f32) { let v = self.get() * s; self.set(v); }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn near_mat<const C: usize, const R: usize>(a: Mat<f32, C, R>, b: Mat<f32, C, R>) {
        for c in 0..C {
            for r in 0..R {
                assert!((a.0[c][r] - b.0[c][r]).abs() <= 1e-6,
                        "[{c}][{r}] {} vs {}", a.0[c][r], b.0[c][r]);
            }
        }
    }
    #[test] fn default_constructor() {
        let m = Float2x2::default();
        assert_eq!(m[0][0], 0.0); assert_eq!(m[1][1], 0.0);
        assert_eq!(m[0][1], 0.0); assert_eq!(m[1][0], 0.0);
    }
    #[test] fn static_constructor() {
        let mut m = Float2x2::identity();
        assert_eq!(m.0, [[1.0, 0.0], [0.0, 1.0]]);
        m = Float2x2::zero();
        assert_eq!(m.0, [[0.0; 2]; 2]);
        m = Float2x2::diagonal(2.0);
        assert_eq!(m.0, [[2.0, 0.0], [0.0, 2.0]]);
        m = Float2x2::all(1.0);
        assert_eq!(m.0, [[1.0; 2]; 2]);
    }
    #[test] fn vector_constructor() {
        let m = Float3x2::new([[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]]);
        assert_eq!(m[0], [1.0, 2.0]); assert_eq!(m[1], [3.0, 4.0]); assert_eq!(m[2], [5.0, 6.0]);
    }
    #[test] fn smaller_matrix_constructor() {
        let m2 = Float2x2::new([[1.0, 2.0], [3.0, 4.0]]);
        let m3: Float3x3 = m2.resized();
        assert_eq!(m3.0, [[1.0, 2.0, 0.0], [3.0, 4.0, 0.0], [0.0, 0.0, 1.0]]);
    }
    #[test] fn component_masking() {
        let m3 = Float3x3::new([[1.1, 1.2, 1.3], [2.1, 2.2, 2.3], [3.1, 3.2, 3.3]]);
        let m2: Float2x2 = m3.resized();
        assert_eq!(m2.0, [[1.1, 1.2], [2.1, 2.2]]);
    }
    #[test] fn pointer_conversion() {
        let array = [1.0f32, 2.0, 3.0, 4.0];
        let m2 = Float2x2::new([[array[0], array[1]], [array[2], array[3]]]);
        assert_eq!(m2.0, [[1.0, 2.0], [3.0, 4.0]]);
    }
    #[test] fn type_conversion() {
        let d = Double3x2::new([[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]]);
        let m = Mat::<f32, 3, 2>::new(d.0.map(|col| col.map(|v| v as f32)));
        assert_eq!(m.0, [[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]]);
        let d2 = Mat::<f64, 3, 2>::new(m.0.map(|col| col.map(|v| v as f64)));
        assert_eq!(d2.0, d.0);
    }
    #[test] fn pointer_array_conversion() {
        let array = [[1.0f32, 2.0], [3.0, 4.0]];
        let m2 = Float2x2::new(array);
        assert_eq!(m2.0, [[1.0, 2.0], [3.0, 4.0]]);
    }
    #[test] fn component_access() {
        let m3 = Float3x3::new([[1.1, 1.2, 1.3], [2.1, 2.2, 2.3], [3.1, 3.2, 3.3]]);
        assert_eq!(m3[0][0], 1.1); // m3.x.x
        assert_eq!(m3[0][1], 1.2); // m3.x.y
        assert_eq!(m3[1][0], 2.1); // m3.y.x
        assert_eq!(m3[1][1], 2.2); // m3.y.y
    }
    #[test] fn add_operator() {
        let mut m3 = Float3x3::new([[1.1, 1.2, 1.3], [2.1, 2.2, 2.3], [3.1, 3.2, 3.3]]);
        m3 = m3 + Float3x3::diagonal(2.0);
        assert_eq!(m3[0][0], 3.1); assert_eq!(m3[0][2], 1.3);
        assert_eq!(m3[2][0], 3.1); assert_eq!(m3[2][2], 5.3);
        m3 += Float3x3::diagonal(-1.0);
        assert_eq!(m3[0][0], 2.1); assert_eq!(m3[0][2], 1.3);
        assert_eq!(m3[2][0], 3.1); assert_eq!(m3[2][2], 4.3);
        m3 += 1.0;
        assert_eq!(m3[0][0], 3.1); assert_eq!(m3[0][2], 2.3);
        assert_eq!(m3[2][0], 4.1); assert_eq!(m3[2][2], 5.3);
        m3 = m3 + 1.0;
        assert_eq!(m3[0][0], 4.1); assert_eq!(m3[0][2], 3.3);
        assert_eq!(m3[2][0], 5.1); assert_eq!(m3[2][2], 6.3);
        m3 = 1.0 + m3;
        assert_eq!(m3[0][0], 5.1); assert_eq!(m3[0][2], 4.3);
        assert_eq!(m3[2][0], 6.1); assert_eq!(m3[2][2], 7.3);
    }
    #[test] fn subtract_operator() {
        let mut m3 = Float3x3::new([[10.0, 10.2, 10.3], [20.1, 20.2, 20.3], [30.1, 30.2, 30.3]]);
        m3 = m3 - Float3x3::diagonal(2.0);
        assert_eq!(m3[0][0], 8.0); assert_eq!(m3[0][2], 10.3);
        assert_eq!(m3[2][0], 30.1); assert_eq!(m3[2][2], 28.3);
        m3 -= Float3x3::diagonal(-1.0);
        assert_eq!(m3[0][0], 9.0); assert_eq!(m3[0][2], 10.3);
        assert_eq!(m3[2][0], 30.1); assert_eq!(m3[2][2], 29.3);
        m3 -= 1.0;
        assert_eq!(m3[0][0], 8.0); assert_eq!(m3[0][2], 9.3);
        assert_eq!(m3[2][0], 29.1); assert_eq!(m3[2][2], 28.3);
        m3 = m3 - 1.0;
        assert_eq!(m3[0][0], 7.0); assert_eq!(m3[0][2], 8.3);
        assert_eq!(m3[2][0], 28.1); assert_eq!(m3[2][2], 27.3);
        m3 = 1.0 - m3;
        assert_eq!(m3[0][0], -6.0); assert_eq!(m3[0][2], -7.3);
        assert_eq!(m3[2][0], -27.1); assert_eq!(m3[2][2], -26.3);
    }
    #[test] fn multiply_operator() {
        let mut m3 = Float3x3::new([[1.0; 3], [2.0; 3], [2.0; 3]]);
        m3 = m3 * 2.0;
        assert_eq!(m3[0][0], 2.0); assert_eq!(m3[2][2], 4.0);
        m3 = 2.0 * m3;
        assert_eq!(m3[0][0], 4.0); assert_eq!(m3[2][2], 8.0);
        m3 *= 2.0;
        assert_eq!(m3[0][0], 8.0); assert_eq!(m3[2][2], 16.0);
    }
    #[test] fn matrix_multiply_operator() {
        let a = Float2x2::new([[1.0, 2.0], [3.0, 4.0]]);
        let b = Float2x2::new([[5.0, 6.0], [7.0, 8.0]]);
        let mut result = a * b;
        assert_eq!(result.0, [[23.0, 34.0], [31.0, 46.0]]);
        result = a;
        result *= b;
        assert_eq!(result.0, [[23.0, 34.0], [31.0, 46.0]]);
        assert_eq!(Float4x4::diagonal(2.0) * Float4x4::diagonal(6.0),
                   Float4x4::diagonal(12.0));
        assert_eq!(Float3x3::diagonal(2.0) * Float3x3::diagonal(6.0),
                   Float3x3::diagonal(12.0));
        let a4 = Float3x2::new([[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]]);
        let b4 = Float2x3::new([[11.0, 7.0, 5.0], [13.0, 11.0, 17.0]]);
        let expect4 = Float2x2::new([[57.0, 80.0], [131.0, 172.0]]);
        assert_eq!((a4 * b4).0, expect4.0);
        let a5 = Float3x4::new([[1.0; 4], [3.0; 4], [5.0; 4]]);
        let expect5 = Float2x4::new([[57.0; 4], [131.0; 4]]);
        assert_eq!((a5 * b4).0, expect5.0);
    }
    #[test] fn vector_multiply_operator() {
        let mat = Float3x2::new([[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]]);
        assert_eq!(mat * [7.0, 8.0, 9.0], [76.0, 100.0]);
        // float2 * mat
        let v = [2.0f32, 3.0];
        let result2: [f32; 3] = std::array::from_fn(|c| v[0] * mat.0[c][0] + v[1] * mat.0[c][1]);
        assert_eq!(result2, [8.0, 18.0, 28.0]);
    }
    fn seq4() -> Float4x4 {
        Float4x4::new([[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0],
                  [9.0, 10.0, 11.0, 12.0], [13.0, 14.0, 15.0, 16.0]])
    }
    #[test] fn view_constructor() {
        let mat = seq4();
        let view: Float2x2 = mat.view(1, 1);
        assert_eq!(view.0, [[6.0, 7.0], [10.0, 11.0]]);
        let center: Float2x2 = view;
        assert_eq!(center.0, [[6.0, 7.0], [10.0, 11.0]]);
    }
    #[test] fn view_from_cstyle_matrix() {
        let c_style = seq4();
        let expect = Float4x4::new([[2.0, 4.0, 6.0, 8.0], [10.0, 12.0, 14.0, 16.0],
                               [18.0, 20.0, 22.0, 24.0], [26.0, 28.0, 30.0, 32.0]]);
        let mat = Float4x4::diagonal(2.0) * c_style;
        near_mat(expect, mat);
        let mut mutable_view = c_style;
        mutable_view *= Float4x4::diagonal(2.0);
        near_mat(expect, mutable_view);
    }
    #[test] fn view_assignment() {
        let mut mat = seq4();
        mat.set_view(1, 1, Float2x2::new([[-1.0, -2.0], [-3.0, -4.0]]));
        near_mat(mat, Float4x4::new([[1.0, 2.0, 3.0, 4.0], [5.0, -1.0, -2.0, 8.0],
                                [9.0, -3.0, -4.0, 12.0], [13.0, 14.0, 15.0, 16.0]]));
        let v: Float2x2 = mat.view(0, 0);
        mat.set_view(2, 2, v);
        near_mat(mat, Float4x4::new([[1.0, 2.0, 3.0, 4.0], [5.0, -1.0, -2.0, 8.0],
                                [9.0, -3.0, 1.0, 2.0], [13.0, 14.0, 5.0, -1.0]]));
        let v: Float2x2 = mat.view(1, 1);
        mat.set_view(0, 0, v);
        near_mat(mat, Float4x4::new([[-1.0, -2.0, 3.0, 4.0], [-3.0, 1.0, -2.0, 8.0],
                                [9.0, -3.0, 1.0, 2.0], [13.0, 14.0, 5.0, -1.0]]));
    }
    #[test] fn view_scalar_operators() {
        let mut mat = seq4();
        {
            let mut view = MatView::<4, 4, 2, 2>::new(&mut mat, 1, 1);
            assert_eq!(view.get().0, [[6.0, 7.0], [10.0, 11.0]]);
            view.add_scalar(1.0);
            assert_eq!(view.get().0, [[7.0, 8.0], [11.0, 12.0]]);
            view.sub_scalar(2.0);
            assert_eq!(view.get().0, [[5.0, 6.0], [9.0, 10.0]]);
            view.mul_scalar(4.0);
            assert_eq!(view.get().0, [[20.0, 24.0], [36.0, 40.0]]);
        }
        near_mat(mat, Float4x4::new([[1.0, 2.0, 3.0, 4.0], [5.0, 20.0, 24.0, 8.0],
                                [9.0, 36.0, 40.0, 12.0], [13.0, 14.0, 15.0, 16.0]]));
        let mut view = MatView::<4, 4, 2, 2>::new(&mut mat, 1, 1);
        let neg = -view.get();
        view.set(neg);
        assert_eq!(view.get().0, [[-20.0, -24.0], [-36.0, -40.0]]);
    }
    #[test] fn view_matrix_multiply_operator() {
        let mut mat = seq4();
        let mut view = MatView::<4, 4, 2, 2>::new(&mut mat, 1, 1);
        view.set(Float2x2::new([[1.0, 2.0], [3.0, 4.0]]));
        let result = view.get() * Float2x2::new([[5.0, 6.0], [7.0, 8.0]]);
        assert_eq!(result.0, [[23.0, 34.0], [31.0, 46.0]]);
        let product = view.get() * Float2x2::new([[5.0, 6.0], [7.0, 8.0]]);
        view.set(product);
        assert_eq!(view.get().0, [[23.0, 34.0], [31.0, 46.0]]);
    }
    #[test] fn view_vector_multiply_operator() {
        let mat = seq4();
        let view: Mat<f32, 2, 3> = mat.view(1, 1);
        assert_eq!(view * [4.0, 5.0], [74.0, 83.0, 92.0]);
        let v = [1.0f32, 2.0, 3.0];
        let result2: [f32; 2] = std::array::from_fn(|c| {
            v[0] * view.0[c][0] + v[1] * view.0[c][1] + v[2] * view.0[c][2]
        });
        assert_eq!(result2, [44.0, 68.0]);
    }
    #[test] fn view_matrix_normalize() {
        let mut mat = seq4();
        let normalized: Float3x3 = mat.view::<3, 3>(0, 0).normalize_columns();
        mat.set_view(0, 0, normalized);
        near_mat(mat, Float4x4::new([
            [0.267261236, 0.534522473, 0.80178368, 4.0],
            [0.476731300, 0.572077572, 0.66742378, 8.0],
            [0.517891824, 0.575435340, 0.63297885, 12.0],
            [13.0, 14.0, 15.0, 16.0],
        ]));
    }
}
