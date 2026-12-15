//! Rust port of upstream Blender file `intern/libmv/libmv/multiview/test_data_sets.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/multiview/test_data_sets.h";
pub const ORIGINAL_LINES: u32 = 109;
pub const STATUS: &str = "written";
// TwoViewDataSet / NViewDataSet / nViewDatasetConfigator declarations;
// generators reproduced so the header port is self-contained.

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

/// Deterministic xorshift RNG in [-1, 1), stand-in for Eigen setRandom.
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self { Self(seed | 1) }
    pub fn next_f64(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        self.0 = x;
        ((x >> 11) as f64) / ((1u64 << 53) as f64) * 2.0 - 1.0
    }
    pub fn vec3(&mut self) -> Vec3 {
        [self.next_f64(), self.next_f64(), self.next_f64()]
    }
}
pub fn rotation_around_x(angle: f64) -> Mat3 {
    let (c, s) = (angle.cos(), angle.sin());
    [[1.0,0.0,0.0],[0.0,c,-s],[0.0,s,c]]
}
pub fn rotation_around_z(angle: f64) -> Mat3 {
    let (c, s) = (angle.cos(), angle.sin());
    [[c,-s,0.0],[s,c,0.0],[0.0,0.0,1.0]]
}
/// LookAt rotation: rows are camera axes for a camera looking along
/// `center` direction (libmv LookAt).
pub fn look_at(center: Vec3) -> Mat3 {
    let z = {
        let n = norm3(&center);
        if n == 0.0 { [0.0,0.0,1.0] } else { [center[0]/n, center[1]/n, center[2]/n] }
    };
    let up = if z[1].abs() < 0.99 { [0.0,1.0,0.0] } else { [1.0,0.0,0.0] };
    let x_raw = cross(&up, &z);
    let xn = norm3(&x_raw);
    let x = [x_raw[0]/xn, x_raw[1]/xn, x_raw[2]/xn];
    let y = cross(&z, &x);
    [x, y, z]
}
pub fn p_from_krt(k: &Mat3, r: &Mat3, t: &Vec3) -> Mat34 {
    let kr = mat3_mul(k, r);
    let kt = mat3_vec(k, t);
    [[kr[0][0],kr[0][1],kr[0][2],kt[0]],
     [kr[1][0],kr[1][1],kr[1][2],kt[1]],
     [kr[2][0],kr[2][1],kr[2][2],kt[2]]]
}
pub fn project(p: &Mat34, x: &Vec3) -> Vec2 {
    let h = [p[0][0]*x[0]+p[0][1]*x[1]+p[0][2]*x[2]+p[0][3],
             p[1][0]*x[0]+p[1][1]*x[1]+p[1][2]*x[2]+p[1][3],
             p[2][0]*x[0]+p[2][1]*x[1]+p[2][2]*x[2]+p[2][3]];
    homogeneous_to_euclidean2(&h)
}
#[derive(Clone, Debug)]
pub struct TwoViewDataSet {
    pub k1: Mat3, pub k2: Mat3,
    pub r1: Mat3, pub r2: Mat3,
    pub t1: Vec3, pub t2: Vec3,
    pub p1: Mat34, pub p2: Mat34,
    pub f: Mat3,
    pub x: Vec<Vec3>,
    pub x1: Vec<Vec2>, pub x2: Vec<Vec2>,
}
/// Upstream TwoRealisticCameras: K1 focal 320 centre (160,120), K2 focal
/// 360 centre (170,110) unless same_k; R1 = RotZ(-0.1), R2 = RotX(-0.1),
/// t1 = (1,1,10), t2 = (-2,-1,10), 30 random points in [-1,1]^3.
pub fn two_realistic_cameras(same_k: bool) -> TwoViewDataSet {
    let k1: Mat3 = [[320.0,0.0,160.0],[0.0,320.0,120.0],[0.0,0.0,1.0]];
    let k2: Mat3 = if same_k { k1 }
        else { [[360.0,0.0,170.0],[0.0,360.0,110.0],[0.0,0.0,1.0]] };
    let r1 = rotation_around_z(-0.1);
    let r2 = rotation_around_x(-0.1);
    let t1 = [1.0, 1.0, 10.0];
    let t2 = [-2.0, -1.0, 10.0];
    let p1 = p_from_krt(&k1, &r1, &t1);
    let p2 = p_from_krt(&k2, &r2, &t2);
    // F = [e2]x P2 P1^+ ; e2 = P2 * C1, C1 = null(P1)
    let rows: Vec<Vec<f64>> = p1.iter().map(|r| r.to_vec()).collect();
    let c = nullspace(&rows);
    let mut e = [0.0;3];
    for i in 0..3 { e[i] = p2[i][0]*c[0]+p2[i][1]*c[1]+p2[i][2]*c[2]+p2[i][3]*c[3]; }
    let mut p1p1t = [[0.0;3];3];
    for i in 0..3 { for j in 0..3 {
        p1p1t[i][j] = (0..4).map(|k| p1[i][k]*p1[j][k]).sum();
    } }
    let inv = mat3_inverse(&p1p1t).unwrap_or(MAT3_IDENTITY);
    let mut a = [[0.0;3];3];
    for i in 0..3 { for j in 0..3 {
        a[i][j] = (0..4).map(|k| p2[i][k]*p1[j][k]).sum();
    } }
    let f = mat3_mul(&mat3_mul(&skew(&e), &a), &inv);
    let mut rng = Rng::new(0x1234_5678_9abc_def0);
    let x: Vec<Vec3> = (0..30).map(|_| rng.vec3()).collect();
    let x1: Vec<Vec2> = x.iter().map(|p| project(&p1, p)).collect();
    let x2: Vec<Vec2> = x.iter().map(|p| project(&p2, p)).collect();
    TwoViewDataSet { k1, k2, r1, r2, t1, t2, p1, p2, f, x, x1, x2 }
}
#[derive(Clone, Debug)]
pub struct NViewDataSet {
    pub k: Vec<Mat3>,
    pub r: Vec<Mat3>,
    pub t: Vec<Vec3>,
    pub c: Vec<Vec3>,
    pub x: Vec<Vec3>,
    pub projections: Vec<Vec<Vec2>>,
    pub x_ids: Vec<Vec<u32>>,
    pub n: usize,
}
impl NViewDataSet {
    pub fn p(&self, i: usize) -> Mat34 { p_from_krt(&self.k[i], &self.r[i], &self.t[i]) }
    /// Fundamental matrix between views i and j: F = [e_j]x P_j P_i^+.
    pub fn f(&self, i: usize, j: usize) -> Mat3 {
        let (pi, pj) = (self.p(i), self.p(j));
        let rows: Vec<Vec<f64>> = pi.iter().map(|r| r.to_vec()).collect();
        let c = nullspace(&rows);
        let mut e = [0.0;3];
        for a in 0..3 { e[a] = pj[a][0]*c[0]+pj[a][1]*c[1]+pj[a][2]*c[2]+pj[a][3]*c[3]; }
        let mut pp = [[0.0;3];3];
        for a in 0..3 { for b in 0..3 {
            pp[a][b] = (0..4).map(|k| pi[a][k]*pi[b][k]).sum();
        } }
        let inv = mat3_inverse(&pp).unwrap_or(MAT3_IDENTITY);
        let mut a = [[0.0;3];3];
        for x in 0..3 { for y in 0..3 {
            a[x][y] = (0..4).map(|k| pj[x][k]*pi[y][k]).sum();
        } }
        mat3_mul(&mat3_mul(&skew(&e), &a), &inv)
    }
    pub fn reproject(&mut self) {
        for i in 0..self.n {
            let p = self.p(i);
            let ids = self.x_ids[i].clone();
            self.projections[i] = ids.iter()
                .map(|&id| project(&p, &self.x[id as usize])).collect();
        }
    }
}
/// Defaults verified upstream: fx=fy=1000, cx=cy=500, distance=1.5,
/// jitter_amount=0.01.
#[derive(Clone, Copy, Debug)]
pub struct NViewDatasetConfigator {
    pub fx: i32, pub fy: i32, pub cx: i32, pub cy: i32,
    pub dist: f64, pub jitter_amount: f64,
}
impl Default for NViewDatasetConfigator {
    fn default() -> Self {
        Self { fx: 1000, fy: 1000, cx: 500, cy: 500,
               dist: 1.5, jitter_amount: 0.01 }
    }
}
fn make_cameras(d: &mut NViewDataSet, config: &NViewDatasetConfigator,
                rng: &mut Rng) {
    for i in 0..d.n {
        let theta = i as f64 * 2.0 * std::f64::consts::PI / d.n as f64;
        let center = [theta.sin()*config.dist, 0.0, theta.cos()*config.dist];
        d.c[i] = center;
        let jitter = rng.vec3();
        let cn = norm3(&center).max(1e-12);
        let lookdir = [-center[0] + jitter[0]*config.jitter_amount/cn,
                       -center[1] + jitter[1]*config.jitter_amount/cn,
                       -center[2] + jitter[2]*config.jitter_amount/cn];
        d.k[i] = [[config.fx as f64, 0.0, config.cx as f64],
                  [0.0, config.fy as f64, config.cy as f64],
                  [0.0, 0.0, 1.0]];
        d.r[i] = look_at(lookdir);
        let rc = mat3_vec(&d.r[i], &center);
        d.t[i] = [-rc[0], -rc[1], -rc[2]];
    }
}
fn empty_dataset(nviews: usize, npoints: usize, rng: &mut Rng) -> NViewDataSet {
    NViewDataSet {
        k: vec![MAT3_IDENTITY; nviews],
        r: vec![MAT3_IDENTITY; nviews],
        t: vec![[0.0;3]; nviews],
        c: vec![[0.0;3]; nviews],
        x: (0..npoints).map(|_| {
            let v = rng.vec3(); [v[0]*0.6, v[1]*0.6, v[2]*0.6]
        }).collect(),
        projections: vec![Vec::new(); nviews],
        x_ids: vec![Vec::new(); nviews],
        n: nviews,
    }
}
/// All points seen by all cameras on a circle of radius config.dist.
pub fn n_realistic_cameras_full(nviews: usize, npoints: usize,
                                config: &NViewDatasetConfigator) -> NViewDataSet {
    let mut rng = Rng::new(0x0fed_cba9_8765_4321);
    let mut d = empty_dataset(nviews, npoints, &mut rng);
    make_cameras(&mut d, config, &mut rng);
    for i in 0..nviews {
        d.x_ids[i] = (0..npoints as u32).collect();
    }
    d.reproject();
    d
}
/// Sparse variant: each point visible with probability view_ratio, at
/// least min_projections per view.
pub fn n_realistic_cameras_sparse(nviews: usize, npoints: usize,
                                  view_ratio: f32, min_projections: usize,
                                  config: &NViewDatasetConfigator) -> NViewDataSet {
    let mut rng = Rng::new(0x1357_9bdf_2468_ace0);
    let mut d = empty_dataset(nviews, npoints, &mut rng);
    let mut visibility = vec![vec![false; npoints]; nviews];
    for i in 0..nviews {
        let mut count = 0usize;
        for j in 0..npoints {
            let r = (rng.next_f64() + 1.0) / 2.0;
            if r <= view_ratio as f64 { visibility[i][j] = true; count += 1; }
        }
        let mut j = 0;
        while count < min_projections && j < npoints {
            if !visibility[i][j] { visibility[i][j] = true; count += 1; }
            j += 1;
        }
        d.x_ids[i] = (0..npoints).filter(|&j| visibility[i][j])
            .map(|j| j as u32).collect();
    }
    make_cameras(&mut d, config, &mut rng);
    d.reproject();
    d
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn two_cameras_epipolar() {
        let d = two_realistic_cameras(false);
        assert_eq!(d.x.len(), 30);
        for i in 0..30 {
            let fx1 = mat3_vec(&d.f, &[d.x1[i][0], d.x1[i][1], 1.0]);
            let v = d.x2[i][0]*fx1[0] + d.x2[i][1]*fx1[1] + fx1[2];
            let scale = mat3_frobenius(&d.f);
            assert!(v.abs() / scale < 1e-6, "{}", v/scale);
        }
        assert_eq!(two_realistic_cameras(true).k1, two_realistic_cameras(true).k2);
    }
    #[test] fn config_defaults() {
        let c = NViewDatasetConfigator::default();
        assert_eq!((c.fx, c.fy, c.cx, c.cy), (1000, 1000, 500, 500));
        assert_eq!(c.dist, 1.5);
        assert_eq!(c.jitter_amount, 0.01);
    }
    #[test] fn nview_full_and_sparse() {
        let cfg = NViewDatasetConfigator::default();
        let d = n_realistic_cameras_full(4, 20, &cfg);
        assert_eq!(d.n, 4);
        assert!(d.projections.iter().all(|p| p.len() == 20));
        let s = n_realistic_cameras_sparse(4, 20, 0.5, 5, &cfg);
        assert!(s.x_ids.iter().all(|ids| ids.len() >= 5));
    }
}
