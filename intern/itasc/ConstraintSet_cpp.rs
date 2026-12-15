//! Rust port of upstream Blender file `intern/itasc/ConstraintSet.cpp`.
//! Upstream commit: 7d892b4e. Constraint-set solver core: reset, model update, loop closing via SVD, single-parameter packing.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/ConstraintSet.cpp";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 174;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: virtual updateJacobian/setControlParameters as caller hooks; Eigen SVD via Jacobi stand-in";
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]

/// Cache timestamp in milliseconds (upstream `CacheTS`).
pub type CacheTs = u32;

/// Time bookkeeping passed through the solver (Cache.hpp upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Timestamp {
    pub real_timestamp: f64,
    pub real_timestep: f64,
    pub cache_timestamp: CacheTs,
    pub numstep: u8,
    pub substep: bool,
    pub reiterate: bool,
    pub cache: bool,
    pub update: bool,
    pub interpolate: bool,
}

/// Constraint action flags (ConstraintSet.hpp upstream).
pub const ACT_NONE: u32 = 0;
pub const ACT_VALUE: u32 = 1;
pub const ACT_VELOCITY: u32 = 2;
pub const ACT_TOLERANCE: u32 = 4;
pub const ACT_FEEDBACK: u32 = 8;
pub const ACT_ALPHA: u32 = 16;

/// One scalar constraint channel: actual `y`/`ydot`, desired
/// `yd`/`yddot`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ConstraintSingleValue {
    pub id: u32,
    pub action: u32,
    pub y: f64,
    pub ydot: f64,
    pub yd: f64,
    pub yddot: f64,
}

/// A group of constraint values with shared alpha/tolerance/feedback.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConstraintValues {
    pub id: u32,
    pub number: u16,
    pub action: u16,
    pub alpha: f64,
    pub tolerance: f64,
    pub feedback: f64,
    pub values: Vec<ConstraintSingleValue>,
}

/// Largest feature-coordinate change in one timestep.
pub const MAX_DELTA_CHI: f64 = 0.52;
/// Loop-closing iterations attempted per `model_update`.
pub const MODEL_UPDATE_MAX_ITER: usize = 5;

/// Constraint set: `nc` outputs from 6 feature coordinates `chi`.
/// The virtual `updateJacobian` of upstream is a caller-supplied hook
/// (`&mut dyn FnMut(&mut ConstraintSet)`) that recomputes `jf` and
/// `internal_pose` from `chi`; everything else is the upstream math.
#[derive(Clone, Debug)]
pub struct ConstraintSet {
    pub nc: usize,
    pub max_delta_chi: f64,
    pub cf: Matrix,
    pub wy: Vec<f64>,
    pub y: Vec<f64>,
    pub ydot: Vec<f64>,
    pub chi: [f64; 6],
    pub chidot: [f64; 6],
    pub s: [f64; 6],
    pub temp: [f64; 6],
    pub tdelta: [f64; 6],
    pub jf: Matrix,
    pub u: Matrix,
    pub v: Matrix,
    pub b: Matrix,
    pub jf_inv: Matrix,
    pub internal_pose: Frame,
    pub external_pose: Frame,
    pub toggle: bool,
    pub substep_flag: bool,
    pub threshold: f64,
    pub max_iter: usize,
}
impl Default for ConstraintSet {
    fn default() -> Self { Self::empty() }
}
impl ConstraintSet {
    /// Sized constructor: identity `Jf`/`U`/`V`, zero `Cf`/`B`/`Jf_inv`,
    /// unit weights, identity poses.
    pub fn new(nc: usize, accuracy: f64, maximum_iterations: usize) -> Self {
        Self { nc, max_delta_chi: MAX_DELTA_CHI,
               cf: Matrix::zero(nc, 6), wy: vec![1.0; nc],
               y: vec![0.0; nc], ydot: vec![0.0; nc],
               chi: [0.0; 6], chidot: [0.0; 6], s: [0.0; 6],
               temp: [0.0; 6], tdelta: [0.0; 6],
               jf: Matrix::identity(6), u: Matrix::identity(6),
               v: Matrix::identity(6), b: Matrix::zero(6, 6),
               jf_inv: Matrix::zero(6, 6),
               internal_pose: Frame::identity(),
               external_pose: Frame::identity(),
               toggle: false, substep_flag: false,
               threshold: accuracy, max_iter: maximum_iterations }
    }
    /// Default constructor: no constraints allocated yet.
    pub fn empty() -> Self {
        Self { nc: 0, max_delta_chi: MAX_DELTA_CHI,
               cf: Matrix::default(), wy: Vec::new(), y: Vec::new(),
               ydot: Vec::new(), chi: [0.0; 6], chidot: [0.0; 6],
               s: [0.0; 6], temp: [0.0; 6], tdelta: [0.0; 6],
               jf: Matrix::default(), u: Matrix::default(),
               v: Matrix::default(), b: Matrix::default(),
               jf_inv: Matrix::default(),
               internal_pose: Frame::identity(),
               external_pose: Frame::identity(),
               toggle: false, substep_flag: false,
               threshold: 0.0, max_iter: 0 }
    }
    /// Re-size and zero all solver state for a new constraint count.
    pub fn reset(&mut self, nc: usize, accuracy: f64,
                 maximum_iterations: usize) {
        self.nc = nc;
        self.jf = Matrix::identity(6);
        self.cf = Matrix::zero(nc, 6);
        self.u = Matrix::identity(6);
        self.v = Matrix::identity(6);
        self.b = Matrix::zero(6, 6);
        self.jf_inv = Matrix::zero(6, 6);
        self.wy = vec![1.0; nc];
        self.chi = [0.0; 6];
        self.chidot = [0.0; 6];
        self.y = vec![0.0; nc];
        self.ydot = vec![0.0; nc];
        self.s = [0.0; 6];
        self.temp = [0.0; 6];
        self.tdelta = [0.0; 6];
        self.threshold = accuracy;
        self.max_iter = maximum_iterations;
    }
    /// Advance `chi` by `chidot * dt`, adopt the external pose, refresh
    /// the Jacobian, then close the loop (at most 5 iterations).
    pub fn model_update(&mut self, external_pose: Frame,
                        timestamp: &Timestamp,
                        update_jacobian: &mut dyn FnMut(&mut ConstraintSet)) {
        for i in 0..6 {
            self.chi[i] += self.chidot[i] * timestamp.real_timestep;
        }
        self.external_pose = external_pose;
        update_jacobian(self);
        let mut iter = 0;
        while iter < MODEL_UPDATE_MAX_ITER && !self.close_loop(update_jacobian) {
            iter += 1;
        }
    }
    /// Cap `timestep` so no feature coordinate moves past 0.52.
    pub fn get_max_timestep(&self, timestep: &mut f64) -> f64 {
        let max_chidot = self.chidot.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
        if *timestep * max_chidot > self.max_delta_chi {
            *timestep = self.max_delta_chi / max_chidot;
        }
        *timestep
    }
    /// Adopt `init_pose` externally and close the loop within
    /// `max_iter` iterations; true when it converged in time.
    pub fn initialise(&mut self, init_pose: Frame,
                      update_jacobian: &mut dyn FnMut(&mut ConstraintSet)) -> bool {
        self.external_pose = init_pose;
        update_jacobian(self);
        let mut iter = 0;
        while iter < self.max_iter && !self.close_loop(update_jacobian) {
            iter += 1;
        }
        iter < self.max_iter
    }
    /// Single-parameter convenience wrapper: pack one value/group field
    /// according to `action` and forward to the concrete
    /// `set_control_parameters` hook. `ACT_NONE` is a no-op success.
    pub fn set_control_parameter(
        &mut self, id: i32, action: u32, data: f64, timestep: f64,
        set_parameters: &mut dyn FnMut(&mut [ConstraintValues], f64) -> bool,
    ) -> bool {
        let mut value = ConstraintSingleValue {
            id: id as u32, action, ..Default::default() };
        let mut values = ConstraintValues {
            id: id as u32, number: 0, action: action as u16,
            ..Default::default() };
        match action {
            ACT_NONE => return true,
            ACT_VALUE => { value.yd = data; values.number = 1; }
            ACT_VELOCITY => { value.yddot = data; values.number = 1; }
            ACT_TOLERANCE => values.tolerance = data,
            ACT_FEEDBACK => values.feedback = data,
            ACT_ALPHA => values.alpha = data,
            _ => debug_assert_eq!(action, ACT_NONE),
        }
        values.values = vec![value];
        set_parameters(&mut [values], timestep)
    }
    /// One Newton step toward the external pose: SVD of `Jf`, rows of
    /// `B` are `U` columns scaled by `1/S` (zeroed below threshold),
    /// `Jf_inv = V * B`, `chi += Jf_inv * tdelta` where `tdelta` is
    /// the internal-to-external twist re-referenced to the base frame.
    /// True when internal and external poses match within threshold.
    pub fn close_loop(&mut self,
                      update_jacobian: &mut dyn FnMut(&mut ConstraintSet)) -> bool {
        let (u, svals, v) = svd(&self.jf);
        self.u = u;
        self.v = v;
        for i in 0..6 { self.s[i] = svals[i]; }
        let twist_delta = diff_frame(&self.internal_pose, &self.external_pose, 1.0)
            .ref_point(&(-self.internal_pose.p));
        for i in 0..6 { self.tdelta[i] = twist_delta.get(i); }
        for i in 0..6 {
            for j in 0..6 {
                let val = if self.s[i] < self.threshold {
                    0.0
                } else {
                    self.u.get(j, i) / self.s[i]
                };
                self.b.set(i, j, val);
            }
        }
        self.jf_inv = self.v.mul(&self.b);
        let step = self.jf_inv.mul_vec(&self.tdelta);
        for i in 0..6 { self.chi[i] += step[i]; }
        update_jacobian(self);
        let rel = self.internal_pose.inverse() * self.external_pose;
        equal_frame(&rel, &Frame::identity(), self.threshold)
    }
    pub fn get_control_output(&self) -> &[f64] { &self.ydot }
    pub fn get_jf(&self) -> &Matrix { &self.jf }
    pub fn get_pose(&self) -> &Frame { &self.internal_pose }
    pub fn get_cf(&self) -> &Matrix { &self.cf }
    pub fn get_wy(&self) -> &[f64] { &self.wy }
    pub fn set_wy(&mut self, wy_in: Vec<f64>) { self.wy = wy_in; }
    pub fn set_joint_velocity(&mut self, chidot_in: [f64; 6]) {
        self.chidot = chidot_in;
    }
    pub fn get_nr_of_constraints(&self) -> usize { self.nc }
    pub fn set_substep(&mut self, substep: bool) { self.substep_flag = substep; }
    pub fn substep(&self) -> bool { self.substep_flag }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sized_constructor_and_reset() {
        let mut cs = ConstraintSet::new(3, 1e-6, 100);
        assert_eq!(cs.cf, Matrix::zero(3, 6));
        assert_eq!(cs.wy, vec![1.0; 3]);
        assert_eq!(cs.jf, Matrix::identity(6));
        assert_eq!(cs.max_delta_chi, 0.52);
        cs.chi[0] = 9.0;
        cs.reset(1, 1e-4, 10);
        assert_eq!(cs.chi, [0.0; 6]);
        assert_eq!(cs.threshold, 1e-4);
        assert_eq!(cs.max_iter, 10);
    }
    #[test]
    fn max_timestep_cap() {
        let mut cs = ConstraintSet::new(0, 1e-6, 10);
        cs.chidot = [0.0, 0.0, 0.0, 2.6, 0.0, 0.0];
        let mut dt = 1.0;
        assert!((cs.get_max_timestep(&mut dt) - 0.2).abs() < 1e-12);
    }
    #[test]
    fn set_control_parameter_packing() {
        let mut cs = ConstraintSet::empty();
        let seen = std::cell::RefCell::new(Vec::new());
        let mut hook = |vals: &mut [ConstraintValues], _dt: f64| {
            seen.borrow_mut().push(vals[0].clone());
            true
        };
        assert!(cs.set_control_parameter(4, ACT_VALUE, 2.5, 0.0, &mut hook));
        assert!(cs.set_control_parameter(4, ACT_ALPHA, 0.5, 0.0, &mut hook));
        assert!(cs.set_control_parameter(4, ACT_NONE, 0.0, 0.0, &mut hook));
        let seen = seen.borrow();
        assert_eq!(seen.len(), 2);
        assert_eq!(seen[0].number, 1);
        assert_eq!(seen[0].values[0].yd, 2.5);
        assert_eq!(seen[1].number, 0);
        assert_eq!(seen[1].alpha, 0.5);
    }
    #[test]
    fn close_loop_identity_step() {
        let mut cs = ConstraintSet::new(6, 1e-6, 100);
        cs.external_pose = Frame::new(Rotation::identity(), Vector::new(1.0, 0.0, 0.0));
        let mut hook = |_cs: &mut ConstraintSet| {};
        assert!(!cs.close_loop(&mut hook));
        assert!((cs.chi[0] - 1.0).abs() < 1e-9);
        // Matching poses close immediately with no chi change.
        cs.external_pose = cs.internal_pose;
        let before = cs.chi;
        assert!(cs.close_loop(&mut hook));
        assert_eq!(cs.chi, before);
    }
    #[test]
    fn initialise_converges_via_hook() {
        let mut cs = ConstraintSet::new(6, 1e-6, 100);
        let target = Frame::new(Rotation::identity(), Vector::new(0.0, 2.0, 0.0));
        // Hook: internal pose follows chi (pure translation model).
        let mut hook = |cs: &mut ConstraintSet| {
            cs.internal_pose = Frame::new(Rotation::identity(),
                Vector::new(cs.chi[0], cs.chi[1], cs.chi[2]));
        };
        assert!(cs.initialise(target, &mut hook));
        assert!((cs.chi[1] - 2.0).abs() < 1e-9);
    }
}
