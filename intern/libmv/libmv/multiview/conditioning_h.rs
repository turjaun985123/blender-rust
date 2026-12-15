//! Rust port of upstream Blender file `intern/libmv/libmv/multiview/conditioning.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/multiview/conditioning.h";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";
// Declarations from conditioning.h; implementations reproduced so the
// header port is self-contained (see conditioning_cc.rs).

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

fn mean_and_variance(points: &[Vec2]) -> (Vec2, Vec2) {
    let n = points.len().max(1) as f64;
    let mut mean = [0.0, 0.0];
    for p in points { mean[0] += p[0]; mean[1] += p[1]; }
    mean[0] /= n; mean[1] /= n;
    let mut var = [0.0, 0.0];
    for p in points {
        var[0] += (p[0]-mean[0]).powi(2);
        var[1] += (p[1]-mean[1]).powi(2);
    }
    var[0] /= n; var[1] /= n;
    (mean, var)
}
/// Anisotropic preconditioner: per-axis scale sqrt(2/variance), centred on
/// the mean. Degenerate axes (variance < 1e-8) fall back to factor 1 and
/// mean 1, exactly as upstream.
pub fn preconditioner_from_points(points: &[Vec2]) -> Mat3 {
    let (mut mean, variance) = mean_and_variance(points);
    let mut xfactor = (2.0 / variance[0]).sqrt();
    let mut yfactor = (2.0 / variance[1]).sqrt();
    if variance[0] < 1e-8 { xfactor = 1.0; mean[0] = 1.0; }
    if variance[1] < 1e-8 { yfactor = 1.0; mean[1] = 1.0; }
    [[xfactor, 0.0, -xfactor*mean[0]],
     [0.0, yfactor, -yfactor*mean[1]],
     [0.0, 0.0, 1.0]]
}
/// Isotropic preconditioner: single scale sqrt(2/||variance||).
pub fn isotropic_preconditioner_from_points(points: &[Vec2]) -> Mat3 {
    let (mut mean, variance) = mean_and_variance(points);
    let var_norm = (variance[0]*variance[0] + variance[1]*variance[1]).sqrt();
    let mut factor = (2.0 / var_norm).sqrt();
    if var_norm < 1e-8 { factor = 1.0; mean = [1.0, 1.0]; }
    [[factor, 0.0, -factor*mean[0]],
     [0.0, factor, -factor*mean[1]],
     [0.0, 0.0, 1.0]]
}
pub fn apply_transformation_to_points(points: &[Vec2], t: &Mat3) -> Vec<Vec2> {
    points.iter().map(|p| {
        homogeneous_to_euclidean2(&mat3_vec(t, &[p[0], p[1], 1.0]))
    }).collect()
}
pub fn normalize_points(points: &[Vec2]) -> (Vec<Vec2>, Mat3) {
    let t = preconditioner_from_points(points);
    (apply_transformation_to_points(points, &t), t)
}
pub fn normalize_isotropic_points(points: &[Vec2]) -> (Vec<Vec2>, Mat3) {
    let t = isotropic_preconditioner_from_points(points);
    (apply_transformation_to_points(points, &t), t)
}
/// Unnormalizer for homography-like models: H = T2^-1 * H * T1.
pub struct UnnormalizerI;
impl UnnormalizerI {
    pub fn unnormalize(t1: &Mat3, t2: &Mat3, h: &Mat3) -> Mat3 {
        let t2_inv = mat3_inverse(t2).unwrap_or(MAT3_IDENTITY);
        mat3_mul(&mat3_mul(&t2_inv, h), t1)
    }
}
/// Unnormalizer for fundamental-like models: F = T2^T * F * T1.
pub struct UnnormalizerT;
impl UnnormalizerT {
    pub fn unnormalize(t1: &Mat3, t2: &Mat3, h: &Mat3) -> Mat3 {
        mat3_mul(&mat3_mul(&mat3_transpose(t2), h), t1)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn pts() -> Vec<Vec2> { vec![[0.0,0.0],[2.0,0.0],[0.0,2.0],[2.0,2.0]] }
    #[test] fn normalized_mean_zero() {
        let (n, _t) = normalize_points(&pts());
        let mx: f64 = n.iter().map(|p| p[0]).sum::<f64>() / 4.0;
        let my: f64 = n.iter().map(|p| p[1]).sum::<f64>() / 4.0;
        assert!(mx.abs() < 1e-12 && my.abs() < 1e-12);
    }
    #[test] fn isotropic_scale() {
        // variance per axis = 1, var_norm = sqrt(2), factor = sqrt(2/sqrt(2))
        let t = isotropic_preconditioner_from_points(&pts());
        assert!((t[0][0] - (2.0f64/2.0f64.sqrt()).sqrt()).abs() < 1e-12);
        assert_eq!(t[0][0], t[1][1]);
    }
    #[test] fn degenerate_points() {
        let t = preconditioner_from_points(&[[5.0, 5.0], [5.0, 5.0]]);
        assert_eq!(t, [[1.0,0.0,-1.0],[0.0,1.0,-1.0],[0.0,0.0,1.0]]);
    }
    #[test] fn unnormalizers() {
        let t1 = [[2.0,0.0,1.0],[0.0,2.0,0.0],[0.0,0.0,1.0]];
        let h = MAT3_IDENTITY;
        assert_eq!(UnnormalizerI::unnormalize(&t1, &MAT3_IDENTITY, &h), t1);
        assert_eq!(UnnormalizerT::unnormalize(&MAT3_IDENTITY, &t1, &h),
                   mat3_transpose(&t1));
    }
}
