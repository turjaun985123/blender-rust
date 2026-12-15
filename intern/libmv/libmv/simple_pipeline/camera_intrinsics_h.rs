//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/camera_intrinsics.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/camera_intrinsics.h";
pub const ORIGINAL_LINES: u32 = 517;
pub const STATUS: &str = "written";
// CameraIntrinsics + Polynomial/Division/Nuke/Brown declarations;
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DistortionModelType { Polynomial, Division, Nuke, Brown }

/// Packed parameter block (packed_intrinsics stand-in): focal, principal
/// point, k1..k4, p1, p2 in upstream offset order.
#[derive(Clone, Copy, Debug, Default)]
pub struct PackedIntrinsics {
    pub parameters: [f64; 9],
}
impl PackedIntrinsics {
    pub const OFFSET_FOCAL_LENGTH: usize = 0;
    pub const OFFSET_PRINCIPAL_POINT_X: usize = 1;
    pub const OFFSET_PRINCIPAL_POINT_Y: usize = 2;
    pub const OFFSET_K1: usize = 3;
    pub const OFFSET_K2: usize = 4;
    pub const OFFSET_K3: usize = 5;
    pub const OFFSET_K4: usize = 6;
    pub const OFFSET_P1: usize = 7;
    pub const OFFSET_P2: usize = 8;
    pub fn set_focal_length(&mut self, v: f64) {
        self.parameters[Self::OFFSET_FOCAL_LENGTH] = v;
    }
    pub fn focal_length(&self) -> f64 { self.parameters[Self::OFFSET_FOCAL_LENGTH] }
    pub fn set_principal_point(&mut self, x: f64, y: f64) {
        self.parameters[Self::OFFSET_PRINCIPAL_POINT_X] = x;
        self.parameters[Self::OFFSET_PRINCIPAL_POINT_Y] = y;
    }
    pub fn principal_point_x(&self) -> f64 {
        self.parameters[Self::OFFSET_PRINCIPAL_POINT_X]
    }
    pub fn principal_point_y(&self) -> f64 {
        self.parameters[Self::OFFSET_PRINCIPAL_POINT_Y]
    }
}

/// Common intrinsics state: image size + K (identity by default, as upstream).
#[derive(Clone, Copy, Debug)]
pub struct CameraIntrinsicsBase {
    pub image_width: i32,
    pub image_height: i32,
    pub k: Mat3,
}
impl Default for CameraIntrinsicsBase {
    fn default() -> Self {
        Self { image_width: 0, image_height: 0, k: MAT3_IDENTITY }
    }
}
impl CameraIntrinsicsBase {
    pub fn focal_length(&self) -> f64 { self.k[0][0] }
    pub fn focal_length_x(&self) -> f64 { self.k[0][0] }
    pub fn focal_length_y(&self) -> f64 { self.k[1][1] }
    pub fn principal_point_x(&self) -> f64 { self.k[0][2] }
    pub fn principal_point_y(&self) -> f64 { self.k[1][2] }
    pub fn set_image_size(&mut self, width: i32, height: i32) {
        self.image_width = width; self.image_height = height;
    }
    pub fn set_k(&mut self, new_k: Mat3) { self.k = new_k; }
    pub fn set_focal_length(&mut self, focal_x: f64, focal_y: f64) {
        self.k[0][0] = focal_x; self.k[1][1] = focal_y;
    }
    pub fn set_principal_point(&mut self, cx: f64, cy: f64) {
        self.k[0][2] = cx; self.k[1][2] = cy;
    }
    pub fn image_space_to_normalized(&self, image_x: f64, image_y: f64) -> (f64, f64) {
        ((image_x - self.principal_point_x()) / self.focal_length_x(),
         (image_y - self.principal_point_y()) / self.focal_length_y())
    }
    pub fn normalized_to_image_space(&self, nx: f64, ny: f64) -> (f64, f64) {
        (nx * self.focal_length_x() + self.principal_point_x(),
         ny * self.focal_length_y() + self.principal_point_y())
    }
    pub fn pack(&self, packed: &mut PackedIntrinsics) {
        packed.set_focal_length(self.focal_length());
        packed.set_principal_point(self.principal_point_x(),
                                   self.principal_point_y());
    }
    pub fn unpack(&mut self, packed: &PackedIntrinsics) {
        self.set_focal_length(packed.focal_length(), packed.focal_length());
        self.set_principal_point(packed.principal_point_x(),
                                 packed.principal_point_y());
    }
}

/// Distortion model interface (upstream virtual Apply/InvertIntrinsics).
pub trait CameraIntrinsics {
    fn base(&self) -> &CameraIntrinsicsBase;
    fn base_mut(&mut self) -> &mut CameraIntrinsicsBase;
    fn distortion_model_type(&self) -> DistortionModelType;
    /// Normalized (undistorted) -> image (distorted) coordinates.
    fn apply_intrinsics(&self, nx: f64, ny: f64) -> (f64, f64);
    /// Image (distorted) -> normalized (undistorted) coordinates.
    fn invert_intrinsics(&self, image_x: f64, image_y: f64) -> (f64, f64);
    fn pack(&self, packed: &mut PackedIntrinsics) { self.base().pack(packed); }
    fn unpack(&mut self, packed: &PackedIntrinsics) { self.base_mut().unpack(packed); }
    /// Warp a whole buffer: output pixel (x,y) samples the input at the
    /// corresponding distorted location (bilinear, border-clamped).
    /// `distort` selects direction; overscan scales about the centre.
    fn warp_buffer(&self, input: &[f32], width: usize, height: usize,
                   overscan: f64, channels: usize, distort: bool) -> Vec<f32> {
        let mut out = vec![0.0f32; width*height*channels];
        let cx = width as f64 / 2.0;
        let cy = height as f64 / 2.0;
        for y in 0..height { for x in 0..width {
            let px = cx + (x as f64 - cx) * overscan;
            let py = cy + (y as f64 - cy) * overscan;
            let (sx, sy) = if distort {
                let (nx, ny) = self.base().image_space_to_normalized(px, py);
                self.apply_intrinsics(nx, ny)
            } else {
                let (nx, ny) = self.invert_intrinsics(px, py);
                self.base().normalized_to_image_space(nx, ny)
            };
            for c in 0..channels {
                out[(y*width+x)*channels+c] =
                    sample_bilinear(input, width, height, channels, sy, sx, c);
            }
        } }
        out
    }
    fn distort_buffer(&self, input: &[f32], width: usize, height: usize,
                      overscan: f64, channels: usize) -> Vec<f32> {
        self.warp_buffer(input, width, height, overscan, channels, true)
    }
    fn undistort_buffer(&self, input: &[f32], width: usize, height: usize,
                        overscan: f64, channels: usize) -> Vec<f32> {
        self.warp_buffer(input, width, height, overscan, channels, false)
    }
}
pub fn sample_bilinear(input: &[f32], width: usize, height: usize,
                       channels: usize, y: f64, x: f64, c: usize) -> f32 {
    if width == 0 || height == 0 { return 0.0; }
    let x = x.clamp(0.0, (width-1) as f64);
    let y = y.clamp(0.0, (height-1) as f64);
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0+1).min(width-1), (y0+1).min(height-1));
    let (fx, fy) = ((x-x0 as f64) as f32, (y-y0 as f64) as f32);
    let at = |yy: usize, xx: usize| input[(yy*width+xx)*channels+c];
    let top = at(y0,x0)*(1.0-fx) + at(y0,x1)*fx;
    let bot = at(y1,x0)*(1.0-fx) + at(y1,x1)*fx;
    top*(1.0-fy) + bot*fy
}
/// Lookup warp grid stand-in: precomputed source offsets per pixel
/// (upstream stores int16 + uint8 fraction; f64 pairs here).
#[derive(Clone, Debug, Default)]
pub struct LookupWarpGrid {
    pub width: usize,
    pub height: usize,
    pub overscan: f64,
    pub offsets: Vec<(f64, f64)>,
}
impl LookupWarpGrid {
    pub fn reset(&mut self) {
        self.width = 0; self.height = 0; self.overscan = 0.0;
        self.offsets.clear();
    }
    pub fn update<C: CameraIntrinsics>(&mut self, intrinsics: &C,
                                       width: usize, height: usize,
                                       overscan: f64, distort: bool) {
        self.width = width; self.height = height; self.overscan = overscan;
        self.offsets = Vec::with_capacity(width*height);
        let cx = width as f64 / 2.0;
        let cy = height as f64 / 2.0;
        for y in 0..height { for x in 0..width {
            let px = cx + (x as f64 - cx) * overscan;
            let py = cy + (y as f64 - cy) * overscan;
            let (sx, sy) = if distort {
                let (nx, ny) = intrinsics.base().image_space_to_normalized(px, py);
                intrinsics.apply_intrinsics(nx, ny)
            } else {
                let (nx, ny) = intrinsics.invert_intrinsics(px, py);
                intrinsics.base().normalized_to_image_space(nx, ny)
            };
            self.offsets.push((sx, sy));
        } }
    }
    pub fn apply(&self, input: &[f32], channels: usize) -> Vec<f32> {
        let mut out = vec![0.0f32; self.width*self.height*channels];
        for y in 0..self.height { for x in 0..self.width {
            let (sx, sy) = self.offsets[y*self.width+x];
            for c in 0..channels {
                out[(y*self.width+x)*channels+c] = sample_bilinear(
                    input, self.width, self.height, channels, sy, sx, c);
            }
        } }
        out
    }
}
fn invert_by_newton<F: Fn(f64,f64)->(f64,f64)>(apply: F, tx: f64, ty: f64,
                                               guess: (f64,f64)) -> (f64,f64) {
    // Solve apply(nx,ny) = (tx,ty) in normalized space via LM.
    let mut p = vec![guess.0, guess.1];
    levenberg_marquardt(|q| {
        let (ax, ay) = apply(q[0], q[1]);
        vec![ax-tx, ay-ty]
    }, &mut p, 50);
    (p[0], p[1])
}

/// Polynomial model: parameters [k1,k2,k3,p1,p2] (upstream offsets).
#[derive(Clone, Copy, Debug, Default)]
pub struct PolynomialCameraIntrinsics {
    pub base: CameraIntrinsicsBase,
    pub parameters: [f64; 5],
}
impl PolynomialCameraIntrinsics {
    pub const OFFSET_K1: usize = 0;
    pub const OFFSET_K2: usize = 1;
    pub const OFFSET_K3: usize = 2;
    pub const OFFSET_P1: usize = 3;
    pub const OFFSET_P2: usize = 4;
    pub const NUM_PARAMETERS: usize = 5;
    pub fn k1(&self) -> f64 { self.parameters[Self::OFFSET_K1] }
    pub fn k2(&self) -> f64 { self.parameters[Self::OFFSET_K2] }
    pub fn k3(&self) -> f64 { self.parameters[Self::OFFSET_K3] }
    pub fn p1(&self) -> f64 { self.parameters[Self::OFFSET_P1] }
    pub fn p2(&self) -> f64 { self.parameters[Self::OFFSET_P2] }
    pub fn set_radial_distortion(&mut self, k1: f64, k2: f64, k3: f64) {
        self.parameters[Self::OFFSET_K1] = k1;
        self.parameters[Self::OFFSET_K2] = k2;
        self.parameters[Self::OFFSET_K3] = k3;
    }
    pub fn set_tangential_distortion(&mut self, p1: f64, p2: f64) {
        self.parameters[Self::OFFSET_P1] = p1;
        self.parameters[Self::OFFSET_P2] = p2;
    }
    fn distort_normalized(&self, x: f64, y: f64) -> (f64, f64) {
        let r2 = x*x + y*y;
        let r4 = r2*r2;
        let r6 = r4*r2;
        let r_coeff = 1.0 + self.k1()*r2 + self.k2()*r4 + self.k3()*r6;
        (x*r_coeff + 2.0*self.p1()*x*y + self.p2()*(r2 + 2.0*x*x),
         y*r_coeff + 2.0*self.p2()*x*y + self.p1()*(r2 + 2.0*y*y))
    }
}
impl CameraIntrinsics for PolynomialCameraIntrinsics {
    fn base(&self) -> &CameraIntrinsicsBase { &self.base }
    fn base_mut(&mut self) -> &mut CameraIntrinsicsBase { &mut self.base }
    fn distortion_model_type(&self) -> DistortionModelType {
        DistortionModelType::Polynomial
    }
    fn apply_intrinsics(&self, nx: f64, ny: f64) -> (f64, f64) {
        let (xd, yd) = self.distort_normalized(nx, ny);
        self.base.normalized_to_image_space(xd, yd)
    }
    fn invert_intrinsics(&self, image_x: f64, image_y: f64) -> (f64, f64) {
        let (tx, ty) = self.base.image_space_to_normalized(image_x, image_y);
        invert_by_newton(|x, y| self.distort_normalized(x, y), tx, ty, (tx, ty))
    }
    fn pack(&self, packed: &mut PackedIntrinsics) {
        self.base.pack(packed);
        packed.parameters[PackedIntrinsics::OFFSET_K1] = self.k1();
        packed.parameters[PackedIntrinsics::OFFSET_K2] = self.k2();
        packed.parameters[PackedIntrinsics::OFFSET_K3] = self.k3();
        packed.parameters[PackedIntrinsics::OFFSET_P1] = self.p1();
        packed.parameters[PackedIntrinsics::OFFSET_P2] = self.p2();
    }
    fn unpack(&mut self, packed: &PackedIntrinsics) {
        self.base.unpack(packed);
        self.set_radial_distortion(
            packed.parameters[PackedIntrinsics::OFFSET_K1],
            packed.parameters[PackedIntrinsics::OFFSET_K2],
            packed.parameters[PackedIntrinsics::OFFSET_K3]);
        self.set_tangential_distortion(
            packed.parameters[PackedIntrinsics::OFFSET_P1],
            packed.parameters[PackedIntrinsics::OFFSET_P2]);
    }
}

/// Division model: parameters [k1,k2]; xd = x / (1 + k1 r2 + k2 r4).
#[derive(Clone, Copy, Debug, Default)]
pub struct DivisionCameraIntrinsics {
    pub base: CameraIntrinsicsBase,
    pub parameters: [f64; 2],
}
impl DivisionCameraIntrinsics {
    pub const OFFSET_K1: usize = 0;
    pub const OFFSET_K2: usize = 1;
    pub const NUM_PARAMETERS: usize = 2;
    pub fn k1(&self) -> f64 { self.parameters[Self::OFFSET_K1] }
    pub fn k2(&self) -> f64 { self.parameters[Self::OFFSET_K2] }
    pub fn set_distortion(&mut self, k1: f64, k2: f64) {
        self.parameters = [k1, k2];
    }
    fn distort_normalized(&self, x: f64, y: f64) -> (f64, f64) {
        let r2 = x*x + y*y;
        let denom = 1.0 + self.k1()*r2 + self.k2()*r2*r2;
        (x/denom, y/denom)
    }
}
impl CameraIntrinsics for DivisionCameraIntrinsics {
    fn base(&self) -> &CameraIntrinsicsBase { &self.base }
    fn base_mut(&mut self) -> &mut CameraIntrinsicsBase { &mut self.base }
    fn distortion_model_type(&self) -> DistortionModelType {
        DistortionModelType::Division
    }
    fn apply_intrinsics(&self, nx: f64, ny: f64) -> (f64, f64) {
        let (xd, yd) = self.distort_normalized(nx, ny);
        self.base.normalized_to_image_space(xd, yd)
    }
    fn invert_intrinsics(&self, image_x: f64, image_y: f64) -> (f64, f64) {
        let (tx, ty) = self.base.image_space_to_normalized(image_x, image_y);
        invert_by_newton(|x, y| self.distort_normalized(x, y), tx, ty, (tx, ty))
    }
    fn pack(&self, packed: &mut PackedIntrinsics) {
        self.base.pack(packed);
        packed.parameters[PackedIntrinsics::OFFSET_K1] = self.k1();
        packed.parameters[PackedIntrinsics::OFFSET_K2] = self.k2();
    }
    fn unpack(&mut self, packed: &PackedIntrinsics) {
        self.base.unpack(packed);
        self.set_distortion(packed.parameters[PackedIntrinsics::OFFSET_K1],
                            packed.parameters[PackedIntrinsics::OFFSET_K2]);
    }
}

/// Nuke model: parameters [k1,k2,p1,p2]. Upstream defines undistortion
/// directly and inverts it iteratively for Apply; here the same polynomial
/// form is used with iterative inversion in the opposite direction.
#[derive(Clone, Copy, Debug, Default)]
pub struct NukeCameraIntrinsics {
    pub base: CameraIntrinsicsBase,
    pub parameters: [f64; 4],
}
impl NukeCameraIntrinsics {
    pub const OFFSET_K1: usize = 0;
    pub const OFFSET_K2: usize = 1;
    pub const OFFSET_P1: usize = 2;
    pub const OFFSET_P2: usize = 3;
    pub const NUM_PARAMETERS: usize = 4;
    pub fn k1(&self) -> f64 { self.parameters[Self::OFFSET_K1] }
    pub fn k2(&self) -> f64 { self.parameters[Self::OFFSET_K2] }
    pub fn p1(&self) -> f64 { self.parameters[Self::OFFSET_P1] }
    pub fn p2(&self) -> f64 { self.parameters[Self::OFFSET_P2] }
    pub fn set_radial_distortion(&mut self, k1: f64, k2: f64) {
        self.parameters[Self::OFFSET_K1] = k1;
        self.parameters[Self::OFFSET_K2] = k2;
    }
    pub fn set_tangential_distortion(&mut self, p1: f64, p2: f64) {
        self.parameters[Self::OFFSET_P1] = p1;
        self.parameters[Self::OFFSET_P2] = p2;
    }
    fn distort_normalized(&self, x: f64, y: f64) -> (f64, f64) {
        let r2 = x*x + y*y;
        let r_coeff = 1.0 + self.k1()*r2 + self.k2()*r2*r2;
        (x*r_coeff + 2.0*self.p1()*x*y + self.p2()*(r2 + 2.0*x*x),
         y*r_coeff + 2.0*self.p2()*x*y + self.p1()*(r2 + 2.0*y*y))
    }
}
impl CameraIntrinsics for NukeCameraIntrinsics {
    fn base(&self) -> &CameraIntrinsicsBase { &self.base }
    fn base_mut(&mut self) -> &mut CameraIntrinsicsBase { &mut self.base }
    fn distortion_model_type(&self) -> DistortionModelType {
        DistortionModelType::Nuke
    }
    fn apply_intrinsics(&self, nx: f64, ny: f64) -> (f64, f64) {
        let (xd, yd) = self.distort_normalized(nx, ny);
        self.base.normalized_to_image_space(xd, yd)
    }
    fn invert_intrinsics(&self, image_x: f64, image_y: f64) -> (f64, f64) {
        let (tx, ty) = self.base.image_space_to_normalized(image_x, image_y);
        invert_by_newton(|x, y| self.distort_normalized(x, y), tx, ty, (tx, ty))
    }
    fn pack(&self, packed: &mut PackedIntrinsics) {
        self.base.pack(packed);
        packed.parameters[PackedIntrinsics::OFFSET_K1] = self.k1();
        packed.parameters[PackedIntrinsics::OFFSET_K2] = self.k2();
        packed.parameters[PackedIntrinsics::OFFSET_P1] = self.p1();
        packed.parameters[PackedIntrinsics::OFFSET_P2] = self.p2();
    }
    fn unpack(&mut self, packed: &PackedIntrinsics) {
        self.base.unpack(packed);
        self.set_radial_distortion(
            packed.parameters[PackedIntrinsics::OFFSET_K1],
            packed.parameters[PackedIntrinsics::OFFSET_K2]);
        self.set_tangential_distortion(
            packed.parameters[PackedIntrinsics::OFFSET_P1],
            packed.parameters[PackedIntrinsics::OFFSET_P2]);
    }
}

/// Brown model: parameters [k1,k2,k3,k4,p1,p2]; note tangential convention
/// differs from Polynomial (p1 multiplies (r2+2x2) in x), as upstream.
#[derive(Clone, Copy, Debug, Default)]
pub struct BrownCameraIntrinsics {
    pub base: CameraIntrinsicsBase,
    pub parameters: [f64; 6],
}
impl BrownCameraIntrinsics {
    pub const OFFSET_K1: usize = 0;
    pub const OFFSET_K2: usize = 1;
    pub const OFFSET_K3: usize = 2;
    pub const OFFSET_K4: usize = 3;
    pub const OFFSET_P1: usize = 4;
    pub const OFFSET_P2: usize = 5;
    pub const NUM_PARAMETERS: usize = 6;
    pub fn k1(&self) -> f64 { self.parameters[Self::OFFSET_K1] }
    pub fn k2(&self) -> f64 { self.parameters[Self::OFFSET_K2] }
    pub fn k3(&self) -> f64 { self.parameters[Self::OFFSET_K3] }
    pub fn k4(&self) -> f64 { self.parameters[Self::OFFSET_K4] }
    pub fn p1(&self) -> f64 { self.parameters[Self::OFFSET_P1] }
    pub fn p2(&self) -> f64 { self.parameters[Self::OFFSET_P2] }
    pub fn set_radial_distortion(&mut self, k1: f64, k2: f64, k3: f64, k4: f64) {
        self.parameters[Self::OFFSET_K1] = k1;
        self.parameters[Self::OFFSET_K2] = k2;
        self.parameters[Self::OFFSET_K3] = k3;
        self.parameters[Self::OFFSET_K4] = k4;
    }
    pub fn set_tangential_distortion(&mut self, p1: f64, p2: f64) {
        self.parameters[Self::OFFSET_P1] = p1;
        self.parameters[Self::OFFSET_P2] = p2;
    }
    fn distort_normalized(&self, x: f64, y: f64) -> (f64, f64) {
        let x2 = x*x; let y2 = y*y;
        let xy2 = 2.0*x*y;
        let r2 = x2 + y2;
        let r_coeff = 1.0 + (((self.k4()*r2 + self.k3())*r2 + self.k2())*r2
                             + self.k1())*r2;
        let tx = self.p1()*(r2 + 2.0*x2) + self.p2()*xy2;
        let ty = self.p2()*(r2 + 2.0*y2) + self.p1()*xy2;
        (x*r_coeff + tx, y*r_coeff + ty)
    }
}
impl CameraIntrinsics for BrownCameraIntrinsics {
    fn base(&self) -> &CameraIntrinsicsBase { &self.base }
    fn base_mut(&mut self) -> &mut CameraIntrinsicsBase { &mut self.base }
    fn distortion_model_type(&self) -> DistortionModelType {
        DistortionModelType::Brown
    }
    fn apply_intrinsics(&self, nx: f64, ny: f64) -> (f64, f64) {
        let (xd, yd) = self.distort_normalized(nx, ny);
        self.base.normalized_to_image_space(xd, yd)
    }
    fn invert_intrinsics(&self, image_x: f64, image_y: f64) -> (f64, f64) {
        let (tx, ty) = self.base.image_space_to_normalized(image_x, image_y);
        invert_by_newton(|x, y| self.distort_normalized(x, y), tx, ty, (tx, ty))
    }
    fn pack(&self, packed: &mut PackedIntrinsics) {
        self.base.pack(packed);
        packed.parameters[PackedIntrinsics::OFFSET_K1] = self.k1();
        packed.parameters[PackedIntrinsics::OFFSET_K2] = self.k2();
        packed.parameters[PackedIntrinsics::OFFSET_K3] = self.k3();
        packed.parameters[PackedIntrinsics::OFFSET_K4] = self.k4();
        packed.parameters[PackedIntrinsics::OFFSET_P1] = self.p1();
        packed.parameters[PackedIntrinsics::OFFSET_P2] = self.p2();
    }
    fn unpack(&mut self, packed: &PackedIntrinsics) {
        self.base.unpack(packed);
        self.set_radial_distortion(
            packed.parameters[PackedIntrinsics::OFFSET_K1],
            packed.parameters[PackedIntrinsics::OFFSET_K2],
            packed.parameters[PackedIntrinsics::OFFSET_K3],
            packed.parameters[PackedIntrinsics::OFFSET_K4]);
        self.set_tangential_distortion(
            packed.parameters[PackedIntrinsics::OFFSET_P1],
            packed.parameters[PackedIntrinsics::OFFSET_P2]);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn poly() -> PolynomialCameraIntrinsics {
        let mut c = PolynomialCameraIntrinsics::default();
        c.base.set_image_size(640, 480);
        c.base.set_focal_length(500.0, 500.0);
        c.base.set_principal_point(320.0, 240.0);
        c.set_radial_distortion(-0.1, 0.01, 0.0);
        c.set_tangential_distortion(0.001, -0.002);
        c
    }
    #[test] fn defaults_identity_k() {
        let c = PolynomialCameraIntrinsics::default();
        assert_eq!(c.base.k, MAT3_IDENTITY);
        assert_eq!(c.distortion_model_type(), DistortionModelType::Polynomial);
    }
    #[test] fn apply_invert_round_trip() {
        let c = poly();
        let (ix, iy) = c.apply_intrinsics(0.2, -0.1);
        let (nx, ny) = c.invert_intrinsics(ix, iy);
        assert!((nx-0.2).abs() < 1e-9 && (ny+0.1).abs() < 1e-9);
    }
    #[test] fn division_and_brown_round_trip() {
        let mut d = DivisionCameraIntrinsics::default();
        d.base.set_focal_length(400.0, 400.0);
        d.set_distortion(0.05, -0.01);
        let (ix, iy) = d.apply_intrinsics(0.3, 0.2);
        let (nx, ny) = d.invert_intrinsics(ix, iy);
        assert!((nx-0.3).abs() < 1e-9 && (ny-0.2).abs() < 1e-9);
        let mut b = BrownCameraIntrinsics::default();
        b.base.set_focal_length(400.0, 400.0);
        b.set_radial_distortion(-0.05, 0.01, 0.0, 0.0);
        b.set_tangential_distortion(0.001, 0.002);
        let (ix, iy) = b.apply_intrinsics(-0.2, 0.25);
        let (nx, ny) = b.invert_intrinsics(ix, iy);
        assert!((nx+0.2).abs() < 1e-9 && (ny-0.25).abs() < 1e-9);
    }
    #[test] fn pack_unpack() {
        let c = poly();
        let mut packed = PackedIntrinsics::default();
        c.pack(&mut packed);
        let mut c2 = PolynomialCameraIntrinsics::default();
        c2.unpack(&packed);
        assert_eq!(c2.k1(), c.k1());
        assert_eq!(c2.base.focal_length(), 500.0);
        assert_eq!(c2.base.principal_point_x(), 320.0);
    }
    #[test] fn buffer_identity_when_no_distortion() {
        let mut c = PolynomialCameraIntrinsics::default();
        c.base.set_focal_length(100.0, 100.0);
        c.base.set_principal_point(2.0, 2.0);
        let input: Vec<f32> = (0..25).map(|i| i as f32).collect();
        let out = c.undistort_buffer(&input, 5, 5, 1.0, 1);
        for i in 0..25 { assert!((out[i]-input[i]).abs() < 1e-4); }
    }
}
