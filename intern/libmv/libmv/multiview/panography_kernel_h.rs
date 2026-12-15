//! Rust port of upstream Blender file `intern/libmv/libmv/multiview/panography_kernel.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/multiview/panography_kernel.h";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written";
// TwoPointSolver + Kernel typedefs (normalised/unnormalised variants are
// the same solver here; normalisation wrappers live in two_view_kernel_h).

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

/// Real roots of x^3 + a x^2 + b x + c (upstream SolveCubicPolynomial).
pub fn solve_cubic(a: f64, b: f64, c: f64) -> Vec<f64> {
    let q = a*a - 3.0*b;
    let r = 2.0*a*a*a - 9.0*a*b + 27.0*c;
    let big_q = q / 9.0;
    let big_r = r / 54.0;
    let q3 = big_q*big_q*big_q;
    let r2 = big_r*big_r;
    let cr2 = 729.0 * r * r;
    let cq3 = 2916.0 * q * q * q;
    if big_r == 0.0 && big_q == 0.0 {
        return vec![-a/3.0, -a/3.0, -a/3.0];
    }
    if cr2 == cq3 {
        let sqrt_q = big_q.sqrt();
        if big_r > 0.0 {
            return vec![-2.0*sqrt_q - a/3.0, sqrt_q - a/3.0, sqrt_q - a/3.0];
        } else {
            return vec![-sqrt_q - a/3.0, -sqrt_q - a/3.0, 2.0*sqrt_q - a/3.0];
        }
    }
    if cr2 < cq3 {
        let sqrt_q = big_q.sqrt();
        let theta = (big_r / (sqrt_q*sqrt_q*sqrt_q)).clamp(-1.0, 1.0).acos();
        let norm = -2.0 * sqrt_q;
        let mut roots = vec![
            norm * (theta/3.0).cos() - a/3.0,
            norm * ((theta + 2.0*std::f64::consts::PI)/3.0).cos() - a/3.0,
            norm * ((theta - 2.0*std::f64::consts::PI)/3.0).cos() - a/3.0,
        ];
        roots.sort_by(|x, y| x.partial_cmp(y).unwrap());
        return roots;
    }
    let sgn_r = if big_r >= 0.0 { 1.0 } else { -1.0 };
    let big_a = -sgn_r * (big_r.abs() + (r2 - q3).sqrt()).powf(1.0/3.0);
    let big_b = if big_a != 0.0 { big_q / big_a } else { 0.0 };
    vec![big_a + big_b - a/3.0]
}

/// Polynomial coefficients P[0..4] for the minimal 2-point focal solver:
/// roots of P[3] f^6 + ... are squared focal lengths. Points are the two
/// correspondences (euclidean, principal point at origin).
pub fn build_minimal_2point_polynomial(x1: &[Vec2;2], x2: &[Vec2;2]) -> Option<[f64;4]> {
    let a12 = x1[0][0]*x1[1][0] + x1[0][1]*x1[1][1];
    let b12 = x2[0][0]*x2[1][0] + x2[0][1]*x2[1][1];
    let a1 = x1[0][0].powi(2) + x1[0][1].powi(2);
    let a2 = x1[1][0].powi(2) + x1[1][1].powi(2);
    let b1 = x2[0][0].powi(2) + x2[0][1].powi(2);
    let b2 = x2[1][0].powi(2) + x2[1][1].powi(2);
    let p = [
        b1*b2*a12*a12 - a1*a2*b12*b12,
        -2.0*a1*a2*b12 + 2.0*a12*b1*b2 + b1*a12*a12 + b2*a12*a12
            - a1*b12*b12 - a2*b12*b12,
        b1*b2 - a1*a2 - 2.0*a1*b12 - 2.0*a2*b12 + 2.0*a12*b1 + 2.0*a12*b2
            + a12*a12 - b12*b12,
        b1 + b2 - 2.0*b12 - a1 - a2 + 2.0*a12,
    ];
    if p[3] != 0.0 { Some(p) } else { None }
}
/// Candidate focal lengths from 2 correspondences of a rotating camera
/// (fixed centre, unknown shared focal, principal point at origin).
pub fn focal_from_correspondence_2points(x1: &[Vec2;2], x2: &[Vec2;2]) -> Vec<f64> {
    let p = match build_minimal_2point_polynomial(x1, x2) {
        Some(p) => p, None => return Vec::new(),
    };
    // Solve P[3] x^3 + P[2] x^2 + P[1] x + P[0] = 0 for x = f^2.
    solve_cubic(p[2]/p[3], p[1]/p[3], p[0]/p[3]).into_iter()
        .filter(|r| *r > 0.0).map(|r| r.sqrt()).collect()
}
/// Rotation of a fixed-centre camera from correspondences and known focal:
/// Kabsch alignment of normalised bearing vectors (homogeneous points in).
pub fn get_r_fixed_camera_center(x1: &[Vec3], x2: &[Vec3], focal: f64) -> Mat3 {
    let k: Mat3 = [[1.0/focal,0.0,0.0],[0.0,1.0/focal,0.0],[0.0,0.0,1.0]];
    let mut c = [[0.0;3];3];
    for i in 0..x1.len().min(x2.len()) {
        let r1 = mat3_vec(&k, &x1[i]);
        let r2 = mat3_vec(&k, &x2[i]);
        let (n1, n2) = (norm3(&r1), norm3(&r2));
        if n1 == 0.0 || n2 == 0.0 { continue; }
        for a in 0..3 { for b in 0..3 {
            c[a][b] += (r2[a]/n2) * (r1[b]/n1);
        } }
    }
    let (u, _s, v) = svd3(&c);
    let d = if mat3_det(&mat3_mul(&u, &mat3_transpose(&v))) > 0.0 { 1.0 } else { -1.0 };
    let scale: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,d]];
    mat3_mul(&mat3_mul(&u, &scale), &mat3_transpose(&v))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn recovers_focal_and_rotation() {
        let focal = 500.0;
        let a = 0.05f64;
        let r_true: Mat3 = [[a.cos(),0.0,a.sin()],[0.0,1.0,0.0],[-a.sin(),0.0,a.cos()]];
        let bearings: Vec<Vec3> = vec![[0.1,0.05,1.0],[-0.15,0.1,1.0],[0.0,-0.2,1.0]];
        let x1: Vec<Vec2> = bearings.iter()
            .map(|b| [focal*b[0]/b[2], focal*b[1]/b[2]]).collect();
        let x2: Vec<Vec2> = bearings.iter().map(|b| {
            let y = mat3_vec(&r_true, b);
            [focal*y[0]/y[2], focal*y[1]/y[2]]
        }).collect();
        let fs = focal_from_correspondence_2points(
            &[x1[0],x1[1]], &[x2[0],x2[1]]);
        assert!(fs.iter().any(|f| (f-focal).abs() < 1.0), "{:?}", fs);
        let x1h: Vec<Vec3> = x1.iter().map(|p| [p[0],p[1],1.0]).collect();
        let x2h: Vec<Vec3> = x2.iter().map(|p| [p[0],p[1],1.0]).collect();
        let r = get_r_fixed_camera_center(&x1h, &x2h, focal);
        for i in 0..3 { for j in 0..3 {
            assert!((r[i][j]-r_true[i][j]).abs() < 1e-6, "{} {}", i, j);
        } }
    }
}

/// Two-point panography kernel solver: MINIMUM_SAMPLES = 2, produces
/// homography candidates H = K R K^-1 (R normalised by R[2][2]).
pub struct TwoPointSolver;
impl TwoPointSolver {
    pub const MINIMUM_SAMPLES: usize = 2;
    pub fn solve(x1: &[Vec2], x2: &[Vec2]) -> Vec<Mat3> {
        if x1.len() < 2 || x2.len() < 2 { return Vec::new(); }
        let fs = focal_from_correspondence_2points(
            &[x1[0],x1[1]], &[x2[0],x2[1]]);
        let x1h: Vec<Vec3> = x1.iter().map(|p| [p[0],p[1],1.0]).collect();
        let x2h: Vec<Vec3> = x2.iter().map(|p| [p[0],p[1],1.0]).collect();
        let mut hs = Vec::new();
        for f in fs {
            let k: Mat3 = [[f,0.0,0.0],[0.0,f,0.0],[0.0,0.0,1.0]];
            let mut r = get_r_fixed_camera_center(&x1h, &x2h, f);
            if r[2][2] != 0.0 { r = mat3_scale(&r, 1.0/r[2][2]); }
            let k_inv = mat3_inverse(&k).unwrap_or(MAT3_IDENTITY);
            hs.push(mat3_mul(&mat3_mul(&k, &r), &k_inv));
        }
        hs
    }
}
#[cfg(test)]
mod kernel_tests {
    use super::*;
    #[test] fn minimum_samples() { assert_eq!(TwoPointSolver::MINIMUM_SAMPLES, 2); }
}
