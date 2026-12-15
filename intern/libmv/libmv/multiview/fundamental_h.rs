//! Rust port of upstream Blender file `intern/libmv/libmv/multiview/fundamental.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/multiview/fundamental.h";
pub const ORIGINAL_LINES: u32 = 175;
pub const STATUS: &str = "written";
// Fundamental/essential declarations + EstimateFundamentalOptions;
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

/// P1 = [I|0], P2 = [[e']x F | e'] from F (e' = left null vector of F).
pub fn projections_from_fundamental(f: &Mat3) -> (Mat34, Mat34) {
    let p1: Mat34 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0]];
    let rows: Vec<Vec<f64>> = f.iter().map(|r| r.to_vec()).collect();
    let (_e, evecs) = jacobi_eigen_symmetric(&ata(&rows));
    let _ = evecs;
    // left null vector: smallest singular vector of F^T
    let ft = mat3_transpose(f);
    let rows_t: Vec<Vec<f64>> = ft.iter().map(|r| r.to_vec()).collect();
    let ep = nullspace(&rows_t);
    let e = [ep[0], ep[1], ep[2]];
    let m = mat3_mul(&skew(&e), f);
    let p2: Mat34 = [[m[0][0],m[0][1],m[0][2],e[0]],
                     [m[1][0],m[1][1],m[1][2],e[1]],
                     [m[2][0],m[2][1],m[2][2],e[2]]];
    (p1, p2)
}
/// F = [e']x P2 P1^+ with e' = P2 C1, C1 = null vector of P1.
pub fn fundamental_from_projections(p1: &Mat34, p2: &Mat34) -> Mat3 {
    let rows: Vec<Vec<f64>> = p1.iter().map(|r| r.to_vec()).collect();
    let c = nullspace(&rows);
    let mut e = [0.0;3];
    for i in 0..3 { e[i] = p2[i][0]*c[0]+p2[i][1]*c[1]+p2[i][2]*c[2]+p2[i][3]*c[3]; }
    // P1^+ = P1^T (P1 P1^T)^-1 ; F = [e]x P2 P1^+
    let mut p1p1t = [[0.0;3];3];
    for i in 0..3 { for j in 0..3 {
        p1p1t[i][j] = (0..4).map(|k| p1[i][k]*p1[j][k]).sum();
    } }
    let inv = mat3_inverse(&p1p1t).unwrap_or(MAT3_IDENTITY);
    // A = P2 * P1^T (3x3), then F = [e]x A (P1P1^T)^-1
    let mut a = [[0.0;3];3];
    for i in 0..3 { for j in 0..3 {
        a[i][j] = (0..4).map(|k| p2[i][k]*p1[j][k]).sum();
    } }
    mat3_mul(&mat3_mul(&skew(&e), &a), &inv)
}
fn design_row(x1: &Vec2, x2: &Vec2) -> Vec<f64> {
    // x2^T F x1 = 0, F row-major
    let (x, y) = (x1[0], x1[1]);
    let (u, v) = (x2[0], x2[1]);
    vec![u*x, u*y, u, v*x, v*y, v, x, y, 1.0]
}
fn vec_to_mat3(v: &[f64]) -> Mat3 {
    [[v[0],v[1],v[2]],[v[3],v[4],v[5]],[v[6],v[7],v[8]]]
}
/// Enforce rank 2: zero the smallest singular value.
pub fn enforce_fundamental_rank2_constraint(f: &Mat3) -> Mat3 {
    let (u, s, v) = svd3(f);
    let d: Mat3 = [[s[0],0.0,0.0],[0.0,s[1],0.0],[0.0,0.0,0.0]];
    mat3_mul(&mat3_mul(&u, &d), &mat3_transpose(&v))
}
/// Normalise F to unit Frobenius norm with F[2][2] >= 0 sign convention.
pub fn normalize_fundamental(f: &Mat3) -> Mat3 {
    let n = mat3_frobenius(f);
    if n == 0.0 { return *f; }
    let sign = if f[2][2] < 0.0 { -1.0 } else { 1.0 };
    mat3_scale(f, sign / n)
}
/// Linear fundamental from >= 8 correspondences (no normalisation);
/// returns algebraic error sum.
pub fn fundamental_from_correspondences_linear(x1: &[Vec2], x2: &[Vec2]) -> (Mat3, f64) {
    let rows: Vec<Vec<f64>> = x1.iter().zip(x2.iter())
        .map(|(a,b)| design_row(a,b)).collect();
    let v = nullspace(&rows);
    let f = enforce_fundamental_rank2_constraint(&vec_to_mat3(&v));
    let err: f64 = rows.iter().map(|r| {
        let d: f64 = r.iter().zip(v.iter()).map(|(a,b)| a*b).sum();
        d*d
    }).sum();
    (f, err)
}
/// 7-point solver: up to 3 real solutions from det(F1 + a F2) = 0.
pub fn fundamental_from_7_correspondences(x1: &[Vec2], x2: &[Vec2]) -> Vec<Mat3> {
    if x1.len() < 7 { return Vec::new(); }
    let rows: Vec<Vec<f64>> = x1.iter().zip(x2.iter()).take(7)
        .map(|(a,b)| design_row(a,b)).collect();
    let (v1, v2) = nullspace2(&rows);
    let f1 = vec_to_mat3(&v1);
    let f2 = vec_to_mat3(&v2);
    // det(f1 + a f2) cubic coefficients by sampling determinant polynomial
    // via expansion: use values at enough points and fit, or direct formula.
    let det_at = |a: f64| {
        let mut m = [[0.0;3];3];
        for i in 0..3 { for j in 0..3 { m[i][j] = f1[i][j] + a*f2[i][j]; } }
        mat3_det(&m)
    };
    // coefficients c3 a^3 + c2 a^2 + c1 a + c0 from det at 0,1,-1,2
    let (d0, d1, dm1, d2) = (det_at(0.0), det_at(1.0), det_at(-1.0), det_at(2.0));
    let c0 = d0;
    let c3 = (d2 - 2.0*d1 + 2.0*dm1 - d0) / 6.0;
    let c2 = (d1 + dm1 - 2.0*d0) / 2.0;
    let c1 = d1 - c0 - c2 - c3;
    if c3.abs() < 1e-300 { return vec![f1]; }
    solve_cubic(c2/c3, c1/c3, c0/c3).into_iter().map(|a| {
        let mut m = [[0.0;3];3];
        for i in 0..3 { for j in 0..3 { m[i][j] = f1[i][j] + a*f2[i][j]; } }
        m
    }).collect()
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
/// Normalised eight-point solver; returns algebraic error.
pub fn normalized_eight_point_solver(x1: &[Vec2], x2: &[Vec2]) -> (Mat3, f64) {
    let t1 = preconditioner(x1);
    let t2 = preconditioner(x2);
    let (f_hat, err) = fundamental_from_correspondences_linear(
        &apply_t(x1,&t1), &apply_t(x2,&t2));
    // F = T2^T F_hat T1
    let f = mat3_mul(&mat3_mul(&mat3_transpose(&t2), &f_hat), &t1);
    (f, err)
}
/// Sampson distance (first-order geometric error), squared form upstream
/// returns the distance itself: |x2^T F x1| / sqrt(denominator).
pub fn sampson_distance(f: &Mat3, x1: &Vec2, x2: &Vec2) -> f64 {
    let fx1 = mat3_vec(f, &[x1[0],x1[1],1.0]);
    let ftx2 = mat3_vec(&mat3_transpose(f), &[x2[0],x2[1],1.0]);
    let num = x2[0]*fx1[0] + x2[1]*fx1[1] + fx1[2];
    let den = fx1[0]*fx1[0] + fx1[1]*fx1[1] + ftx2[0]*ftx2[0] + ftx2[1]*ftx2[1];
    if den == 0.0 { 0.0 } else { num.abs() / den.sqrt() }
}
/// Symmetric epipolar distance: point-to-line distances in both images.
pub fn symmetric_epipolar_distance(f: &Mat3, x1: &Vec2, x2: &Vec2) -> f64 {
    let fx1 = mat3_vec(f, &[x1[0],x1[1],1.0]);
    let ftx2 = mat3_vec(&mat3_transpose(f), &[x2[0],x2[1],1.0]);
    let num = (x2[0]*fx1[0] + x2[1]*fx1[1] + fx1[2]).abs();
    let d1 = (fx1[0]*fx1[0]+fx1[1]*fx1[1]).sqrt();
    let d2 = (ftx2[0]*ftx2[0]+ftx2[1]*ftx2[1]).sqrt();
    let a = if d1 > 0.0 { num/d1 } else { 0.0 };
    let b = if d2 > 0.0 { num/d2 } else { 0.0 };
    (a*a + b*b).sqrt()
}
/// E = K2^T F K1.
pub fn essential_from_fundamental(f: &Mat3, k1: &Mat3, k2: &Mat3) -> Mat3 {
    mat3_mul(&mat3_mul(&mat3_transpose(k2), f), k1)
}
/// F = K2^-T E K1^-1.
pub fn fundamental_from_essential(e: &Mat3, k1: &Mat3, k2: &Mat3) -> Mat3 {
    let k1i = mat3_inverse(k1).unwrap_or(MAT3_IDENTITY);
    let k2i = mat3_inverse(k2).unwrap_or(MAT3_IDENTITY);
    mat3_mul(&mat3_mul(&mat3_transpose(&k2i), e), &k1i)
}
/// E = [t]x R.
pub fn essential_from_rt(r: &Mat3, t: &Vec3) -> Mat3 {
    mat3_mul(&skew(t), r)
}
/// Project F to the essential manifold: singular values -> (1,1,0).
pub fn fundamental_to_essential(f: &Mat3) -> Mat3 {
    let (u, _s, v) = svd3(f);
    let d: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,0.0]];
    mat3_mul(&mat3_mul(&u, &d), &mat3_transpose(&v))
}
/// Relative motion: R = R2 R1^T, t = t2 - R t1 (camera 2 w.r.t. camera 1).
pub fn relative_camera_motion(r1: &Mat3, t1: &Vec3, r2: &Mat3, t2: &Vec3)
    -> (Mat3, Vec3) {
    let r = mat3_mul(r2, &mat3_transpose(r1));
    let rt1 = mat3_vec(&r, t1);
    (r, [t2[0]-rt1[0], t2[1]-rt1[1], t2[2]-rt1[2]])
}
/// Four (R, t) solutions from E (Hartley-Zisserman 9.19).
pub fn motion_from_essential(e: &Mat3) -> Vec<(Mat3, Vec3)> {
    let (mut u, _s, mut v) = svd3(e);
    if mat3_det(&u) < 0.0 { u = mat3_scale(&u, -1.0); }
    if mat3_det(&v) < 0.0 { v = mat3_scale(&v, -1.0); }
    let w: Mat3 = [[0.0,-1.0,0.0],[1.0,0.0,0.0],[0.0,0.0,1.0]];
    let r1 = mat3_mul(&mat3_mul(&u, &w), &mat3_transpose(&v));
    let r2 = mat3_mul(&mat3_mul(&u, &mat3_transpose(&w)), &mat3_transpose(&v));
    let t = [u[0][2], u[1][2], u[2][2]];
    let nt = [-t[0], -t[1], -t[2]];
    vec![(r1,t),(r1,nt),(r2,t),(r2,nt)]
}
fn triangulate(p1: &Mat34, x1: &Vec2, p2: &Mat34, x2: &Vec2) -> Vec3 {
    let mut rows: Vec<Vec<f64>> = Vec::new();
    for (p, x) in [(p1,x1),(p2,x2)] {
        rows.push((0..4).map(|j| x[0]*p[2][j]-p[0][j]).collect());
        rows.push((0..4).map(|j| x[1]*p[2][j]-p[1][j]).collect());
    }
    let v = nullspace(&rows);
    if v[3].abs() < 1e-300 { [0.0;3] } else { [v[0]/v[3],v[1]/v[3],v[2]/v[3]] }
}
/// Choose the solution with the most points in front of both cameras;
/// returns its index, or -1 if none has any.
pub fn motion_from_essential_choose_solution(
    rs: &[Mat3], ts: &[Vec3], x1: &[Vec2], x2: &[Vec2]) -> i32 {
    let p1: Mat34 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0]];
    let mut best = -1i32;
    let mut best_count = 0usize;
    for (idx, (r, t)) in rs.iter().zip(ts.iter()).enumerate() {
        let p2: Mat34 = [[r[0][0],r[0][1],r[0][2],t[0]],
                         [r[1][0],r[1][1],r[1][2],t[1]],
                         [r[2][0],r[2][1],r[2][2],t[2]]];
        let mut count = 0;
        for i in 0..x1.len().min(x2.len()) {
            let big_x = triangulate(&p1, &x1[i], &p2, &x2[i]);
            let depth2 = r[2][0]*big_x[0]+r[2][1]*big_x[1]+r[2][2]*big_x[2]+t[2];
            if big_x[2] > 0.0 && depth2 > 0.0 { count += 1; }
        }
        if count > best_count { best_count = count; best = idx as i32; }
    }
    best
}
pub fn motion_from_essential_and_correspondence(
    e: &Mat3, x1: &[Vec2], x2: &[Vec2]) -> Option<(Mat3, Vec3)> {
    let sols = motion_from_essential(e);
    let rs: Vec<Mat3> = sols.iter().map(|s| s.0).collect();
    let ts: Vec<Vec3> = sols.iter().map(|s| s.1).collect();
    let idx = motion_from_essential_choose_solution(&rs, &ts, x1, x2);
    if idx < 0 { None } else { Some(sols[idx as usize]) }
}
/// Options with upstream defaults: max_num_iterations=50,
/// expected_average_symmetric_distance=1e-16.
#[derive(Clone, Copy, Debug)]
pub struct EstimateFundamentalOptions {
    pub max_num_iterations: i32,
    pub expected_average_symmetric_distance: f64,
}
impl Default for EstimateFundamentalOptions {
    fn default() -> Self {
        Self { max_num_iterations: 50, expected_average_symmetric_distance: 1e-16 }
    }
}
/// Normalised 8-point + LM refinement minimising Sampson error
/// (upstream refines with Ceres on symmetric epipolar distance).
pub fn estimate_fundamental_from_correspondences(
    x1: &[Vec2], x2: &[Vec2], options: &EstimateFundamentalOptions,
) -> Option<Mat3> {
    if x1.len() < 8 { return None; }
    let (f0, _e) = normalized_eight_point_solver(x1, x2);
    let f0 = normalize_fundamental(&f0);
    let mut params: Vec<f64> = f0.iter().flatten().copied().collect();
    let (cx1, cx2) = (x1.to_vec(), x2.to_vec());
    levenberg_marquardt(|p| {
        let f = vec_to_mat3(p);
        cx1.iter().zip(cx2.iter())
            .map(|(a,b)| sampson_distance(&f, a, b)).collect()
    }, &mut params, options.max_num_iterations.max(0) as usize);
    Some(normalize_fundamental(
        &enforce_fundamental_rank2_constraint(&vec_to_mat3(&params))))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> (Vec<Vec2>, Vec<Vec2>, Mat3, Mat3) {
        // K = I, R = rotY(0.1), t = (1,0,0); E = [t]x R, F = E
        let a = 0.1f64;
        let r: Mat3 = [[a.cos(),0.0,a.sin()],[0.0,1.0,0.0],[-a.sin(),0.0,a.cos()]];
        let t = [1.0, 0.0, 0.0];
        let e = essential_from_rt(&r, &t);
        let pts: Vec<Vec3> = (0..12).map(|i| {
            [(i as f64)*0.3-1.5, ((i*7)%5) as f64*0.4-0.8, 4.0+(i%3) as f64]
        }).collect();
        let x1: Vec<Vec2> = pts.iter().map(|x| [x[0]/x[2], x[1]/x[2]]).collect();
        let x2: Vec<Vec2> = pts.iter().map(|x| {
            let y = mat3_vec(&r, x);
            let y = [y[0]+t[0], y[1]+t[1], y[2]+t[2]];
            [y[0]/y[2], y[1]/y[2]]
        }).collect();
        (x1, x2, e, r)
    }
    #[test] fn eight_point_epipolar() {
        let (x1, x2, _e, _r) = scene();
        let (f, _err) = normalized_eight_point_solver(&x1, &x2);
        for i in 0..x1.len() {
            assert!(sampson_distance(&f, &x1[i], &x2[i]) < 1e-9);
        }
        assert!(mat3_det(&f).abs() < 1e-12);
    }
    #[test] fn seven_point_solutions() {
        let (x1, x2, _e, _r) = scene();
        let sols = fundamental_from_7_correspondences(&x1[..7], &x2[..7]);
        assert!(!sols.is_empty());
        assert!(sols.iter().any(|f| mat3_det(f).abs() < 1e-9
            && sampson_distance(f, &x1[0], &x2[0]) < 1e-7));
    }
    #[test] fn motion_recovery() {
        let (x1, x2, e, r_true) = scene();
        let (r, t) = motion_from_essential_and_correspondence(&e, &x1, &x2).unwrap();
        for i in 0..3 { for j in 0..3 {
            assert!((r[i][j]-r_true[i][j]).abs() < 1e-6, "{} {}", i, j);
        } }
        assert!((t[0].abs()-1.0).abs() < 1e-6);
    }
    #[test] fn estimate_and_options() {
        let (x1, x2, _e, _r) = scene();
        let o = EstimateFundamentalOptions::default();
        assert_eq!(o.max_num_iterations, 50);
        assert_eq!(o.expected_average_symmetric_distance, 1e-16);
        let f = estimate_fundamental_from_correspondences(&x1, &x2, &o).unwrap();
        assert!(sampson_distance(&f, &x1[0], &x2[0]) < 1e-9);
    }
}
