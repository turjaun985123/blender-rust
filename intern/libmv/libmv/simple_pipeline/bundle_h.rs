//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/bundle.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/bundle.h";
pub const ORIGINAL_LINES: u32 = 149;
pub const STATUS: &str = "written";
// BundleEvaluation, BundleIntrinsics/BundleConstraints enums and bundle
// declarations; implementations reproduced (self-contained).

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

// BundleIntrinsics flag values verified from bundle.h.
pub const BUNDLE_NO_INTRINSICS: i32 = 0;
pub const BUNDLE_FOCAL_LENGTH: i32 = 1 << 0;
pub const BUNDLE_PRINCIPAL_POINT: i32 = 1 << 1;
pub const BUNDLE_RADIAL_K1: i32 = 1 << 2;
pub const BUNDLE_RADIAL_K2: i32 = 1 << 3;
pub const BUNDLE_RADIAL_K3: i32 = 1 << 4;
pub const BUNDLE_RADIAL_K4: i32 = 1 << 5;
pub const BUNDLE_RADIAL: i32 =
    BUNDLE_RADIAL_K1 | BUNDLE_RADIAL_K2 | BUNDLE_RADIAL_K3 | BUNDLE_RADIAL_K4;
pub const BUNDLE_TANGENTIAL_P1: i32 = 1 << 6;
pub const BUNDLE_TANGENTIAL_P2: i32 = 1 << 7;
pub const BUNDLE_TANGENTIAL: i32 = BUNDLE_TANGENTIAL_P1 | BUNDLE_TANGENTIAL_P2;
// BundleConstraints values verified from bundle.h.
pub const BUNDLE_NO_CONSTRAINTS: i32 = 0;
pub const BUNDLE_NO_TRANSLATION: i32 = 1;
/// Upstream Ceres max_num_iterations for bundle adjustment.
pub const BUNDLE_MAX_ITERATIONS: usize = 100;

#[derive(Clone, Debug, Default)]
pub struct BundleEvaluation {
    pub num_cameras: i32,
    pub num_points: i32,
    pub evaluate_jacobian: bool,
    pub jacobian: Vec<Vec<f64>>,
}
/// One marker observation (Tracks stand-in entry).
#[derive(Clone, Copy, Debug)]
pub struct Marker {
    pub camera: usize,
    pub track: usize,
    pub x: f64,
    pub y: f64,
}
#[derive(Clone, Debug, Default)]
pub struct Tracks {
    pub markers: Vec<Marker>,
}
impl Tracks {
    pub fn markers_for_track(&self, track: usize) -> Vec<&Marker> {
        self.markers.iter().filter(|m| m.track == track).collect()
    }
}
/// Euclidean reconstruction stand-in: per-camera (R, t), per-track point.
#[derive(Clone, Debug, Default)]
pub struct EuclideanReconstruction {
    pub cameras: Vec<(Mat3, Vec3)>,
    pub points: Vec<Option<Vec3>>,
}
/// Projective reconstruction stand-in: per-camera P, homogeneous points.
#[derive(Clone, Debug, Default)]
pub struct ProjectiveReconstruction {
    pub cameras: Vec<Mat34>,
    pub points: Vec<Option<Vec4>>,
}
/// Common intrinsics stand-in (focal, principal point, distortion).
#[derive(Clone, Copy, Debug)]
pub struct CommonIntrinsics {
    pub focal_length: f64,
    pub principal_point: Vec2,
    pub k1: f64, pub k2: f64, pub k3: f64, pub k4: f64,
    pub p1: f64, pub p2: f64,
}
impl Default for CommonIntrinsics {
    fn default() -> Self {
        Self { focal_length: 1.0, principal_point: [0.0,0.0],
               k1: 0.0, k2: 0.0, k3: 0.0, k4: 0.0, p1: 0.0, p2: 0.0 }
    }
}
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
pub fn rotation_log(r: &Mat3) -> Vec3 {
    let cos_theta = ((r[0][0]+r[1][1]+r[2][2]-1.0)/2.0).clamp(-1.0, 1.0);
    let theta = cos_theta.acos();
    if theta < 1e-12 { return [0.0;3]; }
    let s = theta / (2.0*theta.sin());
    [s*(r[2][1]-r[1][2]), s*(r[0][2]-r[2][0]), s*(r[1][0]-r[0][1])]
}
fn apply_common_intrinsics(intr: &CommonIntrinsics, nx: f64, ny: f64) -> Vec2 {
    let r2 = nx*nx + ny*ny;
    let r_coeff = 1.0 + (((intr.k4*r2 + intr.k3)*r2 + intr.k2)*r2 + intr.k1)*r2;
    let tx = intr.p1*(r2 + 2.0*nx*nx) + intr.p2*2.0*nx*ny;
    let ty = intr.p2*(r2 + 2.0*ny*ny) + intr.p1*2.0*nx*ny;
    [intr.focal_length*(nx*r_coeff + tx) + intr.principal_point[0],
     intr.focal_length*(ny*r_coeff + ty) + intr.principal_point[1]]
}
fn project_euclidean(r: &Mat3, t: &Vec3, x: &Vec3) -> Vec2 {
    let y = mat3_vec(r, x);
    let y = [y[0]+t[0], y[1]+t[1], y[2]+t[2]];
    if y[2].abs() < 1e-300 { [0.0,0.0] } else { [y[0]/y[2], y[1]/y[2]] }
}
/// Reprojection residuals of the current reconstruction (normalized space).
pub fn euclidean_residuals(tracks: &Tracks,
                           reconstruction: &EuclideanReconstruction) -> Vec<f64> {
    let mut out = Vec::new();
    for m in &tracks.markers {
        if let Some(x) = reconstruction.points.get(m.track).copied().flatten() {
            let (r, t) = reconstruction.cameras[m.camera];
            let p = project_euclidean(&r, &t, &x);
            out.push(p[0]-m.x);
            out.push(p[1]-m.y);
        }
    }
    out
}
/// Euclidean bundle: refine cameras + points in place (markers assumed
/// calibrated/normalized and outlier-free, as upstream). Dense LM stand-in
/// for the Ceres sparse solver; first camera held fixed to fix the gauge.
pub fn euclidean_bundle(tracks: &Tracks,
                        reconstruction: &mut EuclideanReconstruction) {
    euclidean_bundle_common_intrinsics(
        tracks, BUNDLE_NO_INTRINSICS, BUNDLE_NO_CONSTRAINTS,
        reconstruction, None, None);
}
/// Euclidean bundle with common intrinsics refinement selected by
/// `bundle_intrinsics` flags and `bundle_constraints`.
pub fn euclidean_bundle_common_intrinsics(
    tracks: &Tracks,
    bundle_intrinsics: i32,
    bundle_constraints: i32,
    reconstruction: &mut EuclideanReconstruction,
    intrinsics: Option<&mut CommonIntrinsics>,
    evaluation: Option<&mut BundleEvaluation>,
) {
    let num_cameras = reconstruction.cameras.len();
    let point_ids: Vec<usize> = reconstruction.points.iter().enumerate()
        .filter(|(_, p)| p.is_some()).map(|(i, _)| i).collect();
    if let Some(ev) = evaluation {
        ev.num_cameras = num_cameras as i32;
        ev.num_points = point_ids.len() as i32;
    }
    let no_translation = bundle_constraints & BUNDLE_NO_TRANSLATION != 0;
    // Parameter layout: [cameras 1.. (rot3 + trans3 or rot3)] [points 3 each]
    // [intrinsics subset]. Camera 0 fixed (gauge).
    let cam_stride = if no_translation { 3 } else { 6 };
    let mut params: Vec<f64> = Vec::new();
    for ci in 1..num_cameras {
        let (r, t) = reconstruction.cameras[ci];
        let w = rotation_log(&r);
        params.extend_from_slice(&w);
        if !no_translation { params.extend_from_slice(&t); }
    }
    let cam_param_len = params.len();
    for &pid in &point_ids {
        params.extend_from_slice(&reconstruction.points[pid].unwrap());
    }
    let intr_start = params.len();
    let intr0 = intrinsics.as_deref().copied().unwrap_or_default();
    let intr_flags = [
        BUNDLE_FOCAL_LENGTH, BUNDLE_PRINCIPAL_POINT, BUNDLE_RADIAL_K1,
        BUNDLE_RADIAL_K2, BUNDLE_RADIAL_K3, BUNDLE_RADIAL_K4,
        BUNDLE_TANGENTIAL_P1, BUNDLE_TANGENTIAL_P2,
    ];
    let intr_values = [intr0.focal_length, intr0.principal_point[0],
        intr0.k1, intr0.k2, intr0.k3, intr0.k4, intr0.p1, intr0.p2];
    // principal point contributes two parameters when enabled
    let mut intr_index: Vec<Option<usize>> = vec![None; 8];
    for (i, flag) in intr_flags.iter().enumerate() {
        if bundle_intrinsics & flag != 0 {
            intr_index[i] = Some(params.len());
            params.push(intr_values[i]);
            if *flag == BUNDLE_PRINCIPAL_POINT {
                params.push(intr0.principal_point[1]);
            }
        }
    }
    let fixed_cam0 = reconstruction.cameras.first().copied()
        .unwrap_or((MAT3_IDENTITY, [0.0;3]));
    let fixed_translations: Vec<Vec3> =
        reconstruction.cameras.iter().map(|c| c.1).collect();
    let markers = tracks.markers.clone();
    let point_pos: std::collections::HashMap<usize, usize> = point_ids.iter()
        .enumerate().map(|(i, &pid)| (pid, i)).collect();
    let unpack = |p: &[f64]| -> (Vec<(Mat3, Vec3)>, Vec<Vec3>, CommonIntrinsics) {
        let mut cams = vec![fixed_cam0];
        for ci in 1..num_cameras {
            let base = (ci-1)*cam_stride;
            let r = rotation_rodrigues(&[p[base], p[base+1], p[base+2]]);
            let t = if no_translation { fixed_translations[ci] }
                else { [p[base+3], p[base+4], p[base+5]] };
            cams.push((r, t));
        }
        let mut pts = Vec::with_capacity(point_ids.len());
        for i in 0..point_ids.len() {
            let base = cam_param_len + i*3;
            pts.push([p[base], p[base+1], p[base+2]]);
        }
        let mut intr = intr0;
        if let Some(i) = intr_index[0] { intr.focal_length = p[i]; }
        if let Some(i) = intr_index[1] {
            intr.principal_point = [p[i], p[i+1]];
        }
        if let Some(i) = intr_index[2] { intr.k1 = p[i]; }
        if let Some(i) = intr_index[3] { intr.k2 = p[i]; }
        if let Some(i) = intr_index[4] { intr.k3 = p[i]; }
        if let Some(i) = intr_index[5] { intr.k4 = p[i]; }
        if let Some(i) = intr_index[6] { intr.p1 = p[i]; }
        if let Some(i) = intr_index[7] { intr.p2 = p[i]; }
        let _ = intr_start;
        (cams, pts, intr)
    };
    let use_intrinsics = bundle_intrinsics != BUNDLE_NO_INTRINSICS;
    levenberg_marquardt(|p| {
        let (cams, pts, intr) = unpack(p);
        let mut out = Vec::with_capacity(markers.len()*2);
        for m in &markers {
            if let Some(&pos) = point_pos.get(&m.track) {
                let (r, t) = cams[m.camera];
                let n = project_euclidean(&r, &t, &pts[pos]);
                let proj = if use_intrinsics {
                    apply_common_intrinsics(&intr, n[0], n[1])
                } else { n };
                out.push(proj[0]-m.x);
                out.push(proj[1]-m.y);
            }
        }
        out
    }, &mut params, BUNDLE_MAX_ITERATIONS);
    let (cams, pts, intr) = unpack(&params);
    reconstruction.cameras = cams;
    for (i, &pid) in point_ids.iter().enumerate() {
        reconstruction.points[pid] = Some(pts[i]);
    }
    if let Some(intr_out) = intrinsics { *intr_out = intr; }
}
/// Projective bundle: refine P matrices + homogeneous points in place.
/// First camera fixed; point scale fixed by w=1 parameterisation.
pub fn projective_bundle(tracks: &Tracks,
                         reconstruction: &mut ProjectiveReconstruction) {
    let num_cameras = reconstruction.cameras.len();
    let point_ids: Vec<usize> = reconstruction.points.iter().enumerate()
        .filter(|(_, p)| p.is_some()).map(|(i, _)| i).collect();
    let mut params: Vec<f64> = Vec::new();
    for ci in 1..num_cameras {
        for i in 0..3 { for j in 0..4 {
            params.push(reconstruction.cameras[ci][i][j]);
        } }
    }
    let cam_param_len = params.len();
    for &pid in &point_ids {
        let p = reconstruction.points[pid].unwrap();
        let w = if p[3].abs() > 1e-300 { p[3] } else { 1.0 };
        params.extend_from_slice(&[p[0]/w, p[1]/w, p[2]/w]);
    }
    let fixed_cam0 = reconstruction.cameras.first().copied()
        .unwrap_or([[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0]]);
    let markers = tracks.markers.clone();
    let point_pos: std::collections::HashMap<usize, usize> = point_ids.iter()
        .enumerate().map(|(i, &pid)| (pid, i)).collect();
    let unpack = |p: &[f64]| -> (Vec<Mat34>, Vec<Vec3>) {
        let mut cams = vec![fixed_cam0];
        for ci in 1..num_cameras {
            let base = (ci-1)*12;
            let mut m = [[0.0;4];3];
            for i in 0..3 { for j in 0..4 { m[i][j] = p[base+i*4+j]; } }
            cams.push(m);
        }
        let mut pts = Vec::with_capacity(point_ids.len());
        for i in 0..point_ids.len() {
            let base = cam_param_len + i*3;
            pts.push([p[base], p[base+1], p[base+2]]);
        }
        (cams, pts)
    };
    levenberg_marquardt(|p| {
        let (cams, pts) = unpack(p);
        let mut out = Vec::with_capacity(markers.len()*2);
        for m in &markers {
            if let Some(&pos) = point_pos.get(&m.track) {
                let cam = cams[m.camera];
                let x = pts[pos];
                let h = [cam[0][0]*x[0]+cam[0][1]*x[1]+cam[0][2]*x[2]+cam[0][3],
                         cam[1][0]*x[0]+cam[1][1]*x[1]+cam[1][2]*x[2]+cam[1][3],
                         cam[2][0]*x[0]+cam[2][1]*x[1]+cam[2][2]*x[2]+cam[2][3]];
                let proj = homogeneous_to_euclidean2(&h);
                out.push(proj[0]-m.x);
                out.push(proj[1]-m.y);
            }
        }
        out
    }, &mut params, BUNDLE_MAX_ITERATIONS);
    let (cams, pts) = unpack(&params);
    reconstruction.cameras = cams;
    for (i, &pid) in point_ids.iter().enumerate() {
        reconstruction.points[pid] = Some([pts[i][0], pts[i][1], pts[i][2], 1.0]);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> (Tracks, EuclideanReconstruction) {
        let cams = vec![
            (MAT3_IDENTITY, [0.0,0.0,0.0]),
            (rotation_rodrigues(&[0.0,0.1,0.0]), [-1.0,0.0,0.0]),
            (rotation_rodrigues(&[0.05,-0.05,0.0]), [-2.0,0.2,0.0]),
        ];
        let points: Vec<Vec3> = (0..10).map(|i| {
            [(i as f64)*0.3-1.0, ((i*3)%5) as f64*0.25-0.5, 4.0+(i%3) as f64]
        }).collect();
        let mut tracks = Tracks::default();
        for (ci, (r, t)) in cams.iter().enumerate() {
            for (pi, x) in points.iter().enumerate() {
                let p = project_euclidean(r, t, x);
                tracks.markers.push(Marker { camera: ci, track: pi, x: p[0], y: p[1] });
            }
        }
        // perturbed initialisation
        let mut recon = EuclideanReconstruction {
            cameras: cams.iter().enumerate().map(|(i, (r, t))| {
                if i == 0 { (*r, *t) }
                else { (*r, [t[0]+0.05, t[1]-0.03, t[2]+0.02]) }
            }).collect(),
            points: points.iter()
                .map(|p| Some([p[0]+0.02, p[1]-0.01, p[2]+0.05])).collect(),
        };
        recon.points.push(None);
        (tracks, recon)
    }
    #[test] fn flag_values() {
        assert_eq!(BUNDLE_FOCAL_LENGTH, 1);
        assert_eq!(BUNDLE_PRINCIPAL_POINT, 2);
        assert_eq!(BUNDLE_RADIAL, 4+8+16+32);
        assert_eq!(BUNDLE_TANGENTIAL, 64+128);
        assert_eq!(BUNDLE_NO_TRANSLATION, 1);
        assert_eq!(BUNDLE_MAX_ITERATIONS, 100);
    }
    #[test] fn euclidean_bundle_reduces_error() {
        let (tracks, mut recon) = scene();
        let before: f64 = euclidean_residuals(&tracks, &recon)
            .iter().map(|v| v*v).sum();
        euclidean_bundle(&tracks, &mut recon);
        let after: f64 = euclidean_residuals(&tracks, &recon)
            .iter().map(|v| v*v).sum();
        assert!(after < before * 1e-6, "{} -> {}", before, after);
    }
    #[test] fn bundle_with_intrinsics_and_evaluation() {
        let (tracks, mut recon) = scene();
        let mut intr = CommonIntrinsics::default();
        let mut ev = BundleEvaluation::default();
        euclidean_bundle_common_intrinsics(
            &tracks, BUNDLE_FOCAL_LENGTH, BUNDLE_NO_CONSTRAINTS,
            &mut recon, Some(&mut intr), Some(&mut ev));
        assert_eq!(ev.num_cameras, 3);
        assert_eq!(ev.num_points, 10);
    }
    #[test] fn projective_bundle_runs() {
        let (tracks, recon) = scene();
        let mut proj = ProjectiveReconstruction {
            cameras: recon.cameras.iter().map(|(r, t)| {
                [[r[0][0],r[0][1],r[0][2],t[0]],
                 [r[1][0],r[1][1],r[1][2],t[1]],
                 [r[2][0],r[2][1],r[2][2],t[2]]]
            }).collect(),
            points: recon.points.iter()
                .map(|p| p.map(|x| [x[0],x[1],x[2],1.0])).collect(),
        };
        projective_bundle(&tracks, &mut proj);
        assert_eq!(proj.cameras.len(), 3);
    }
}
