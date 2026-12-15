//! Rust port of upstream Blender file `intern/itasc/Distance.cpp`.
//! Upstream commit: 7d892b4e. computeChi, FK/Jacobian of virtual chain, control-parameter logic.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/Distance.cpp";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 322;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Cache channel modelled as in-object Vec; ConstraintSet base (callback, threshold) as fields";
pub const EPSILON: f64 = 0.000001;
pub const PI: f64 = 3.1415926535897932384626433832795;
pub fn sign(a: f64) -> f64 { if a < 0.0 { -1.0 } else { 1.0 } }
pub fn sqr(a: f64) -> f64 { a * a }
pub fn equal(a: f64, b: f64, eps: f64) -> bool { let t = a - b; eps > t && t > -eps }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector { pub data: [f64; 3] }
impl Vector {
    pub fn new(x: f64, y: f64, z: f64) -> Self { Self { data: [x, y, z] } }
    pub fn zero() -> Self { Self::default() }
    pub fn x(&self) -> f64 { self.data[0] }
    pub fn y(&self) -> f64 { self.data[1] }
    pub fn z(&self) -> f64 { self.data[2] }
    pub fn norm(&self) -> f64 {
        // Overflow-safe scaled norm, as upstream.
        let a = [self.data[0].abs(), self.data[1].abs(), self.data[2].abs()];
        let m = a[0].max(a[1]).max(a[2]);
        if m == 0.0 { return 0.0; }
        m * (sqr(self.data[0] / m) + sqr(self.data[1] / m) + sqr(self.data[2] / m)).sqrt()
    }
    pub fn normalize(&mut self, eps: f64) -> f64 {
        let v = self.norm();
        if v < eps { *self = Vector::new(1.0, 0.0, 0.0); v }
        else { *self = *self / v; v }
    }
    pub fn dot(&self, o: &Vector) -> f64 {
        self.data[0] * o.data[0] + self.data[1] * o.data[1] + self.data[2] * o.data[2]
    }
    pub fn cross(&self, o: &Vector) -> Vector {
        Vector::new(self.data[1] * o.data[2] - self.data[2] * o.data[1],
                    self.data[2] * o.data[0] - self.data[0] * o.data[2],
                    self.data[0] * o.data[1] - self.data[1] * o.data[0])
    }
}
impl std::ops::Add for Vector { type Output = Vector;
    fn add(self, o: Vector) -> Vector { Vector::new(self.data[0]+o.data[0], self.data[1]+o.data[1], self.data[2]+o.data[2]) } }
impl std::ops::Sub for Vector { type Output = Vector;
    fn sub(self, o: Vector) -> Vector { Vector::new(self.data[0]-o.data[0], self.data[1]-o.data[1], self.data[2]-o.data[2]) } }
impl std::ops::Neg for Vector { type Output = Vector;
    fn neg(self) -> Vector { Vector::new(-self.data[0], -self.data[1], -self.data[2]) } }
impl std::ops::Mul<f64> for Vector { type Output = Vector;
    fn mul(self, s: f64) -> Vector { Vector::new(self.data[0]*s, self.data[1]*s, self.data[2]*s) } }
impl std::ops::Div<f64> for Vector { type Output = Vector;
    fn div(self, s: f64) -> Vector { Vector::new(self.data[0]/s, self.data[1]/s, self.data[2]/s) } }

/// Row-major 3x3 rotation matrix (data[row*3+col]), upstream layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotation { pub data: [f64; 9] }
impl Default for Rotation { fn default() -> Self { Self::identity() } }
impl Rotation {
    pub fn identity() -> Self { Self { data: [1.0,0.0,0.0, 0.0,1.0,0.0, 0.0,0.0,1.0] } }
    pub fn new(xx:f64,yx:f64,zx:f64, xy:f64,yy:f64,zy:f64, xz:f64,yz:f64,zz:f64) -> Self {
        Self { data: [xx,yx,zx, xy,yy,zy, xz,yz,zz] } }
    pub fn get(&self, i: usize, j: usize) -> f64 { self.data[i*3+j] }
    pub fn inverse(&self) -> Rotation {
        let d = &self.data;
        Rotation { data: [d[0],d[3],d[6], d[1],d[4],d[7], d[2],d[5],d[8]] } }
    pub fn rot_x(a: f64) -> Rotation { let (s,c)=(a.sin(),a.cos());
        Rotation::new(1.0,0.0,0.0, 0.0,c,-s, 0.0,s,c) }
    pub fn rot_y(a: f64) -> Rotation { let (s,c)=(a.sin(),a.cos());
        Rotation::new(c,0.0,s, 0.0,1.0,0.0, -s,0.0,c) }
    pub fn rot_z(a: f64) -> Rotation { let (s,c)=(a.sin(),a.cos());
        Rotation::new(c,-s,0.0, s,c,0.0, 0.0,0.0,1.0) }
    pub fn rpy(roll: f64, pitch: f64, yaw: f64) -> Rotation {
        let (sa,ca)=(yaw.sin(),yaw.cos()); let (sb,cb)=(pitch.sin(),pitch.cos());
        let (sc,cc)=(roll.sin(),roll.cos());
        Rotation::new(ca*cb, ca*sb*sc-sa*cc, ca*sb*cc+sa*sc,
                      sa*cb, sa*sb*sc+ca*cc, sa*sb*cc-ca*sc,
                      -sb,   cb*sc,          cb*cc) }
    pub fn get_rpy(&self) -> (f64,f64,f64) {
        let d=&self.data;
        if d[6].abs() > 1.0 - EPSILON {
            (-sign(d[6]) * d[1].atan2(d[4]), -sign(d[6]) * PI / 2.0, 0.0)
        } else {
            (d[7].atan2(d[8]), (-d[6]).atan2((sqr(d[0])+sqr(d[3])).sqrt()), d[3].atan2(d[0]))
        } }
    pub fn euler_zyx(alfa: f64, beta: f64, gamma: f64) -> Rotation { Self::rpy(gamma, beta, alfa) }
    pub fn get_euler_zyx(&self) -> (f64,f64,f64) { let (g,b,a)=self.get_rpy(); (a,b,g) }
    pub fn apply(&self, v: &Vector) -> Vector {
        let d=&self.data;
        Vector::new(d[0]*v.data[0]+d[1]*v.data[1]+d[2]*v.data[2],
                    d[3]*v.data[0]+d[4]*v.data[1]+d[5]*v.data[2],
                    d[6]*v.data[0]+d[7]*v.data[1]+d[8]*v.data[2]) }
    pub fn apply_twist(&self, t: &Twist) -> Twist {
        Twist { vel: self.apply(&t.vel), rot: self.apply(&t.rot) } }
    pub fn inverse_twist(&self, t: &Twist) -> Twist { self.inverse().apply_twist(t) }
    pub fn get_rot(&self) -> Vector {
        let d=&self.data;
        let mut axis = Vector::new(d[7]-d[5], d[2]-d[6], d[3]-d[1]) / 2.0;
        let sa = axis.norm();
        let ca = (d[0]+d[4]+d[8]-1.0)/2.0;
        let alfa;
        if sa > EPSILON { alfa = sa.atan2(ca)/sa; }
        else if ca < 0.0 {
            alfa = PI;
            axis = if d[0] > 0.0 { Vector::new(1.0,0.0,0.0) }
                   else if d[4] > 0.0 { Vector::new(0.0,1.0,0.0) }
                   else { Vector::new(0.0,0.0,1.0) };
        } else { alfa = 0.0; }
        axis * alfa }
}
impl std::ops::Mul for Rotation { type Output = Rotation;
    fn mul(self, o: Rotation) -> Rotation {
        let mut r=[0.0;9];
        for i in 0..3 { for j in 0..3 {
            r[i*3+j]=self.data[i*3]*o.data[j]+self.data[i*3+1]*o.data[3+j]+self.data[i*3+2]*o.data[6+j];
        } }
        Rotation{data:r} } }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Twist { pub vel: Vector, pub rot: Vector }
impl Twist {
    pub fn zero() -> Self { Self::default() }
    pub fn get(&self, i: usize) -> f64 { if i<3 { self.vel.data[i] } else { self.rot.data[i-3] } }
    pub fn set(&mut self, i: usize, v: f64) {
        if i<3 { self.vel.data[i]=v; } else { self.rot.data[i-3]=v; } }
    /// Re-express at a point displaced by `base_ab` from the current origin:
    /// vel += rot x base_ab.
    pub fn ref_point(&self, base_ab: &Vector) -> Twist {
        Twist { vel: self.vel + self.rot.cross(base_ab), rot: self.rot } }
}
impl std::ops::Add for Twist { type Output=Twist;
    fn add(self,o:Twist)->Twist{ Twist{vel:self.vel+o.vel, rot:self.rot+o.rot} } }
impl std::ops::Sub for Twist { type Output=Twist;
    fn sub(self,o:Twist)->Twist{ Twist{vel:self.vel-o.vel, rot:self.rot-o.rot} } }
impl std::ops::Mul<f64> for Twist { type Output=Twist;
    fn mul(self,s:f64)->Twist{ Twist{vel:self.vel*s, rot:self.rot*s} } }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame { pub p: Vector, pub m: Rotation }
impl Default for Frame { fn default() -> Self { Self::identity() } }
impl Frame {
    pub fn identity() -> Self { Self { p: Vector::zero(), m: Rotation::identity() } }
    pub fn new(m: Rotation, p: Vector) -> Self { Self { p, m } }
    pub fn inverse(&self) -> Frame {
        let mi = self.m.inverse();
        Frame { p: -(mi.apply(&self.p)), m: mi } }
    pub fn apply_point(&self, v: &Vector) -> Vector { self.m.apply(v) + self.p }
    pub fn inverse_point(&self, v: &Vector) -> Vector { self.m.inverse().apply(&(*v - self.p)) }
    /// Frame * Twist: rotate both parts and shift the reference point.
    pub fn apply_twist(&self, t: &Twist) -> Twist {
        let r = self.m.apply_twist(t);
        Twist { vel: r.vel + self.p.cross(&r.rot), rot: r.rot } }
    pub fn inverse_twist(&self, t: &Twist) -> Twist {
        let shifted = Twist { vel: t.vel - self.p.cross(&t.rot), rot: t.rot };
        self.m.inverse().apply_twist(&shifted) }
    pub fn integrate(&mut self, t_this: &Twist, sample_frequency: f64) {
        // Upstream: small rotation -> p += M*(vel/freq); else compose with
        // Frame(Rot(rot, |rot|/freq), vel/freq) on the right.
        let n = t_this.rot.norm() / sample_frequency;
        if n < EPSILON {
            self.p = self.p + self.m.apply(&(t_this.vel / sample_frequency));
        } else {
            let step = Frame::new(Rotation::rot_axis_angle(&t_this.rot, n),
                                  t_this.vel / sample_frequency);
            *self = *self * step;
        }
    }
}
impl Rotation {
    pub fn rot_axis_angle(axis: &Vector, angle: f64) -> Rotation {
        let mut a = *axis; a.normalize(EPSILON);
        let (s,c) = (angle.sin(), angle.cos()); let v = 1.0 - c;
        let (x,y,z) = (a.data[0], a.data[1], a.data[2]);
        Rotation::new(c+v*x*x, -z*s+v*x*y, y*s+v*x*z,
                      z*s+v*y*x, c+v*y*y, -x*s+v*y*z,
                      -y*s+v*z*x, x*s+v*z*y, c+v*z*z) }
}
impl std::ops::Mul for Frame { type Output=Frame;
    fn mul(self,o:Frame)->Frame{ Frame{ p: self.m.apply(&o.p)+self.p, m: self.m*o.m } } }

pub fn diff_rotation(a: &Rotation, b: &Rotation, dt: f64) -> Vector {
    // Ra * log(Ra^-1 Rb) / dt, expressed in the common base.
    a.apply(&((a.inverse() * *b).get_rot())) / dt
}
pub fn diff_frame(a: &Frame, b: &Frame, dt: f64) -> Twist {
    Twist { vel: (b.p - a.p) / dt, rot: diff_rotation(&a.m, &b.m, dt) }
}
pub fn equal_frame(a: &Frame, b: &Frame, eps: f64) -> bool {
    (0..3).all(|i| equal(a.p.data[i], b.p.data[i], eps))
        && (0..9).all(|i| equal(a.m.data[i], b.m.data[i], eps))
}

/// Stand-in for iTaSC::Timestamp (Cache.hpp, outside this batch).
#[derive(Clone, Copy, Debug, Default)]
pub struct Timestamp {
    pub real_timestamp: f64,
    pub real_timestep: f64,
    pub cache_timestamp: u32,
    pub substep: bool,
    pub reiterate: bool,
    pub interpolate: bool,
    pub cache: bool,
}

/// Dense row-major matrix stand-in for Eigen::MatrixXd.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Matrix { pub rows: usize, pub cols: usize, pub data: Vec<f64> }
impl Matrix {
    pub fn zero(rows: usize, cols: usize) -> Self {
        Self { rows, cols, data: vec![0.0; rows*cols] } }
    pub fn identity(n: usize) -> Self {
        let mut m = Self::zero(n, n);
        for i in 0..n { m.set(i, i, 1.0); }
        m }
    pub fn get(&self, i: usize, j: usize) -> f64 { self.data[i*self.cols+j] }
    pub fn set(&mut self, i: usize, j: usize, v: f64) { self.data[i*self.cols+j] = v; }
    pub fn mul(&self, o: &Matrix) -> Matrix {
        assert_eq!(self.cols, o.rows);
        let mut r = Matrix::zero(self.rows, o.cols);
        for i in 0..self.rows { for k in 0..self.cols {
            let a = self.get(i, k);
            if a != 0.0 { for j in 0..o.cols {
                let v = r.get(i, j) + a * o.get(k, j); r.set(i, j, v);
            } }
        } }
        r }
    pub fn mul_vec(&self, v: &[f64]) -> Vec<f64> {
        assert_eq!(self.cols, v.len());
        (0..self.rows).map(|i| (0..self.cols).map(|j| self.get(i,j)*v[j]).sum()).collect() }
    pub fn transpose(&self) -> Matrix {
        let mut r = Matrix::zero(self.cols, self.rows);
        for i in 0..self.rows { for j in 0..self.cols { r.set(j, i, self.get(i, j)); } }
        r }
    pub fn col_dot(&self, j: usize, v: &[f64]) -> f64 {
        (0..self.rows).map(|i| self.get(i, j) * v[i]).sum() }
    pub fn col_max_abs(&self, j: usize) -> f64 {
        (0..self.rows).map(|i| self.get(i, j).abs()).fold(0.0, f64::max) }
    pub fn add_col_scaled(&self, j: usize, s: f64, out: &mut [f64]) {
        for i in 0..self.rows { out[i] += self.get(i, j) * s; } }
}
/// SVD via one-sided Jacobi rotations: returns (U, S descending, V) with
/// A = U * diag(S) * V^T. Stand-in for the Householder/Givens original;
/// singular values and the damped-least-squares result agree.
pub fn svd(a: &Matrix) -> (Matrix, Vec<f64>, Matrix) {
    let (m, n) = (a.rows, a.cols);
    let mut u = a.clone();
    let mut v = Matrix::identity(n);
    for _sweep in 0..100 {
        let mut off = 0.0;
        for p in 0..n { for q in (p+1)..n {
            let app: f64 = (0..m).map(|i| u.get(i,p)*u.get(i,p)).sum();
            let aqq: f64 = (0..m).map(|i| u.get(i,q)*u.get(i,q)).sum();
            let apq: f64 = (0..m).map(|i| u.get(i,p)*u.get(i,q)).sum();
            off += apq * apq;
            if apq.abs() <= 1e-15 * (app*aqq).sqrt().max(1e-300) { continue; }
            let tau = (aqq - app) / (2.0 * apq);
            let t = tau.signum() / (tau.abs() + (1.0 + tau*tau).sqrt());
            let c = 1.0 / (1.0 + t*t).sqrt();
            let s = c * t;
            for i in 0..m {
                let (up, uq) = (u.get(i,p), u.get(i,q));
                u.set(i, p, c*up - s*uq);
                u.set(i, q, s*up + c*uq);
            }
            for i in 0..n {
                let (vp, vq) = (v.get(i,p), v.get(i,q));
                v.set(i, p, c*vp - s*vq);
                v.set(i, q, s*vp + c*vq);
            }
        } }
        if off < 1e-30 { break; }
    }
    let mut svals: Vec<f64> = (0..n).map(|j| {
        (0..m).map(|i| u.get(i,j)*u.get(i,j)).sum::<f64>().sqrt() }).collect();
    for j in 0..n {
        if svals[j] > 0.0 { for i in 0..m { let x = u.get(i,j)/svals[j]; u.set(i,j,x); } }
    }
    // Sort descending, swapping U/V columns with the values.
    for i in 0..n {
        let mut best = i;
        for j in (i+1)..n { if svals[j] > svals[best] { best = j; } }
        if best != i {
            svals.swap(i, best);
            for r in 0..m { let (x,y)=(u.get(r,i),u.get(r,best)); u.set(r,i,y); u.set(r,best,x); }
            for r in 0..n { let (x,y)=(v.get(r,i),v.get(r,best)); v.set(r,i,y); v.set(r,best,x); }
        }
    }
    (u, svals, v)
}

pub const ID_DISTANCE: i32 = 1;
pub const ACT_VALUE: i32 = 1;
pub const ACT_VELOCITY: i32 = 2;
pub const ACT_TOLERANCE: i32 = 4;
pub const ACT_FEEDBACK: i32 = 8;
pub const ACT_ALPHA: i32 = 16;
/// 5 doubles (K, tolerance, yd, yddot, alpha) + 6 chi coordinates.
pub const DISTANCE_CACHE_SIZE: usize = 11;

#[derive(Clone, Debug, Default)]
pub struct ConstraintSingleValue {
    pub id: i32, pub action: i32,
    pub y: f64, pub ydot: f64, pub yd: f64, pub yddot: f64,
}
#[derive(Clone, Debug, Default)]
pub struct ConstraintValues {
    pub id: i32, pub action: i32, pub number: usize,
    pub alpha: f64, pub feedback: f64, pub tolerance: f64,
    pub values: Vec<ConstraintSingleValue>,
}

#[derive(Clone, Debug)]
pub struct Distance {
    pub chi: [f64; 6], pub jf: Matrix, pub cf: Matrix,
    pub internal_pose: Frame, pub external_pose: Frame,
    pub alpha: f64, pub yddot: f64, pub yd: f64,
    pub next_yd: f64, pub next_yddot: f64,
    pub k: f64, pub tolerance: f64, pub max_error: f64,
    pub wy: f64, pub ydot: f64, pub threshold: f64,
    pub has_cache: bool, pub dist_cache_ts: u32,
    pub cache: Vec<(u32, [f64; DISTANCE_CACHE_SIZE])>,
    pub data: ConstraintSingleValue, pub values: ConstraintValues,
}
impl Distance {
    pub fn new(arm_length: f64, _accuracy: f64, _maximum_iterations: u32) -> Self {
        let mut cf = Matrix::zero(1, 6); cf.set(0, 2, 1.0);
        let mut d = Self {
            chi: [0.0; 6], jf: Matrix::zero(6, 6), cf,
            internal_pose: Frame::identity(), external_pose: Frame::identity(),
            alpha: 1.0, yddot: 0.0, yd: EPSILON, next_yd: EPSILON,
            next_yddot: 0.0, k: 20.0, tolerance: 0.05,
            max_error: arm_length / 2.0, wy: 1.0, ydot: 0.0,
            threshold: _accuracy, has_cache: false, dist_cache_ts: 0,
            cache: Vec::new(),
            data: ConstraintSingleValue { id: ID_DISTANCE, ..Default::default() },
            values: ConstraintValues { id: ID_DISTANCE, number: 1, alpha: 1.0,
                feedback: 20.0, tolerance: 0.05, ..Default::default() },
        };
        d.wy = d.alpha;
        d
    }
    /// Solve chi so the virtual chain FK matches `pose`: first two joints
    /// aim +Y at pose.p, chi[2] is the distance, last three are the
    /// residual EulerZYX orientation.
    pub fn compute_chi(&mut self, pose: &Frame) -> bool {
        let dist = pose.p.norm();
        let mut basis = Rotation::identity();
        if dist < EPSILON {
            self.chi[0] = 0.0; self.chi[1] = 0.0;
        } else {
            let axis = pose.p / dist;
            let (alpha, gamma);
            if axis.data[2].abs() > 1.0 - EPSILON {
                alpha = 0.0;
                gamma = sign(axis.data[2]) * PI / 2.0;
            } else {
                alpha = -axis.data[0].atan2(axis.data[1]);
                gamma = axis.data[2].atan2(
                    (sqr(axis.data[0]) + sqr(axis.data[1])).sqrt());
            }
            basis = Rotation::euler_zyx(alpha, 0.0, gamma);
            self.chi[0] = alpha; self.chi[1] = gamma;
        }
        self.chi[2] = dist;
        basis = basis.inverse() * pose.m;
        let (a, b, g) = basis.get_euler_zyx();
        self.chi[3] = a; self.chi[4] = b; self.chi[5] = g;
        true
    }
    /// FK of RotZ,RotX,TransY,RotZ,RotY,RotX chain at chi.
    pub fn fk(chi: &[f64; 6]) -> Frame {
        let mut t = Frame::identity();
        t = t * Frame::new(Rotation::rot_z(chi[0]), Vector::zero());
        t = t * Frame::new(Rotation::rot_x(chi[1]), Vector::zero());
        t = t * Frame::new(Rotation::identity(), Vector::new(0.0, chi[2], 0.0));
        t = t * Frame::new(Rotation::rot_z(chi[3]), Vector::zero());
        t = t * Frame::new(Rotation::rot_y(chi[4]), Vector::zero());
        t = t * Frame::new(Rotation::rot_x(chi[5]), Vector::zero());
        t
    }
    pub fn initialise(&mut self, init_pose: Frame) -> bool {
        self.external_pose = init_pose;
        self.compute_chi(&init_pose);
        self.update_jacobian();
        true
    }
    pub fn close_loop(&mut self) -> bool {
        let rel = self.internal_pose.inverse() * self.external_pose;
        if !equal_frame(&rel, &Frame::identity(), self.threshold) {
            let ext = self.external_pose;
            self.compute_chi(&ext);
            self.update_jacobian();
        }
        true
    }
    pub fn init_cache(&mut self, has_cache: bool) {
        self.has_cache = has_cache;
        if has_cache { self.push_dist(0); }
    }
    pub fn push_dist(&mut self, timestamp: u32) {
        if self.has_cache {
            let mut item = [0.0; DISTANCE_CACHE_SIZE];
            item[0] = self.k; item[1] = self.tolerance;
            item[2] = self.yd; item[3] = self.yddot; item[4] = self.alpha;
            item[5..].copy_from_slice(&self.chi);
            self.cache.push((timestamp, item));
            self.dist_cache_ts = timestamp;
        } }
    pub fn pop_dist(&mut self, timestamp: u32) -> bool {
        if self.has_cache {
            let found = self.cache.iter().rev()
                .find(|(t, _)| *t <= timestamp).cloned();
            match found {
                Some((ts, item)) => {
                    if ts != self.dist_cache_ts {
                        self.k = item[0]; self.values.feedback = item[0];
                        self.tolerance = item[1]; self.values.tolerance = item[1];
                        self.yd = item[2]; self.yddot = item[3];
                        self.alpha = item[4]; self.values.alpha = item[4];
                        self.chi.copy_from_slice(&item[5..]);
                        self.dist_cache_ts = ts;
                        self.wy = self.alpha;
                        self.update_jacobian();
                    }
                    true }
                None => false,
            }
        } else { true }
    }
    pub fn push_cache(&mut self, ts: &Timestamp) {
        if !ts.substep && ts.cache { self.push_dist(ts.cache_timestamp); } }
    pub fn update_kinematics(&mut self, ts: &Timestamp) {
        if ts.interpolate {
            if ts.substep {
                self.yd += self.yddot * ts.real_timestep;
                if self.yd < EPSILON { self.yd = EPSILON; }
            } else {
                self.yd = self.next_yd;
                self.yddot = self.next_yddot;
            }
        }
        self.push_cache(ts);
    }
    pub fn update_jacobian(&mut self) {
        self.internal_pose = Self::fk(&self.chi);
        // Geometric Jacobian by backward recursion over the 6 joints,
        // then changeRefPoint by -p (express at the chain origin).
        let axes: [(bool, Vector); 6] = [
            (true, Vector::new(0.0,0.0,1.0)), (true, Vector::new(1.0,0.0,0.0)),
            (false, Vector::new(0.0,1.0,0.0)), (true, Vector::new(0.0,0.0,1.0)),
            (true, Vector::new(0.0,1.0,0.0)), (true, Vector::new(1.0,0.0,0.0)),
        ];
        // Partial frames before each joint.
        let mut frames = [Frame::identity(); 7];
        for i in 0..6 {
            let step = match i {
                0 => Frame::new(Rotation::rot_z(self.chi[0]), Vector::zero()),
                1 => Frame::new(Rotation::rot_x(self.chi[1]), Vector::zero()),
                2 => Frame::new(Rotation::identity(), Vector::new(0.0,self.chi[2],0.0)),
                3 => Frame::new(Rotation::rot_z(self.chi[3]), Vector::zero()),
                4 => Frame::new(Rotation::rot_y(self.chi[4]), Vector::zero()),
                _ => Frame::new(Rotation::rot_x(self.chi[5]), Vector::zero()),
            };
            frames[i+1] = frames[i] * step;
        }
        let tip = frames[6].p;
        for i in 0..6 {
            let (rot_joint, axis) = axes[i];
            let axis_w = frames[i].m.apply(&axis);
            let tw = if rot_joint {
                Twist { vel: axis_w.cross(&(tip - frames[i].p)), rot: axis_w }
            } else {
                Twist { vel: axis_w, rot: Vector::zero() }
            };
            let tw = tw.ref_point(&(-tip));
            for r in 0..6 { self.jf.set(r, i, tw.get(r)); }
        }
    }
    pub fn set_control_parameters(&mut self, values: &mut [ConstraintValues],
                                  timestep: f64) -> bool {
        let mut action = 0;
        for vals in values.iter_mut() {
            if vals.id != ID_DISTANCE { continue; }
            if (vals.action & ACT_ALPHA) != 0 && vals.alpha >= 0.0 {
                self.alpha = vals.alpha; action |= ACT_ALPHA; }
            if (vals.action & ACT_TOLERANCE) != 0 && vals.tolerance > EPSILON {
                self.tolerance = vals.tolerance; action |= ACT_TOLERANCE; }
            if (vals.action & ACT_FEEDBACK) != 0 && vals.feedback > EPSILON {
                self.k = vals.feedback; action |= ACT_FEEDBACK; }
            for data in vals.values.iter_mut() {
                if data.id != ID_DISTANCE { continue; }
                match data.action & (ACT_VALUE | ACT_VELOCITY) {
                    0 => {}
                    ACT_VELOCITY => {
                        data.yd = self.yd + data.yddot * timestep;
                        if data.yd < EPSILON { data.yd = EPSILON; }
                        self.next_yd = data.yd;
                        self.next_yddot = data.yddot;
                        if timestep > 0.0 {
                            self.yddot = (data.yd - self.yd) / timestep;
                        } else {
                            self.yddot = self.next_yddot;
                            self.yd = self.next_yd;
                        }
                    }
                    ACT_VALUE => {
                        if data.yd < EPSILON { data.yd = EPSILON; }
                        self.next_yd = data.yd;
                        self.next_yddot = 0.0;
                        if timestep > 0.0 {
                            self.yddot = (data.yd - self.yd) / timestep;
                        } else {
                            self.yddot = self.next_yddot;
                            self.yd = self.next_yd;
                        }
                    }
                    _ => { // value and velocity together
                        if data.yd < EPSILON { data.yd = EPSILON; }
                        self.yd = data.yd - data.yddot * timestep;
                        if self.yd < EPSILON { self.yd = EPSILON; }
                        self.next_yd = data.yd;
                        self.next_yddot = data.yddot;
                        if timestep > 0.0 {
                            self.yddot = (data.yd - self.yd) / timestep;
                        } else {
                            self.yd = self.next_yd;
                            self.yddot = self.next_yddot;
                        }
                    }
                }
            }
        }
        if (action & (ACT_TOLERANCE | ACT_FEEDBACK | ACT_ALPHA)) != 0 {
            self.wy = self.alpha;
        }
        true
    }
    pub fn get_control_parameters(&mut self) -> ConstraintValues {
        self.data.y = self.chi[2];
        self.data.ydot = self.ydot;
        self.data.yd = self.yd;
        self.data.yddot = self.yddot;
        self.data.action = 0;
        self.values.action = 0;
        self.values.values = vec![self.data.clone()];
        self.values.clone()
    }
    pub fn update_control_output(&mut self, ts: &Timestamp) {
        let mut cache_avail = true;
        if !ts.substep && !ts.reiterate {
            cache_avail = self.pop_dist(ts.cache_timestamp);
        }
        if !cache_avail || !ts.interpolate {
            self.yd = self.next_yd;
            self.yddot = self.next_yddot;
        }
        let mut error = self.yd - self.chi[2];
        if error.abs() > self.max_error {
            error = sign(error) * self.max_error;
        }
        self.ydot = self.yddot + self.k * error;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn chi_roundtrip() {
        let pose = Frame::new(Rotation::rpy(0.2, -0.1, 0.3),
                              Vector::new(0.4, 0.5, 0.6));
        let mut d = Distance::new(1.0, 1e-6, 100);
        d.initialise(pose);
        assert!((d.chi[2] - pose.p.norm()).abs() < 1e-12);
        assert!(equal_frame(&Distance::fk(&d.chi), &pose, 1e-9));
    }
    #[test] fn defaults() {
        let d = Distance::new(2.0, 1e-6, 100);
        assert_eq!(d.alpha, 1.0); assert_eq!(d.tolerance, 0.05);
        assert_eq!(d.k, 20.0); assert_eq!(d.max_error, 1.0);
        assert_eq!(d.cf.get(0, 2), 1.0);
    }
}
