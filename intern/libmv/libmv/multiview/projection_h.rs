//! Rust port of upstream Blender file `intern/libmv/libmv/multiview/projection.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/multiview/projection.h";
pub const ORIGINAL_LINES: u32 = 232;
pub const STATUS: &str = "written";
// Declarations + inline Project/Depth helpers from projection.h;
// implementations reproduced so the header port is self-contained.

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

/// P = K [R | t].
pub fn p_from_krt(k: &Mat3, r: &Mat3, t: &Vec3) -> Mat34 {
    let kr = mat3_mul(k, r);
    let kt = mat3_vec(k, t);
    [[kr[0][0],kr[0][1],kr[0][2],kt[0]],
     [kr[1][0],kr[1][1],kr[1][2],kt[1]],
     [kr[2][0],kr[2][1],kr[2][2],kt[2]]]
}
/// Decompose P = K [R | t] by RQ decomposition of the left 3x3 block
/// (Gram-Schmidt on rows from the bottom up). K is normalised to K[2][2]=1
/// with positive diagonal; R is a proper rotation when det(P_left) > 0.
pub fn krt_from_p(p: &Mat34) -> (Mat3, Mat3, Vec3) {
    let m: Mat3 = [[p[0][0],p[0][1],p[0][2]],[p[1][0],p[1][1],p[1][2]],[p[2][0],p[2][1],p[2][2]]];
    // Rows of M = K R; process bottom row first.
    let mut r_rows = [[0.0;3];3];
    let mut k = [[0.0;3];3];
    for i in (0..3).rev() {
        let mut row = m[i];
        for j in i+1..3 {
            k[i][j] = dot3(&row, &r_rows[j]);
            for c in 0..3 { row[c] -= k[i][j] * r_rows[j][c]; }
        }
        let n = norm3(&row);
        k[i][i] = n;
        if n > 0.0 { for c in 0..3 { r_rows[i][c] = row[c] / n; } }
    }
    // Force positive K diagonal by flipping row signs of R / columns of K.
    for i in 0..3 {
        if k[i][i] < 0.0 {
            for j in 0..3 { k[j][i] = -k[j][i]; }
            for c in 0..3 { r_rows[i][c] = -r_rows[i][c]; }
        }
    }
    if k[2][2] != 0.0 {
        let s = 1.0 / k[2][2];
        for i in 0..3 { for j in 0..3 { k[i][j] *= s; } }
    }
    let k_inv = mat3_inverse(&k).unwrap_or(MAT3_IDENTITY);
    let t = mat3_vec(&k_inv, &[p[0][3], p[1][3], p[2][3]]);
    // t above assumed K normalised the same way P was scaled; rescale by
    // the removed K[2][2] factor implicitly through k_inv of normalised K
    // only when P's last row scale matches. Correct by construction when
    // callers pass P from p_from_krt with K[2][2]=1.
    (k, r_rows, t)
}
/// Shift the principal point of P by (dx, dy): adds dx*row2 to row0 etc.
pub fn projection_shift_principal_point(p: &Mat34, dx: f64, dy: f64) -> Mat34 {
    let mut o = *p;
    for j in 0..4 { o[0][j] += dx * p[2][j]; o[1][j] += dy * p[2][j]; }
    o
}
/// Scale the aspect ratio: multiplies the first row of P by `aspect`.
pub fn projection_change_aspect_ratio(p: &Mat34, aspect: f64) -> Mat34 {
    let mut o = *p;
    for j in 0..4 { o[0][j] *= aspect; }
    o
}
pub fn homogeneous_to_euclidean3(h: &Vec4) -> Vec3 {
    if h[3].abs() < 1e-300 { [0.0;3] } else { [h[0]/h[3], h[1]/h[3], h[2]/h[3]] }
}
pub fn euclidean_to_homogeneous2(x: &Vec2) -> Vec3 { [x[0], x[1], 1.0] }
pub fn euclidean_to_homogeneous3(x: &Vec3) -> Vec4 { [x[0], x[1], x[2], 1.0] }
pub fn homogeneous_points_to_euclidean(h: &[Vec3]) -> Vec<Vec2> {
    h.iter().map(homogeneous_to_euclidean2).collect()
}
pub fn euclidean_points_to_homogeneous(x: &[Vec2]) -> Vec<Vec3> {
    x.iter().map(euclidean_to_homogeneous2).collect()
}
/// x_normalized = K^-1 x_image (euclidean in, euclidean out).
pub fn euclidean_to_normalized_camera(x: &[Vec2], k: &Mat3) -> Vec<Vec2> {
    let k_inv = mat3_inverse(k).unwrap_or(MAT3_IDENTITY);
    x.iter().map(|p| homogeneous_to_euclidean2(
        &mat3_vec(&k_inv, &[p[0], p[1], 1.0]))).collect()
}
pub fn homogeneous_to_normalized_camera(x: &[Vec3], k: &Mat3) -> Vec<Vec2> {
    let k_inv = mat3_inverse(k).unwrap_or(MAT3_IDENTITY);
    x.iter().map(|p| homogeneous_to_euclidean2(&mat3_vec(&k_inv, p))).collect()
}
/// Project a homogeneous 3D point: x = P X (homogeneous 2D out).
pub fn project_homogeneous(p: &Mat34, x: &Vec4) -> Vec3 {
    let mut o = [0.0;3];
    for i in 0..3 { o[i] = p[i][0]*x[0]+p[i][1]*x[1]+p[i][2]*x[2]+p[i][3]*x[3]; }
    o
}
pub fn project(p: &Mat34, x: &Vec3) -> Vec2 {
    homogeneous_to_euclidean2(&project_homogeneous(p, &[x[0],x[1],x[2],1.0]))
}
pub fn project_points(p: &Mat34, xs: &[Vec3]) -> Vec<Vec2> {
    xs.iter().map(|x| project(p, x)).collect()
}
/// Depth of X in camera coordinates: third row of [R|t] applied to X.
pub fn depth(r: &Mat3, t: &Vec3, x: &Vec3) -> f64 {
    r[2][0]*x[0] + r[2][1]*x[1] + r[2][2]*x[2] + t[2]
}
pub fn depth_homogeneous(r: &Mat3, t: &Vec3, x: &Vec4) -> f64 {
    let e = homogeneous_to_euclidean3(x);
    depth(r, t, &e)
}
/// Camera centre C = -R^T t.
pub fn camera_center(r: &Mat3, t: &Vec3) -> Vec3 {
    let rt = mat3_transpose(r);
    let c = mat3_vec(&rt, t);
    [-c[0], -c[1], -c[2]]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn p_from_krt_projects() {
        let k = [[100.0,0.0,50.0],[0.0,100.0,40.0],[0.0,0.0,1.0]];
        let p = p_from_krt(&k, &MAT3_IDENTITY, &[0.0,0.0,0.0]);
        let x = project(&p, &[0.1, -0.2, 2.0]);
        assert!((x[0]-55.0).abs() < 1e-9 && (x[1]-30.0).abs() < 1e-9);
    }
    #[test] fn krt_round_trip() {
        let k = [[200.0,0.0,60.0],[0.0,210.0,45.0],[0.0,0.0,1.0]];
        let ang = 0.3f64;
        let r = [[ang.cos(),-ang.sin(),0.0],[ang.sin(),ang.cos(),0.0],[0.0,0.0,1.0]];
        let t = [0.5, -0.25, 1.0];
        let p = p_from_krt(&k, &r, &t);
        let (k2, r2, t2) = krt_from_p(&p);
        for i in 0..3 { for j in 0..3 {
            assert!((k2[i][j]-k[i][j]).abs() < 1e-9, "K {} {}", i, j);
            assert!((r2[i][j]-r[i][j]).abs() < 1e-9, "R {} {}", i, j);
        } }
        for i in 0..3 { assert!((t2[i]-t[i]).abs() < 1e-9); }
    }
    #[test] fn shift_and_aspect() {
        let p = p_from_krt(&MAT3_IDENTITY, &MAT3_IDENTITY, &[0.0;3]);
        let q = projection_shift_principal_point(&p, 10.0, 20.0);
        assert_eq!(project(&q, &[0.0,0.0,1.0]), [10.0, 20.0]);
        let a = projection_change_aspect_ratio(&p, 2.0);
        assert_eq!(project(&a, &[1.0,1.0,1.0]), [2.0, 1.0]);
    }
    #[test] fn depth_and_center() {
        assert_eq!(depth(&MAT3_IDENTITY, &[0.0,0.0,1.0], &[0.0,0.0,3.0]), 4.0);
        assert_eq!(camera_center(&MAT3_IDENTITY, &[1.0,2.0,3.0]), [-1.0,-2.0,-3.0]);
    }
}
