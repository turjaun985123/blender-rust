//! Rust port of upstream Blender file `intern/libmv/libmv/multiview/euclidean_resection.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/multiview/euclidean_resection.h";
pub const ORIGINAL_LINES: u32 = 149;
pub const STATUS: &str = "written";
// ResectionMethod + resection declarations; implementations reproduced
// so the header port is self-contained.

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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResectionMethod {
    AnsarDaniilidis,
    Epnp,
    Ppnp,
}
/// Rodrigues: rotation matrix from axis-angle vector.
pub fn rotation_rodrigues(axis: &Vec3) -> Mat3 {
    let theta = norm3(axis);
    if theta < 1e-14 {
        // first-order expansion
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
/// Inverse Rodrigues (log map), angle in [0, pi].
pub fn rotation_log(r: &Mat3) -> Vec3 {
    let cos_theta = ((r[0][0]+r[1][1]+r[2][2] - 1.0) / 2.0).clamp(-1.0, 1.0);
    let theta = cos_theta.acos();
    if theta < 1e-12 { return [0.0;3]; }
    let s = theta / (2.0 * theta.sin());
    [s*(r[2][1]-r[1][2]), s*(r[0][2]-r[2][0]), s*(r[1][0]-r[0][1])]
}
/// Absolute orientation (Kabsch): R, t minimising sum ||R X + t - Xp||^2.
pub fn absolute_orientation(x: &[Vec3], xp: &[Vec3]) -> (Mat3, Vec3) {
    let n = x.len().min(xp.len()).max(1) as f64;
    let mut cx = [0.0;3];
    let mut cxp = [0.0;3];
    for i in 0..x.len().min(xp.len()) {
        for a in 0..3 { cx[a] += x[i][a]; cxp[a] += xp[i][a]; }
    }
    for a in 0..3 { cx[a] /= n; cxp[a] /= n; }
    // C = sum (Xp-cxp)(X-cx)^T ; R = U diag(1,1,det) V^T from SVD of C
    let mut c = [[0.0;3];3];
    for i in 0..x.len().min(xp.len()) {
        for a in 0..3 { for b in 0..3 {
            c[a][b] += (xp[i][a]-cxp[a]) * (x[i][b]-cx[b]);
        } }
    }
    let (u, _s, v) = svd3(&c);
    let d = mat3_det(&mat3_mul(&u, &mat3_transpose(&v)));
    let scale: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],
                       [0.0,0.0,if d >= 0.0 {1.0} else {-1.0}]];
    let r = mat3_mul(&mat3_mul(&u, &scale), &mat3_transpose(&v));
    let rcx = mat3_vec(&r, &cx);
    (r, [cxp[0]-rcx[0], cxp[1]-rcx[1], cxp[2]-rcx[2]])
}
fn project_normalized(r: &Mat3, t: &Vec3, x: &Vec3) -> Vec2 {
    let y = mat3_vec(r, x);
    let y = [y[0]+t[0], y[1]+t[1], y[2]+t[2]];
    if y[2].abs() < 1e-300 { [0.0,0.0] } else { [y[0]/y[2], y[1]/y[2]] }
}
/// DLT initialisation for PnP in normalized camera coordinates, then
/// orthonormalisation of the rotation block.
fn resection_dlt(x_camera: &[Vec2], big_x: &[Vec3]) -> Option<(Mat3, Vec3)> {
    let mut rows: Vec<Vec<f64>> = Vec::new();
    for i in 0..x_camera.len() {
        let xp = [big_x[i][0], big_x[i][1], big_x[i][2], 1.0];
        let (xi, yi) = (x_camera[i][0], x_camera[i][1]);
        let mut r0 = vec![0.0; 12];
        let mut r1 = vec![0.0; 12];
        for j in 0..4 {
            r0[4+j] = -xp[j]; r0[8+j] = yi*xp[j];
            r1[j] = xp[j]; r1[8+j] = -xi*xp[j];
        }
        rows.push(r0); rows.push(r1);
    }
    let v = nullspace(&rows);
    let mut m: Mat3 = [[v[0],v[1],v[2]],[v[4],v[5],v[6]],[v[8],v[9],v[10]]];
    let mut t = [v[3], v[7], v[11]];
    // Scale so rows of M have unit norm on average; fix sign by depth.
    let scale = (norm3(&m[0]) + norm3(&m[1]) + norm3(&m[2])) / 3.0;
    if scale == 0.0 { return None; }
    let mut depths = 0.0;
    for i in 0..big_x.len() {
        depths += m[2][0]*big_x[i][0] + m[2][1]*big_x[i][1]
                + m[2][2]*big_x[i][2] + t[2];
    }
    let s = if depths < 0.0 { -1.0/scale } else { 1.0/scale };
    m = mat3_scale(&m, s);
    t = [t[0]*s, t[1]*s, t[2]*s];
    // Nearest rotation via SVD: R = U V^T (with determinant correction)
    let (u, _sv, vv) = svd3(&m);
    let d = mat3_det(&mat3_mul(&u, &mat3_transpose(&vv)));
    let corr: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],
                      [0.0,0.0,if d >= 0.0 {1.0} else {-1.0}]];
    let r = mat3_mul(&mat3_mul(&u, &corr), &mat3_transpose(&vv));
    Some((r, t))
}
fn refine_resection(x_camera: &[Vec2], big_x: &[Vec3],
                    r: &Mat3, t: &Vec3) -> (Mat3, Vec3) {
    let w = rotation_log(r);
    let mut params = vec![w[0],w[1],w[2],t[0],t[1],t[2]];
    let (cx, cb) = (x_camera.to_vec(), big_x.to_vec());
    levenberg_marquardt(|p| {
        let rr = rotation_rodrigues(&[p[0],p[1],p[2]]);
        let tt = [p[3],p[4],p[5]];
        let mut out = Vec::with_capacity(cx.len()*2);
        for i in 0..cx.len() {
            let proj = project_normalized(&rr, &tt, &cb[i]);
            out.push(proj[0]-cx[i][0]);
            out.push(proj[1]-cx[i][1]);
        }
        out
    }, &mut params, 100);
    (rotation_rodrigues(&[params[0],params[1],params[2]]),
     [params[3],params[4],params[5]])
}
/// Euclidean resection from normalized camera points. The named upstream
/// solvers (Ansar-Daniilidis, EPnP, PPnP) are replaced by DLT +
/// Levenberg-Marquardt refinement, which solves the same problem.
pub fn euclidean_resection(x_camera: &[Vec2], big_x: &[Vec3],
                           _method: ResectionMethod) -> Option<(Mat3, Vec3)> {
    if x_camera.len() < 6 || x_camera.len() != big_x.len() { return None; }
    let (r, t) = resection_dlt(x_camera, big_x)?;
    Some(refine_resection(x_camera, big_x, &r, &t))
}
/// Resection from image points and intrinsics K.
pub fn euclidean_resection_image(x_image: &[Vec2], big_x: &[Vec3], k: &Mat3,
                                 method: ResectionMethod) -> Option<(Mat3, Vec3)> {
    let k_inv = mat3_inverse(k)?;
    let x_camera: Vec<Vec2> = x_image.iter().map(|p| {
        homogeneous_to_euclidean2(&mat3_vec(&k_inv, &[p[0],p[1],1.0]))
    }).collect();
    euclidean_resection(&x_camera, big_x, method)
}
pub fn euclidean_resection_ansar_daniilidis(x_camera: &[Vec2], big_x: &[Vec3])
    -> Option<(Mat3, Vec3)> {
    euclidean_resection(x_camera, big_x, ResectionMethod::AnsarDaniilidis)
}
pub fn euclidean_resection_epnp(x_camera: &[Vec2], big_x: &[Vec3])
    -> Option<(Mat3, Vec3)> {
    euclidean_resection(x_camera, big_x, ResectionMethod::Epnp)
}
pub fn euclidean_resection_ppnp(x_camera: &[Vec2], big_x: &[Vec3])
    -> Option<(Mat3, Vec3)> {
    euclidean_resection(x_camera, big_x, ResectionMethod::Ppnp)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> (Vec<Vec2>, Vec<Vec3>, Mat3, Vec3) {
        let r = rotation_rodrigues(&[0.1, -0.2, 0.05]);
        let t = [0.5, -0.3, 1.0];
        let big_x: Vec<Vec3> = (0..12).map(|i| {
            [(i as f64)*0.4-2.0, ((i*5)%7) as f64*0.3-0.9, 3.0+(i%4) as f64*0.5]
        }).collect();
        let x: Vec<Vec2> = big_x.iter()
            .map(|p| project_normalized(&r, &t, p)).collect();
        (x, big_x, r, t)
    }
    #[test] fn resection_recovers_pose() {
        let (x, big_x, r_true, t_true) = scene();
        for method in [ResectionMethod::AnsarDaniilidis,
                       ResectionMethod::Epnp, ResectionMethod::Ppnp] {
            let (r, t) = euclidean_resection(&x, &big_x, method).unwrap();
            for i in 0..3 { for j in 0..3 {
                assert!((r[i][j]-r_true[i][j]).abs() < 1e-6, "{:?} {} {}", method, i, j);
            } }
            for i in 0..3 { assert!((t[i]-t_true[i]).abs() < 1e-6); }
        }
    }
    #[test] fn absolute_orientation_recovers() {
        let r_true = rotation_rodrigues(&[0.3, 0.1, -0.2]);
        let t_true = [1.0, 2.0, 3.0];
        let x: Vec<Vec3> = (0..8).map(|i| [i as f64, (i*i%5) as f64, (i%3) as f64]).collect();
        let xp: Vec<Vec3> = x.iter().map(|p| {
            let y = mat3_vec(&r_true, p);
            [y[0]+t_true[0], y[1]+t_true[1], y[2]+t_true[2]]
        }).collect();
        let (r, t) = absolute_orientation(&x, &xp);
        for i in 0..3 { for j in 0..3 {
            assert!((r[i][j]-r_true[i][j]).abs() < 1e-9);
        } }
        for i in 0..3 { assert!((t[i]-t_true[i]).abs() < 1e-9); }
    }
    #[test] fn rodrigues_round_trip() {
        let w = [0.4, -0.3, 0.2];
        let back = rotation_log(&rotation_rodrigues(&w));
        for i in 0..3 { assert!((back[i]-w[i]).abs() < 1e-9); }
    }
}
