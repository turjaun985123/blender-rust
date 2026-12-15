//! Rust port of upstream Blender file `intern/libmv/libmv/multiview/homography.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/multiview/homography.h";
pub const ORIGINAL_LINES: u32 = 149;
pub const STATUS: &str = "written";
// Homography declarations + EstimateHomographyOptions; implementations
// reproduced so the header port is self-contained.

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

/// Dense Levenberg-Marquardt over a residual closure with numeric Jacobian.
/// Stand-in for the Ceres solver used upstream.
pub fn levenberg_marquardt<F: Fn(&[f64]) -> Vec<f64>>(
    residual: F, x: &mut Vec<f64>, max_iterations: usize,
) -> f64 {
    let cost = |r: &[f64]| r.iter().map(|v| v*v).sum::<f64>();
    let mut r = residual(x);
    let mut c = cost(&r);
    let mut lambda = 1e-3_f64;
    for _ in 0..max_iterations {
        let n = x.len(); let m = r.len();
        let mut j = vec![vec![0.0; n]; m];
        for k in 0..n {
            let h = 1e-6 * x[k].abs().max(1.0);
            let saved = x[k];
            x[k] = saved + h; let rp = residual(x);
            x[k] = saved - h; let rm = residual(x);
            x[k] = saved;
            for i in 0..m { j[i][k] = (rp[i]-rm[i]) / (2.0*h); }
        }
        let mut jtj = vec![vec![0.0; n]; n];
        let mut jtr = vec![0.0; n];
        for i in 0..m { for a in 0..n {
            jtr[a] += j[i][a]*r[i];
            for b in 0..n { jtj[a][b] += j[i][a]*j[i][b]; }
        } }
        let mut improved = false;
        for _try in 0..30 {
            let mut damped = jtj.clone();
            for a in 0..n { damped[a][a] += lambda * jtj[a][a].max(1e-12); }
            let neg: Vec<f64> = jtr.iter().map(|v| -v).collect();
            match solve_linear(&damped, &neg) {
                Some(dx) => {
                    let trial: Vec<f64> = x.iter().zip(&dx).map(|(a,b)| a+b).collect();
                    let rt = residual(&trial);
                    let ct = cost(&rt);
                    if ct < c {
                        *x = trial; r = rt;
                        let done = (c-ct) < 1e-16 * c.max(1.0);
                        c = ct; lambda = (lambda/3.0).max(1e-12); improved = true;
                        if done { return c; }
                        break;
                    } else { lambda *= 10.0; }
                }
                None => { lambda *= 10.0; }
            }
            if lambda > 1e12 { break; }
        }
        if !improved { break; }
    }
    c
}

/// Linear (DLT) 2D homography from correspondences, H[2][2] normalised to 1.
/// Upstream solves the 8-parameter system with 3 rows per point; here the
/// equivalent 2-row-per-point homogeneous system via nullspace.
pub fn homography2d_from_correspondences_linear(x1: &[Vec2], x2: &[Vec2]) -> Option<Mat3> {
    if x1.len() < 4 || x1.len() != x2.len() { return None; }
    let mut rows: Vec<Vec<f64>> = Vec::new();
    for i in 0..x1.len() {
        let (x, y) = (x1[i][0], x1[i][1]);
        let (u, v) = (x2[i][0], x2[i][1]);
        rows.push(vec![-x,-y,-1.0, 0.0,0.0,0.0, u*x,u*y,u]);
        rows.push(vec![0.0,0.0,0.0, -x,-y,-1.0, v*x,v*y,v]);
    }
    let h = nullspace(&rows);
    if h[8].abs() < 1e-300 { return None; }
    let s = 1.0/h[8];
    Some([[h[0]*s,h[1]*s,h[2]*s],[h[3]*s,h[4]*s,h[5]*s],[h[6]*s,h[7]*s,1.0]])
}
/// Options with upstream defaults: use_normalization=true,
/// max_num_iterations=50, expected_average_symmetric_distance=1e-16.
#[derive(Clone, Copy, Debug)]
pub struct EstimateHomographyOptions {
    pub use_normalization: bool,
    pub max_num_iterations: i32,
    pub expected_average_symmetric_distance: f64,
}
impl Default for EstimateHomographyOptions {
    fn default() -> Self {
        Self { use_normalization: true, max_num_iterations: 50,
               expected_average_symmetric_distance: 1e-16 }
    }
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
fn apply_t(points: &[Vec2], t: &Mat3) -> Vec<Vec2> {
    points.iter().map(|p| homogeneous_to_euclidean2(
        &mat3_vec(t, &[p[0],p[1],1.0]))).collect()
}
/// Full estimation: optional normalisation, DLT, then LM refinement of the
/// symmetric transfer error (upstream uses Ceres; same residuals).
pub fn estimate_homography2d_from_correspondences(
    x1: &[Vec2], x2: &[Vec2], options: &EstimateHomographyOptions,
) -> Option<Mat3> {
    let (nx1, nx2, t1, t2) = if options.use_normalization {
        let t1 = preconditioner(x1);
        let t2 = preconditioner(x2);
        (apply_t(x1,&t1), apply_t(x2,&t2), t1, t2)
    } else {
        (x1.to_vec(), x2.to_vec(), MAT3_IDENTITY, MAT3_IDENTITY)
    };
    let h0 = homography2d_from_correspondences_linear(&nx1, &nx2)?;
    let mut params: Vec<f64> = vec![h0[0][0],h0[0][1],h0[0][2],
                                     h0[1][0],h0[1][1],h0[1][2],
                                     h0[2][0],h0[2][1]];
    let (cx1, cx2) = (nx1.clone(), nx2.clone());
    levenberg_marquardt(|p| {
        let h: Mat3 = [[p[0],p[1],p[2]],[p[3],p[4],p[5]],[p[6],p[7],1.0]];
        let hinv = mat3_inverse(&h).unwrap_or(MAT3_IDENTITY);
        let mut r = Vec::with_capacity(cx1.len()*4);
        for i in 0..cx1.len() {
            let f = homogeneous_to_euclidean2(&mat3_vec(&h, &[cx1[i][0],cx1[i][1],1.0]));
            let b = homogeneous_to_euclidean2(&mat3_vec(&hinv, &[cx2[i][0],cx2[i][1],1.0]));
            r.push(f[0]-cx2[i][0]); r.push(f[1]-cx2[i][1]);
            r.push(b[0]-cx1[i][0]); r.push(b[1]-cx1[i][1]);
        }
        r
    }, &mut params, options.max_num_iterations.max(0) as usize);
    let h: Mat3 = [[params[0],params[1],params[2]],[params[3],params[4],params[5]],
                   [params[6],params[7],1.0]];
    let t2_inv = mat3_inverse(&t2).unwrap_or(MAT3_IDENTITY);
    let out = mat3_mul(&mat3_mul(&t2_inv, &h), &t1);
    if out[2][2].abs() > 1e-300 { Some(mat3_scale(&out, 1.0/out[2][2])) }
    else { Some(out) }
}
/// Linear 3D homography (4x4) from 3D-3D correspondences (homogeneous in).
pub fn homography3d_from_correspondences_linear(x1: &[Vec4], x2: &[Vec4]) -> Option<[[f64;4];4]> {
    if x1.len() < 5 || x1.len() != x2.len() { return None; }
    let mut rows: Vec<Vec<f64>> = Vec::new();
    for i in 0..x1.len() {
        let a = x1[i]; let b = x2[i];
        // rows of skew(b) * H * a = 0, keep 3 independent rows
        for r in 0..3 {
            let mut row = vec![0.0; 16];
            for c in 0..4 {
                // (skew(b) H)[r][c] expanded over H entries H[k][c]
                let sk = skew(&[b[0],b[1],b[2]]);
                for k in 0..3 { row[k*4+c] += sk[r][k] * a[c]; }
                row[3*4+c] += 0.0; // H row 3 enters via b[3] terms below
            }
            // b[3] contribution: -b[3] * H[r][:] . a  (from 4D cross product)
            for c in 0..4 { row[r*4+c] -= b[3] * a[c]; }
            rows.push(row);
        }
    }
    let h = nullspace(&rows);
    if h[15].abs() < 1e-300 { return None; }
    let s = 1.0/h[15];
    let mut o = [[0.0;4];4];
    for i in 0..16 { o[i/4][i%4] = h[i]*s; }
    Some(o)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn correspondences() -> (Vec<Vec2>, Vec<Vec2>, Mat3) {
        let h: Mat3 = [[1.1,0.05,10.0],[-0.03,0.95,-5.0],[0.0002,-0.0001,1.0]];
        let x1: Vec<Vec2> = vec![[0.0,0.0],[100.0,0.0],[0.0,100.0],[100.0,100.0],
                                 [50.0,25.0],[25.0,75.0]];
        let x2: Vec<Vec2> = x1.iter().map(|p| homogeneous_to_euclidean2(
            &mat3_vec(&h, &[p[0],p[1],1.0]))).collect();
        (x1, x2, h)
    }
    #[test] fn linear_recovers() {
        let (x1, x2, h) = correspondences();
        let est = homography2d_from_correspondences_linear(&x1, &x2).unwrap();
        for i in 0..3 { for j in 0..3 {
            assert!((est[i][j]-h[i][j]).abs() < 1e-6, "{} {}", i, j);
        } }
    }
    #[test] fn estimate_recovers() {
        let (x1, x2, h) = correspondences();
        let est = estimate_homography2d_from_correspondences(
            &x1, &x2, &EstimateHomographyOptions::default()).unwrap();
        for i in 0..3 { for j in 0..3 {
            assert!((est[i][j]-h[i][j]).abs() < 1e-5, "{} {}", i, j);
        } }
    }
    #[test] fn options_defaults() {
        let o = EstimateHomographyOptions::default();
        assert!(o.use_normalization);
        assert_eq!(o.max_num_iterations, 50);
        assert_eq!(o.expected_average_symmetric_distance, 1e-16);
    }
}
