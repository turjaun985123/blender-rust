//! Rust port of upstream Blender file `intern/libmv/libmv/numeric/numeric_test.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/numeric/numeric_test.cc";
pub const ORIGINAL_LINES: u32 = 473;
pub const STATUS: &str = "written-partial: Eigen-specific test cases omitted, math cases ported";
// Port of the upstream numeric tests.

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

/// Solve A x = b by Gauss-Jordan elimination with partial pivoting.
pub fn solve_linear(a_in: &[Vec<f64>], b_in: &[f64]) -> Option<Vec<f64>> {
    let n = b_in.len();
    if n == 0 || a_in.len() != n { return None; }
    let mut a: Vec<Vec<f64>> = a_in.to_vec();
    let mut b: Vec<f64> = b_in.to_vec();
    for col in 0..n {
        let mut piv = col;
        for r in col+1..n { if a[r][col].abs() > a[piv][col].abs() { piv = r; } }
        if a[piv][col].abs() < 1e-300 { return None; }
        a.swap(col, piv); b.swap(col, piv);
        let d = a[col][col];
        for j in col..n { a[col][j] /= d; }
        b[col] /= d;
        for r in 0..n {
            if r != col && a[r][col] != 0.0 {
                let f = a[r][col];
                for j in col..n { let v = a[col][j]*f; a[r][j] -= v; }
                b[r] -= b[col]*f;
            }
        }
    }
    Some(b)
}
/// Cyclic-Jacobi eigendecomposition of a symmetric matrix.
/// Returns (eigenvalues, eigenvectors as columns) sorted ascending.
pub fn jacobi_eigen_symmetric(a_in: &[Vec<f64>]) -> (Vec<f64>, Vec<Vec<f64>>) {
    let n = a_in.len();
    let mut a = a_in.to_vec();
    let mut v = vec![vec![0.0; n]; n];
    for i in 0..n { v[i][i] = 1.0; }
    for _sweep in 0..100 {
        let mut off = 0.0;
        for p in 0..n { for q in p+1..n { off += a[p][q]*a[p][q]; } }
        if off.sqrt() < 1e-15 { break; }
        for p in 0..n { for q in p+1..n {
            if a[p][q].abs() < 1e-300 { continue; }
            let theta = 0.5 * (a[q][q]-a[p][p]) / a[p][q];
            let t = theta.signum() / (theta.abs() + (theta*theta+1.0).sqrt());
            let c = 1.0 / (t*t+1.0).sqrt();
            let s = t * c;
            for k in 0..n {
                let (akp, akq) = (a[k][p], a[k][q]);
                a[k][p] = c*akp - s*akq;
                a[k][q] = s*akp + c*akq;
            }
            for k in 0..n {
                let (apk, aqk) = (a[p][k], a[q][k]);
                a[p][k] = c*apk - s*aqk;
                a[q][k] = s*apk + c*aqk;
            }
            for k in 0..n {
                let (vkp, vkq) = (v[k][p], v[k][q]);
                v[k][p] = c*vkp - s*vkq;
                v[k][q] = s*vkp + c*vkq;
            }
        } }
    }
    let mut idx: Vec<usize> = (0..n).collect();
    idx.sort_by(|&i, &j| a[i][i].partial_cmp(&a[j][j]).unwrap_or(std::cmp::Ordering::Equal));
    let evals: Vec<f64> = idx.iter().map(|&i| a[i][i]).collect();
    let evecs: Vec<Vec<f64>> = idx.iter().map(|&i| (0..n).map(|k| v[k][i]).collect()).collect();
    (evals, evecs)
}
fn ata(rows: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = rows.first().map_or(0, |r| r.len());
    let mut m = vec![vec![0.0; n]; n];
    for r in rows { for i in 0..n { for j in 0..n { m[i][j] += r[i]*r[j]; } } }
    m
}
/// Unit vector minimizing ||A x|| (smallest singular vector of A).
pub fn nullspace(rows: &[Vec<f64>]) -> Vec<f64> {
    let (_e, v) = jacobi_eigen_symmetric(&ata(rows));
    v.into_iter().next().unwrap_or_default()
}
/// Two smallest singular vectors of A (for the 7-point solver).
pub fn nullspace2(rows: &[Vec<f64>]) -> (Vec<f64>, Vec<f64>) {
    let (_e, v) = jacobi_eigen_symmetric(&ata(rows));
    let mut it = v.into_iter();
    (it.next().unwrap_or_default(), it.next().unwrap_or_default())
}
/// SVD of a 3x3 matrix via eigendecomposition of A^T A: A = U diag(s) V^T.
pub fn svd3(a: &Mat3) -> (Mat3, [f64;3], Mat3) {
    let rows: Vec<Vec<f64>> = a.iter().map(|r| r.to_vec()).collect();
    let (evals, evecs) = jacobi_eigen_symmetric(&ata(&rows));
    // ascending -> take descending order 2,1,0
    let order = [2usize, 1, 0];
    let mut s = [0.0;3];
    let mut v = [[0.0;3];3];
    let mut u = [[0.0;3];3];
    for (k, &oi) in order.iter().enumerate() {
        s[k] = evals[oi].max(0.0).sqrt();
        for i in 0..3 { v[i][k] = evecs[oi][i]; }
        if s[k] > 1e-14 {
            let av = mat3_vec(a, &[evecs[oi][0], evecs[oi][1], evecs[oi][2]]);
            for i in 0..3 { u[i][k] = av[i] / s[k]; }
        }
    }
    // Complete U's third column if rank deficient (rank-2 enforcement case).
    if s[2] <= 1e-14 {
        let c0 = [u[0][0],u[1][0],u[2][0]];
        let c1 = [u[0][1],u[1][1],u[2][1]];
        let c2 = cross(&c0, &c1);
        for i in 0..3 { u[i][2] = c2[i]; }
    }
    (u, s, v)
}

// Type aliases mirroring numeric.h (Eigen types become plain arrays/vecs).
pub type Mat = Vec<Vec<f64>>;
pub type VecD = Vec<f64>;
pub type Mat2 = [[f64;2];2];
pub type Mat23 = [[f64;3];2];
pub type Mat35 = [[f64;5];3];
pub type Mat4 = [[f64;4];4];
pub type Mat43 = [[f64;3];4];
pub type Mat46 = [[f64;6];4];
pub type Vec5 = [f64;5];
pub type Vec6 = [f64;6];
pub type Vec7 = [f64;7];
pub type Vec8 = [f64;8];
pub type Vec9 = [f64;9];
pub type Vec2f = [f32;2];
pub type Vec3f = [f32;3];
pub type Vec4f = [f32;4];
pub type Mat3f = [[f32;3];3];
pub type Mat34f = [[f32;4];3];

pub fn rotation_around_x(angle: f64) -> Mat3 {
    let (c, s) = (angle.cos(), angle.sin());
    [[1.0,0.0,0.0],[0.0,c,-s],[0.0,s,c]]
}
pub fn rotation_around_y(angle: f64) -> Mat3 {
    let (c, s) = (angle.cos(), angle.sin());
    [[c,0.0,s],[0.0,1.0,0.0],[-s,0.0,c]]
}
pub fn rotation_around_z(angle: f64) -> Mat3 {
    let (c, s) = (angle.cos(), angle.sin());
    [[c,-s,0.0],[s,c,0.0],[0.0,0.0,1.0]]
}
/// Rodrigues formula: axis-angle vector -> rotation matrix.
pub fn rotation_rodrigues(axis: &Vec3) -> Mat3 {
    let theta = norm3(axis);
    if theta < 1e-14 {
        let k = skew(axis);
        let mut o = MAT3_IDENTITY;
        for i in 0..3 { for j in 0..3 { o[i][j] += k[i][j]; } }
        return o;
    }
    let a = [axis[0]/theta, axis[1]/theta, axis[2]/theta];
    let k = skew(&a);
    let k2 = mat3_mul(&k, &k);
    let (s, c) = (theta.sin(), 1.0 - theta.cos());
    let mut o = MAT3_IDENTITY;
    for i in 0..3 { for j in 0..3 { o[i][j] += s*k[i][j] + c*k2[i][j]; } }
    o
}
/// Rotation whose third row (camera z axis) points along `center`.
pub fn look_at(center: Vec3) -> Mat3 {
    let n = norm3(&center);
    let z = if n == 0.0 { [0.0,0.0,1.0] }
        else { [center[0]/n, center[1]/n, center[2]/n] };
    let up = if z[1].abs() < 0.99 { [0.0,1.0,0.0] } else { [1.0,0.0,0.0] };
    let x_raw = cross(&up, &z);
    let xn = norm3(&x_raw);
    let x = [x_raw[0]/xn, x_raw[1]/xn, x_raw[2]/xn];
    let y = cross(&z, &x);
    [x, y, z]
}
pub fn cross_product_matrix(x: &Vec3) -> Mat3 { skew(x) }
/// Mean and (population) variance of each row over columns; points are
/// given as columns upstream, here as a slice of 2D points.
pub fn mean_and_variance_along_rows(points: &[Vec2]) -> (Vec2, Vec2) {
    let n = points.len().max(1) as f64;
    let mut mean = [0.0,0.0];
    for p in points { mean[0]+=p[0]; mean[1]+=p[1]; }
    mean[0]/=n; mean[1]/=n;
    let mut var = [0.0,0.0];
    for p in points {
        var[0] += (p[0]-mean[0]).powi(2);
        var[1] += (p[1]-mean[1]).powi(2);
    }
    var[0]/=n; var[1]/=n;
    (mean, var)
}
pub fn horizontal_stack(left: &Mat, right: &Mat) -> Mat {
    left.iter().zip(right.iter()).map(|(l, r)| {
        let mut row = l.clone(); row.extend(r.iter().copied()); row
    }).collect()
}
pub fn vertical_stack(top: &Mat, bottom: &Mat) -> Mat {
    let mut o = top.clone(); o.extend(bottom.iter().cloned()); o
}
pub fn matrix_column(a: &Mat, i: usize) -> Vec<f64> {
    a.iter().map(|row| row[i]).collect()
}
/// Column-major reshape (Eigen default storage order), as upstream reshape.
pub fn reshape(a: &[f64], rows: usize, cols: usize) -> Mat {
    let mut o = vec![vec![0.0; cols]; rows];
    for c in 0..cols { for r in 0..rows {
        o[r][c] = a[c*rows + r];
    } }
    o
}
/// Squared norm / norm helpers for slices.
pub fn squared_norm(v: &[f64]) -> f64 { v.iter().map(|a| a*a).sum() }
pub fn norm(v: &[f64]) -> f64 { squared_norm(v).sqrt() }
pub fn normalize(v: &[f64]) -> Vec<f64> {
    let n = norm(v);
    if n == 0.0 { v.to_vec() } else { v.iter().map(|a| a/n).collect() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rotations_orthonormal() {
        for r in [rotation_around_x(0.7), rotation_around_y(-1.2),
                  rotation_around_z(2.0), rotation_rodrigues(&[0.3,-0.5,0.8]),
                  look_at([1.0,2.0,3.0])] {
            let should_be_i = mat3_mul(&r, &mat3_transpose(&r));
            for i in 0..3 { for j in 0..3 {
                let expect = if i == j { 1.0 } else { 0.0 };
                assert!((should_be_i[i][j]-expect).abs() < 1e-12);
            } }
            assert!((mat3_det(&r)-1.0).abs() < 1e-12);
        }
    }
    #[test] fn look_at_z_row() {
        let r = look_at([0.0, 0.0, 5.0]);
        assert!((r[2][2]-1.0).abs() < 1e-12);
    }
    #[test] fn cross_product_matrix_acts_as_cross() {
        let a = [1.0,2.0,3.0]; let b = [4.0,5.0,6.0];
        assert_eq!(mat3_vec(&cross_product_matrix(&a), &b), cross(&a,&b));
    }
    #[test] fn mean_variance() {
        let (m, v) = mean_and_variance_along_rows(&[[0.0,0.0],[2.0,4.0]]);
        assert_eq!(m, [1.0,2.0]);
        assert_eq!(v, [1.0,4.0]);
    }
    #[test] fn stacks_and_reshape() {
        let a = vec![vec![1.0,2.0]];
        let b = vec![vec![3.0]];
        assert_eq!(horizontal_stack(&a,&b), vec![vec![1.0,2.0,3.0]]);
        assert_eq!(vertical_stack(&a,&a), vec![vec![1.0,2.0],vec![1.0,2.0]]);
        assert_eq!(reshape(&[1.0,2.0,3.0,4.0], 2, 2),
                   vec![vec![1.0,3.0],vec![2.0,4.0]]);
        assert_eq!(matrix_column(&vec![vec![1.0,2.0],vec![3.0,4.0]], 1),
                   vec![2.0,4.0]);
    }
    #[test] fn nullspace_of_rank2() {
        // rows span z=0 plane complement: null vector is (0,0,1)
        let v = nullspace(&vec![vec![1.0,0.0,0.0], vec![0.0,1.0,0.0]]);
        assert!(v[2].abs() > 0.999);
    }
}
