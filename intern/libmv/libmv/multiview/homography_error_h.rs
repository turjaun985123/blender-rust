//! Rust port of upstream Blender file `intern/libmv/libmv/multiview/homography_error.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/multiview/homography_error.h";
pub const ORIGINAL_LINES: u32 = 250;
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

/// Error functors for 2D homography estimation (homography2D namespace
/// upstream). Each returns squared distances summed over the terms shown.
pub mod homography2d {
    use super::*;
    /// ||x2 - H x1||^2 (forward transfer only).
    pub struct AsymmetricError;
    impl AsymmetricError {
        pub fn error(h: &Mat3, x1: &Vec2, x2: &Vec2) -> f64 {
            let p = homogeneous_to_euclidean2(
                &mat3_vec(h, &[x1[0], x1[1], 1.0]));
            (p[0]-x2[0]).powi(2) + (p[1]-x2[1]).powi(2)
        }
    }
    /// ||x2 - H x1||^2 + ||x1 - H^-1 x2||^2.
    pub struct SymmetricError;
    impl SymmetricError {
        pub fn error(h: &Mat3, x1: &Vec2, x2: &Vec2) -> f64 {
            let fwd = AsymmetricError::error(h, x1, x2);
            match mat3_inverse(h) {
                Some(inv) => fwd + AsymmetricError::error(&inv, x2, x1),
                None => f64::INFINITY,
            }
        }
    }
    /// Algebraic error ||x2 cross H x1||^2 (first two components).
    pub struct AlgebraicError;
    impl AlgebraicError {
        pub fn error(h: &Mat3, x1: &Vec2, x2: &Vec2) -> f64 {
            let p = mat3_vec(h, &[x1[0], x1[1], 1.0]);
            let c = cross(&[x2[0], x2[1], 1.0], &p);
            c[0]*c[0] + c[1]*c[1]
        }
    }
}
/// Symmetric geometric distance sqrt(||x2-Hx1||^2 + ||x1-H^-1 x2||^2).
pub fn symmetric_geometric_distance(h: &Mat3, x1: &Vec2, x2: &Vec2) -> f64 {
    homography2d::SymmetricError::error(h, x1, x2).sqrt()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn identity_zero_error() {
        let x = [3.0, 4.0];
        assert_eq!(homography2d::AsymmetricError::error(&MAT3_IDENTITY, &x, &x), 0.0);
        assert_eq!(symmetric_geometric_distance(&MAT3_IDENTITY, &x, &x), 0.0);
    }
    #[test] fn translation_error() {
        let h = [[1.0,0.0,2.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
        // forward: (2,0)->(4,0) vs (2,0): 4 ; backward: (2,0)->(0,0) vs (2,0): 4
        assert!((homography2d::SymmetricError::error(&h, &[2.0,0.0], &[2.0,0.0]) - 8.0).abs() < 1e-12);
        assert!((homography2d::AlgebraicError::error(&h, &[2.0,0.0], &[2.0,0.0]) - 4.0).abs() < 1e-12);
    }
}
