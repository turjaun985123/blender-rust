//! Rust port of upstream Blender file `intern/libmv/libmv/multiview/two_view_kernel.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/multiview/two_view_kernel.h";
pub const ORIGINAL_LINES: u32 = 134;
pub const STATUS: &str = "written";
pub type Vec2 = [f64; 2];
pub type Vec3 = [f64; 3];
pub type Vec4 = [f64; 4];
pub type Mat3 = [[f64; 3]; 3];
pub type Mat34 = [[f64; 4]; 3];
pub const MAT3_IDENTITY: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
pub fn mat3_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut o = [[0.0;3];3];
    for i in 0..3 { for j in 0..3 { o[i][j] = a[i][0]*b[0][j]+a[i][1]*b[1][j]+a[i][2]*b[2][j]; } }
    o
}
pub fn mat3_vec(a: &Mat3, v: &Vec3) -> Vec3 {
    [a[0][0]*v[0]+a[0][1]*v[1]+a[0][2]*v[2],
     a[1][0]*v[0]+a[1][1]*v[1]+a[1][2]*v[2],
     a[2][0]*v[0]+a[2][1]*v[1]+a[2][2]*v[2]]
}
pub fn mat3_transpose(a: &Mat3) -> Mat3 {
    [[a[0][0],a[1][0],a[2][0]],[a[0][1],a[1][1],a[2][1]],[a[0][2],a[1][2],a[2][2]]]
}
pub fn mat3_det(a: &Mat3) -> f64 {
    a[0][0]*(a[1][1]*a[2][2]-a[1][2]*a[2][1])
    - a[0][1]*(a[1][0]*a[2][2]-a[1][2]*a[2][0])
    + a[0][2]*(a[1][0]*a[2][1]-a[1][1]*a[2][0])
}
pub fn mat3_inverse(a: &Mat3) -> Option<Mat3> {
    let d = mat3_det(a);
    if d.abs() < 1e-300 { return None; }
    let inv = 1.0 / d;
    Some([
        [(a[1][1]*a[2][2]-a[1][2]*a[2][1])*inv, (a[0][2]*a[2][1]-a[0][1]*a[2][2])*inv, (a[0][1]*a[1][2]-a[0][2]*a[1][1])*inv],
        [(a[1][2]*a[2][0]-a[1][0]*a[2][2])*inv, (a[0][0]*a[2][2]-a[0][2]*a[2][0])*inv, (a[0][2]*a[1][0]-a[0][0]*a[1][2])*inv],
        [(a[1][0]*a[2][1]-a[1][1]*a[2][0])*inv, (a[0][1]*a[2][0]-a[0][0]*a[2][1])*inv, (a[0][0]*a[1][1]-a[0][1]*a[1][0])*inv],
    ])
}
pub fn mat3_scale(a: &Mat3, s: f64) -> Mat3 {
    let mut o = *a; for r in o.iter_mut() { for v in r.iter_mut() { *v *= s; } } o
}
pub fn mat3_frobenius(a: &Mat3) -> f64 {
    a.iter().flatten().map(|v| v*v).sum::<f64>().sqrt()
}
pub fn cross(a: &Vec3, b: &Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn dot3(a: &Vec3, b: &Vec3) -> f64 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn norm3(a: &Vec3) -> f64 { dot3(a,a).sqrt() }
pub fn skew(v: &Vec3) -> Mat3 {
    [[0.0,-v[2],v[1]],[v[2],0.0,-v[0]],[-v[1],v[0],0.0]]
}
pub fn homogeneous_to_euclidean2(h: &Vec3) -> Vec2 {
    if h[2].abs() < 1e-300 { [0.0,0.0] } else { [h[0]/h[2], h[1]/h[2]] }
}

/// Solver trait for two-view kernels: minimum sample count + model solver.
pub trait TwoViewSolver {
    const MINIMUM_SAMPLES: usize;
    fn solve(x1: &[Vec2], x2: &[Vec2]) -> Vec<Mat3>;
}
/// Error trait: per-correspondence squared error of a model.
pub trait TwoViewError {
    fn error(model: &Mat3, x1: &Vec2, x2: &Vec2) -> f64;
}
fn preconditioner(points: &[Vec2]) -> Mat3 {
    let n = points.len().max(1) as f64;
    let mut mean = [0.0,0.0];
    for p in points { mean[0]+=p[0]; mean[1]+=p[1]; }
    mean[0]/=n; mean[1]/=n;
    let mut var = [0.0,0.0];
    for p in points { var[0]+=(p[0]-mean[0]).powi(2); var[1]+=(p[1]-mean[1]).powi(2); }
    var[0]/=n; var[1]/=n;
    let mut fx = (2.0/var[0]).sqrt();
    let mut fy = (2.0/var[1]).sqrt();
    if var[0] < 1e-8 { fx = 1.0; mean[0] = 1.0; }
    if var[1] < 1e-8 { fy = 1.0; mean[1] = 1.0; }
    [[fx,0.0,-fx*mean[0]],[0.0,fy,-fy*mean[1]],[0.0,0.0,1.0]]
}
fn isotropic_preconditioner(points: &[Vec2]) -> Mat3 {
    let n = points.len().max(1) as f64;
    let mut mean = [0.0,0.0];
    for p in points { mean[0]+=p[0]; mean[1]+=p[1]; }
    mean[0]/=n; mean[1]/=n;
    let mut var = [0.0,0.0];
    for p in points { var[0]+=(p[0]-mean[0]).powi(2); var[1]+=(p[1]-mean[1]).powi(2); }
    var[0]/=n; var[1]/=n;
    let var_norm = (var[0]*var[0]+var[1]*var[1]).sqrt();
    let mut factor = (2.0/var_norm).sqrt();
    if var_norm < 1e-8 { factor = 1.0; mean = [1.0,1.0]; }
    [[factor,0.0,-factor*mean[0]],[0.0,factor,-factor*mean[1]],[0.0,0.0,1.0]]
}
fn apply_t(points: &[Vec2], t: &Mat3) -> Vec<Vec2> {
    points.iter().map(|p| homogeneous_to_euclidean2(
        &mat3_vec(t, &[p[0],p[1],1.0]))).collect()
}
/// Unnormalizer kinds (see conditioning): I = T2^-1 H T1, T = T2^T F T1.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnnormalizerKind { I, T }
fn unnormalize(kind: UnnormalizerKind, t1: &Mat3, t2: &Mat3, h: &Mat3) -> Mat3 {
    let left = match kind {
        UnnormalizerKind::I => mat3_inverse(t2).unwrap_or(MAT3_IDENTITY),
        UnnormalizerKind::T => mat3_transpose(t2),
    };
    mat3_mul(&mat3_mul(&left, h), t1)
}
/// NormalizedSolver: normalise points, solve, unnormalise models.
pub struct NormalizedSolver<S> { pub unnormalizer: UnnormalizerKind, _s: std::marker::PhantomData<S> }
impl<S: TwoViewSolver> NormalizedSolver<S> {
    pub fn new(unnormalizer: UnnormalizerKind) -> Self {
        Self { unnormalizer, _s: std::marker::PhantomData }
    }
    pub fn solve(&self, x1: &[Vec2], x2: &[Vec2]) -> Vec<Mat3> {
        let t1 = preconditioner(x1);
        let t2 = preconditioner(x2);
        S::solve(&apply_t(x1,&t1), &apply_t(x2,&t2)).iter()
            .map(|h| unnormalize(self.unnormalizer, &t1, &t2, h)).collect()
    }
}
/// IsotropicNormalizedSolver: same with isotropic preconditioning.
pub struct IsotropicNormalizedSolver<S> { pub unnormalizer: UnnormalizerKind, _s: std::marker::PhantomData<S> }
impl<S: TwoViewSolver> IsotropicNormalizedSolver<S> {
    pub fn new(unnormalizer: UnnormalizerKind) -> Self {
        Self { unnormalizer, _s: std::marker::PhantomData }
    }
    pub fn solve(&self, x1: &[Vec2], x2: &[Vec2]) -> Vec<Mat3> {
        let t1 = isotropic_preconditioner(x1);
        let t2 = isotropic_preconditioner(x2);
        S::solve(&apply_t(x1,&t1), &apply_t(x2,&t2)).iter()
            .map(|h| unnormalize(self.unnormalizer, &t1, &t2, h)).collect()
    }
}
/// Kernel: bundles correspondences with a solver and error metric, the
/// interface robust estimators (RANSAC etc.) consume upstream.
pub struct Kernel<S, E> {
    pub x1: Vec<Vec2>,
    pub x2: Vec<Vec2>,
    _s: std::marker::PhantomData<S>,
    _e: std::marker::PhantomData<E>,
}
impl<S: TwoViewSolver, E: TwoViewError> Kernel<S, E> {
    pub fn new(x1: Vec<Vec2>, x2: Vec<Vec2>) -> Self {
        Self { x1, x2, _s: std::marker::PhantomData, _e: std::marker::PhantomData }
    }
    pub fn minimum_samples(&self) -> usize { S::MINIMUM_SAMPLES }
    pub fn num_samples(&self) -> usize { self.x1.len() }
    /// Solve from the samples at `indices`.
    pub fn solve(&self, indices: &[usize]) -> Vec<Mat3> {
        let sx1: Vec<Vec2> = indices.iter().map(|&i| self.x1[i]).collect();
        let sx2: Vec<Vec2> = indices.iter().map(|&i| self.x2[i]).collect();
        S::solve(&sx1, &sx2)
    }
    pub fn error(&self, model: &Mat3, i: usize) -> f64 {
        E::error(model, &self.x1[i], &self.x2[i])
    }
    pub fn errors(&self, model: &Mat3) -> Vec<f64> {
        (0..self.x1.len()).map(|i| self.error(model, i)).collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    struct IdentitySolver;
    impl TwoViewSolver for IdentitySolver {
        const MINIMUM_SAMPLES: usize = 1;
        fn solve(_x1: &[Vec2], _x2: &[Vec2]) -> Vec<Mat3> { vec![MAT3_IDENTITY] }
    }
    struct ZeroError;
    impl TwoViewError for ZeroError {
        fn error(_m: &Mat3, _a: &Vec2, _b: &Vec2) -> f64 { 0.0 }
    }
    #[test] fn kernel_basics() {
        let k = Kernel::<IdentitySolver, ZeroError>::new(
            vec![[0.0,0.0],[1.0,1.0]], vec![[0.0,0.0],[1.0,1.0]]);
        assert_eq!(k.minimum_samples(), 1);
        assert_eq!(k.num_samples(), 2);
        assert_eq!(k.solve(&[0]).len(), 1);
        assert_eq!(k.errors(&MAT3_IDENTITY), vec![0.0, 0.0]);
    }
    #[test] fn normalized_solver_unnormalizes() {
        let s = NormalizedSolver::<IdentitySolver>::new(UnnormalizerKind::I);
        let models = s.solve(&[[0.0,0.0],[2.0,2.0]], &[[0.0,0.0],[2.0,2.0]]);
        // T2^-1 I T1 with T1 == T2 is identity
        assert_eq!(models[0], MAT3_IDENTITY);
    }
}
