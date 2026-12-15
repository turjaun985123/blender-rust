//! Rust port of upstream Blender file `intern/itasc/CopyPose.cpp`.
//! Upstream commit: 7d892b4e. CopyPose implementation: axis selection, control state, cache push/pop, feedback output with error cap.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/CopyPose.cpp";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 481;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Cache channel modelled as in-object Vec; ConstraintSet base fields inlined";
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

/// Application constraint callback; `param` is the upstream `void*`
/// as an id.
pub type ConstraintCallback =
    fn(timestamp: &Timestamp, values: &mut [ConstraintValues], param: u64) -> bool;

/// Constraint IDs (CopyPose.hpp).
pub const ID_POSITION: u32 = 0;
pub const ID_POSITIONX: u32 = 1;
pub const ID_POSITIONY: u32 = 2;
pub const ID_POSITIONZ: u32 = 3;
pub const ID_ROTATION: u32 = 4;
pub const ID_ROTATIONX: u32 = 5;
pub const ID_ROTATIONY: u32 = 6;
pub const ID_ROTATIONZ: u32 = 7;
/// Control-output selection bits, in `y` order.
pub const CTL_NONE: u32 = 0x00;
pub const CTL_POSITIONX: u32 = 0x01;
pub const CTL_POSITIONY: u32 = 0x02;
pub const CTL_POSITIONZ: u32 = 0x04;
pub const CTL_POSITION: u32 = 0x07;
pub const CTL_ROTATIONX: u32 = 0x08;
pub const CTL_ROTATIONY: u32 = 0x10;
pub const CTL_ROTATIONZ: u32 = 0x20;
pub const CTL_ROTATION: u32 = 0x38;
pub const CTL_ALL: u32 = 0x3F;
/// Largest pose-cache item: two groups of (3 + 3*2) doubles.
pub const MAX_POSE_CACHE_SIZE: usize = 2 * (3 + 3 * 2);
/// Group defaults stamped by the constructor.
pub const DEFAULT_ALPHA: f64 = 1.0;
pub const DEFAULT_FEEDBACK: f64 = 20.0;
pub const DEFAULT_TOLERANCE: f64 = 0.05;
/// Largest feature-coordinate change in one timestep.
pub const MAX_DELTA_CHI: f64 = 0.52;

pub fn n_bits_on(mut v: u32) -> usize {
    let mut n = 0;
    while v != 0 {
        if v & 1 != 0 { n += 1; }
        v >>= 1;
    }
    n
}

/// Desired output for one controlled axis, current and next step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ControlValue {
    pub yddot: f64,
    pub yd: f64,
    pub nextyd: f64,
    pub nextyddot: f64,
}

/// Control state of one group (position or rotation).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ControlState {
    pub firsty: usize,
    pub ny: usize,
    pub alpha: f64,
    pub k: f64,
    pub tolerance: f64,
    pub output: [ControlValue; 3],
}

/// CopyPose constraint set: drives the selected position/rotation
/// axes of a frame to desired values with feedback `K`, capping the
/// position error at half the arm length. The pose cache channel is
/// modelled as an in-object vector of timestamped double arrays.
#[derive(Clone, Debug)]
pub struct CopyPose {
    // ConstraintSet base state.
    pub nc: usize,
    pub max_delta_chi: f64,
    pub cf: Matrix,
    pub wy: Vec<f64>,
    pub y: Vec<f64>,
    pub ydot: Vec<f64>,
    pub chi: [f64; 6],
    pub chidot: [f64; 6],
    pub jf: Matrix,
    pub internal_pose: Frame,
    pub external_pose: Frame,
    pub constraint_callback: Option<ConstraintCallback>,
    pub constraint_param: u64,
    pub substep_flag: bool,
    pub threshold: f64,
    pub max_iter: usize,
    // CopyPose state.
    pub pos_data: [ConstraintSingleValue; 3],
    pub rot_data: [ConstraintSingleValue; 3],
    pub values: [ConstraintValues; 2],
    pub has_cache: bool,
    pub pose_cch: i32,
    pub pose_cts: CacheTs,
    pub pose_cache_size: usize,
    pub output_dynamic: u32,
    pub output_control: u32,
    pub nvalues: usize,
    pub maxerror: f64,
    pub rot: ControlState,
    pub pos: ControlState,
    pub pose_cache: Vec<(CacheTs, Vec<f64>)>,
}
impl Default for CopyPose {
    fn default() -> Self { Self::new(CTL_ALL, CTL_NONE, 1.0, 1e-6, 100) }
}
impl CopyPose {
    pub fn new(control_output: u32, dynamic_output: u32, armlength: f64,
               accuracy: f64, maximum_iterations: usize) -> Self {
        let mut cp = Self {
            nc: 0, max_delta_chi: MAX_DELTA_CHI, cf: Matrix::default(),
            wy: Vec::new(), y: Vec::new(), ydot: Vec::new(),
            chi: [0.0; 6], chidot: [0.0; 6], jf: Matrix::default(),
            internal_pose: Frame::identity(),
            external_pose: Frame::identity(),
            constraint_callback: None, constraint_param: 0,
            substep_flag: false, threshold: 0.0, max_iter: 0,
            pos_data: [ConstraintSingleValue::default(); 3],
            rot_data: [ConstraintSingleValue::default(); 3],
            values: [ConstraintValues::default(), ConstraintValues::default()],
            has_cache: false, pose_cch: -1, pose_cts: 0,
            pose_cache_size: 0, output_dynamic: CTL_NONE,
            output_control: control_output & CTL_ALL, nvalues: 0,
            maxerror: armlength / 2.0,
            rot: ControlState::default(), pos: ControlState::default(),
            pose_cache: Vec::new(),
        };
        let nc = n_bits_on(cp.output_control);
        if nc == 0 {
            return cp;
        }
        // reset(nc, accuracy, maximum_iterations) on the base.
        cp.nc = nc;
        cp.cf = Matrix::zero(nc, 6);
        cp.wy = vec![1.0; nc];
        cp.y = vec![0.0; nc];
        cp.ydot = vec![0.0; nc];
        cp.jf = Matrix::identity(6);
        cp.threshold = accuracy;
        cp.max_iter = maximum_iterations;
        cp.output_dynamic = dynamic_output & cp.output_control;
        let mut out = 0usize;
        let (mut npos, mut nrot) = (0usize, 0usize);
        let (mut npos_cache, mut nrot_cache) = (0usize, 0usize);
        if cp.output_control & CTL_POSITION != 0 {
            cp.pos.alpha = DEFAULT_ALPHA;
            cp.pos.k = DEFAULT_FEEDBACK;
            cp.pos.tolerance = DEFAULT_TOLERANCE;
            let g = cp.nvalues;
            cp.values[g].alpha = cp.pos.alpha;
            cp.values[g].feedback = cp.pos.k;
            cp.values[g].tolerance = cp.pos.tolerance;
            cp.values[g].id = ID_POSITION;
            for axis in 0..3 {
                let bit = CTL_POSITIONX << axis;
                if cp.output_control & bit != 0 {
                    cp.wy[out] = cp.pos.alpha;
                    cp.cf.set(out, axis, 1.0);
                    out += 1;
                    cp.pos_data[npos].id = ID_POSITIONX + axis as u32;
                    npos += 1;
                    if cp.output_dynamic & bit != 0 { npos_cache += 1; }
                }
            }
            cp.values[g].number = npos as u16;
            cp.values[g].values = cp.pos_data[..npos].to_vec();
            cp.nvalues += 1;
            cp.pos.firsty = 0;
            cp.pos.ny = npos;
        }
        if cp.output_control & CTL_ROTATION != 0 {
            cp.rot.alpha = DEFAULT_ALPHA;
            cp.rot.k = DEFAULT_FEEDBACK;
            cp.rot.tolerance = DEFAULT_TOLERANCE;
            let g = cp.nvalues;
            cp.values[g].alpha = cp.rot.alpha;
            cp.values[g].feedback = cp.rot.k;
            cp.values[g].tolerance = cp.rot.tolerance;
            cp.values[g].id = ID_ROTATION;
            for axis in 0..3 {
                let bit = CTL_ROTATIONX << axis;
                if cp.output_control & bit != 0 {
                    cp.wy[out] = cp.rot.alpha;
                    cp.cf.set(out, 3 + axis, 1.0);
                    out += 1;
                    cp.rot_data[nrot].id = ID_ROTATIONX + axis as u32;
                    nrot += 1;
                    if cp.output_dynamic & bit != 0 { nrot_cache += 1; }
                }
            }
            cp.values[g].number = nrot as u16;
            cp.values[g].values = cp.rot_data[..nrot].to_vec();
            cp.nvalues += 1;
            cp.rot.firsty = npos;
            cp.rot.ny = nrot;
        }
        debug_assert_eq!(out, cp.nc);
        cp.jf = Matrix::identity(6);
        cp.pose_cache_size = (if nrot_cache > 0 { 3 + nrot_cache * 2 } else { 0 })
            + (if npos_cache > 0 { 3 + npos_cache * 2 } else { 0 });
        cp
    }

    pub fn register_callback(&mut self, function: ConstraintCallback,
                             param: u64) -> bool {
        self.constraint_callback = Some(function);
        self.constraint_param = param;
        true
    }
    pub fn initialise(&mut self, init_pose: Frame) -> bool {
        self.external_pose = init_pose;
        self.internal_pose = init_pose;
        self.update_jacobian();
        true
    }
    pub fn model_update(&mut self, external_pose: Frame,
                        _timestamp: &Timestamp) {
        self.internal_pose = external_pose;
        self.external_pose = external_pose;
        self.update_jacobian();
    }
    pub fn init_cache(&mut self, cache_present: bool) {
        self.has_cache = cache_present;
        self.pose_cch = -1;
        if cache_present {
            self.pose_cch = 0;
            // Initial value is not saved; recomputed from external pose.
        }
    }
    /// Jacobian is always identity at the start of the chain.
    pub fn update_jacobian(&mut self) {}

    fn push_values(&self, state: &ControlState, mask: u32,
                   out: &mut Vec<f64>) {
        out.push(state.alpha);
        out.push(state.k);
        out.push(state.tolerance);
        let mut i = 0usize;
        let mut m = mask;
        while i < state.ny {
            if self.output_control & m != 0 {
                if self.output_dynamic & m != 0 {
                    out.push(state.output[i].yd);
                    out.push(state.output[i].yddot);
                }
                i += 1;
            }
            m <<= 1;
        }
    }
    fn add_vector_if_different(&mut self, timestamp: CacheTs, data: &[f64]) {
        if let Some(slot) = self.pose_cache.iter_mut()
            .find(|(ts, _)| *ts == timestamp) {
            if slot.1.len() == data.len()
                && slot.1.iter().zip(data).all(|(a, b)| (a - b).abs() <= EPSILON) {
                slot.1 = data.to_vec();
                return;
            }
        }
        self.pose_cache.retain(|(ts, _)| *ts < timestamp);
        self.pose_cache.push((timestamp, data.to_vec()));
    }
    pub fn push_pose(&mut self, timestamp: CacheTs) {
        if self.pose_cch >= 0 {
            if self.pose_cache_size > 0 {
                let mut buf = Vec::with_capacity(MAX_POSE_CACHE_SIZE);
                if self.output_dynamic & CTL_POSITION != 0 {
                    self.push_values(&self.pos.clone(), CTL_POSITIONX, &mut buf);
                }
                if self.output_dynamic & CTL_ROTATION != 0 {
                    self.push_values(&self.rot.clone(), CTL_ROTATIONX, &mut buf);
                }
                debug_assert_eq!(buf.len(), self.pose_cache_size);
                self.add_vector_if_different(timestamp, &buf);
            } else {
                self.add_vector_if_different(timestamp, &[]);
            }
            self.pose_cts = timestamp;
        }
    }
    fn restore_values(&mut self, item: &[f64], cursor: &mut usize,
                      group: usize, is_pos: bool, mask: u32) {
        let mut state = if is_pos { self.pos } else { self.rot };
        state.alpha = item[*cursor];
        state.k = item[*cursor + 1];
        state.tolerance = item[*cursor + 2];
        *cursor += 3;
        self.values[group].alpha = state.alpha;
        self.values[group].feedback = state.k;
        self.values[group].tolerance = state.tolerance;
        let mut i = state.firsty;
        let end = state.firsty + state.ny;
        let mut idx = 0usize;
        let mut m = mask;
        while i < end {
            if self.output_control & m != 0 {
                self.wy[i] = state.alpha;
                if self.output_dynamic & m != 0 {
                    let yd = item[*cursor];
                    let yddot = item[*cursor + 1];
                    *cursor += 2;
                    state.output[idx].yd = yd;
                    state.output[idx].yddot = yddot;
                    if is_pos {
                        self.pos_data[idx].yd = yd;
                        self.pos_data[idx].yddot = yddot;
                    } else {
                        self.rot_data[idx].yd = yd;
                        self.rot_data[idx].yddot = yddot;
                    }
                }
                idx += 1;
                i += 1;
            }
            m <<= 1;
        }
        if is_pos { self.pos = state; } else { self.rot = state; }
    }
    pub fn pop_pose(&mut self, timestamp: CacheTs) -> bool {
        if self.pose_cch < 0 {
            return false;
        }
        // Previous item: strictly before the requested timestamp.
        let found = self.pose_cache.iter()
            .filter(|(ts, _)| *ts < timestamp).last()
            .map(|(ts, data)| (*ts, data.clone()));
        match found {
            None => false,
            Some((actual, item)) => {
                if actual != self.pose_cts && !item.is_empty() {
                    let mut cursor = 0usize;
                    let mut group = 0usize;
                    if self.output_control & CTL_POSITION != 0 {
                        if self.output_dynamic & CTL_POSITION != 0 {
                            self.restore_values(&item, &mut cursor, group,
                                                true, CTL_POSITIONX);
                        }
                        group += 1;
                    }
                    if self.output_control & CTL_ROTATION != 0 {
                        if self.output_dynamic & CTL_ROTATION != 0 {
                            self.restore_values(&item, &mut cursor, group,
                                                false, CTL_ROTATIONX);
                        }
                    }
                    self.pose_cts = actual;
                }
                true
            }
        }
    }
    fn interpolate_output(&mut self, is_pos: bool, mask: u32,
                          timestamp: &Timestamp) {
        let mut state = if is_pos { self.pos } else { self.rot };
        let mut i = 0usize;
        let mut m = mask;
        while i < state.ny {
            if self.output_control & m != 0 {
                if self.output_dynamic & m != 0 {
                    if timestamp.substep && timestamp.interpolate {
                        state.output[i].yd +=
                            state.output[i].yddot * timestamp.real_timestep;
                    } else {
                        state.output[i].yd = state.output[i].nextyd;
                        state.output[i].yddot = state.output[i].nextyddot;
                    }
                }
                i += 1;
            }
            m <<= 1;
        }
        if is_pos { self.pos = state; } else { self.rot = state; }
    }
    pub fn push_cache(&mut self, timestamp: &Timestamp) {
        if !timestamp.substep && timestamp.cache {
            self.push_pose(timestamp.cache_timestamp);
        }
    }
    pub fn update_kinematics(&mut self, timestamp: &Timestamp) {
        if timestamp.interpolate {
            if self.output_dynamic & CTL_POSITION != 0 {
                self.interpolate_output(true, CTL_POSITIONX, timestamp);
            }
            if self.output_dynamic & CTL_ROTATION != 0 {
                self.interpolate_output(false, CTL_ROTATIONX, timestamp);
            }
        }
        self.push_cache(timestamp);
    }
    fn group_index(&self, is_pos: bool) -> usize {
        if is_pos || self.output_control & CTL_POSITION == 0 { 0 } else { 1 }
    }
    fn update_state(&mut self, values: &ConstraintValues, is_pos: bool,
                    mask: u32, timestep: f64) {
        let mut id = if mask == CTL_ROTATIONX { ID_ROTATIONX } else { ID_POSITIONX };
        let mut state = if is_pos { self.pos } else { self.rot };
        let mut action = 0u32;
        if values.action as u32 & ACT_ALPHA != 0 && values.alpha >= 0.0 {
            state.alpha = values.alpha;
            action |= ACT_ALPHA;
        }
        if values.action as u32 & ACT_TOLERANCE != 0
            && values.tolerance > EPSILON {
            state.tolerance = values.tolerance;
            action |= ACT_TOLERANCE;
        }
        if values.action as u32 & ACT_FEEDBACK != 0
            && values.feedback > EPSILON {
            state.k = values.feedback;
            action |= ACT_FEEDBACK;
        }
        let mut i = state.firsty;
        let end = state.firsty + state.ny;
        let mut idx = 0usize;
        let mut m = mask;
        while i < end {
            if self.output_control & m != 0 {
                if action != 0 {
                    self.wy[i] = state.alpha;
                }
                for data in values.values.iter().take(values.number as usize) {
                    if data.id == id {
                        match data.action & (ACT_VALUE | ACT_VELOCITY) {
                            0 => {}
                            ACT_VELOCITY | ACT_VALUE => {
                                let yd = if data.action & ACT_VALUE != 0 {
                                    data.yd
                                } else {
                                    state.output[idx].yd
                                        + data.yddot * timestep
                                };
                                state.output[idx].nextyd = yd;
                                state.output[idx].nextyddot =
                                    if data.action & ACT_VALUE != 0 {
                                        0.0
                                    } else {
                                        data.yddot
                                    };
                                if timestep > 0.0 {
                                    state.output[idx].yddot =
                                        (yd - state.output[idx].yd) / timestep;
                                } else {
                                    state.output[idx].yd =
                                        state.output[idx].nextyd;
                                    state.output[idx].yddot =
                                        state.output[idx].nextyddot;
                                }
                            }
                            _ => {
                                // Both given: current value backs out
                                // from the future value by the velocity.
                                state.output[idx].yd =
                                    data.yd - data.yddot * timestep;
                                state.output[idx].nextyd = data.yd;
                                state.output[idx].nextyddot = data.yddot;
                                if timestep > 0.0 {
                                    state.output[idx].yddot =
                                        (data.yd - state.output[idx].yd)
                                            / timestep;
                                } else {
                                    state.output[idx].yd =
                                        state.output[idx].nextyd;
                                    state.output[idx].yddot =
                                        state.output[idx].nextyddot;
                                }
                            }
                        }
                    }
                }
                idx += 1;
                i += 1;
            }
            m <<= 1;
            id += 1;
        }
        if is_pos { self.pos = state; } else { self.rot = state; }
        let g = self.group_index(is_pos);
        self.values[g].alpha = state.alpha;
        self.values[g].feedback = state.k;
        self.values[g].tolerance = state.tolerance;
    }
    pub fn set_control_parameters(&mut self, values: &[ConstraintValues],
                                  timestep: f64) -> bool {
        for group in values {
            if group.id >= ID_POSITION && group.id <= ID_POSITIONZ
                && self.output_control & CTL_POSITION != 0 {
                self.update_state(group, true, CTL_POSITIONX, timestep);
            }
            if group.id >= ID_ROTATION && group.id <= ID_ROTATIONZ
                && self.output_control & CTL_ROTATION != 0 {
                self.update_state(group, false, CTL_ROTATIONX, timestep);
            }
        }
        true
    }
    fn update_values(&mut self, vel: &Vector, group: usize, is_pos: bool,
                     mask: u32) {
        let state = if is_pos { self.pos } else { self.rot };
        self.values[group].action = 0;
        let mut i = state.firsty;
        let mut idx = 0usize;
        for axis in 0..3 {
            if self.output_control & (mask << axis) != 0 {
                let mut data = if is_pos {
                    self.pos_data[idx]
                } else {
                    self.rot_data[idx]
                };
                data.y = vel.data[axis];
                data.ydot = self.ydot[i];
                data.yd = state.output[idx].yd;
                data.yddot = state.output[idx].yddot;
                data.action = 0;
                if is_pos { self.pos_data[idx] = data; }
                else { self.rot_data[idx] = data; }
                if idx < self.values[group].values.len() {
                    self.values[group].values[idx] = data;
                }
                idx += 1;
                i += 1;
            }
        }
    }
    fn update_output(&mut self, vel: &Vector, is_pos: bool, mask: u32) {
        let state = if is_pos { self.pos } else { self.rot };
        let mut coef = 1.0;
        if mask & CTL_POSITION != 0 {
            // Limit the position error to half the arm length.
            let mut len = 0.0;
            let mut idx = 0usize;
            for axis in 0..3 {
                if self.output_control & (mask << axis) != 0 {
                    len += sqr(state.output[idx].yd - vel.data[axis]);
                    idx += 1;
                }
            }
            len = len.sqrt();
            if len > self.maxerror {
                coef = self.maxerror / len;
            }
        }
        let mut i = state.firsty;
        let mut idx = 0usize;
        for axis in 0..3 {
            if self.output_control & (mask << axis) != 0 {
                self.ydot[i] = state.output[idx].yddot
                    + state.k * coef * (state.output[idx].yd - vel.data[axis]);
                idx += 1;
                i += 1;
            }
        }
    }
    pub fn update_control_output(&mut self, timestamp: &Timestamp) {
        let y = diff_frame(&Frame::identity(), &self.internal_pose, 1.0);
        let mut found = true;
        if !timestamp.substep && !timestamp.reiterate {
            found = self.pop_pose(timestamp.cache_timestamp);
        }
        if let Some(callback) = self.constraint_callback {
            if self.substep_flag || (!timestamp.reiterate && !timestamp.substep) {
                let mut group = 0usize;
                if self.output_control & CTL_POSITION != 0 {
                    self.update_values(&y.vel, group, true, CTL_POSITIONX);
                    group += 1;
                }
                if self.output_control & CTL_ROTATION != 0 {
                    self.update_values(&y.rot, group, false, CTL_ROTATIONX);
                }
                let n = self.nvalues;
                let param = self.constraint_param;
                if callback(timestamp, &mut self.values[..n], param) {
                    let groups: Vec<ConstraintValues> =
                        self.values[..n].to_vec();
                    let dt = if found && timestamp.interpolate {
                        timestamp.real_timestep
                    } else {
                        0.0
                    };
                    self.set_control_parameters(&groups, dt);
                }
            }
        }
        if self.output_control & CTL_POSITION != 0 {
            self.update_output(&y.vel, true, CTL_POSITIONX);
        }
        if self.output_control & CTL_ROTATION != 0 {
            self.update_output(&y.rot, false, CTL_ROTATIONX);
        }
    }
    pub fn get_control_parameters(&mut self) -> &[ConstraintValues] {
        // Note the opposite diff direction vs update_control_output.
        let y = diff_frame(&self.internal_pose, &Frame::identity(), 1.0);
        let mut group = 0usize;
        if self.output_control & CTL_POSITION != 0 {
            self.update_values(&y.vel, group, true, CTL_POSITIONX);
            group += 1;
        }
        if self.output_control & CTL_ROTATION != 0 {
            self.update_values(&y.rot, group, false, CTL_ROTATIONX);
        }
        &self.values[..self.nvalues]
    }
    /// Only rotation limits the timestep; linear velocity is free.
    pub fn get_max_timestep(&self, timestep: &mut f64) -> f64 {
        let max_chidot = self.chidot[3..6].iter()
            .fold(0.0_f64, |a, v| a.max(v.abs()));
        if *timestep * max_chidot > self.max_delta_chi {
            *timestep = self.max_delta_chi / max_chidot;
        }
        *timestep
    }
    pub fn get_control_output(&self) -> &[f64] { &self.ydot }
    pub fn get_nr_of_constraints(&self) -> usize { self.nc }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constructor_all_axes() {
        let cp = CopyPose::default();
        assert_eq!(cp.nc, 6);
        assert_eq!(cp.nvalues, 2);
        assert_eq!(cp.cf, Matrix::identity(6));
        assert_eq!(cp.maxerror, 0.5);
        assert_eq!(cp.pose_cache_size, 0);
        assert_eq!(cp.values[0].id, ID_POSITION);
        assert_eq!(cp.values[1].id, ID_ROTATION);
        assert_eq!(cp.pos_data[2].id, ID_POSITIONZ);
        assert_eq!(cp.rot_data[0].id, ID_ROTATIONX);
        assert_eq!(cp.rot.firsty, 3);
    }
    #[test]
    fn constructor_partial_and_dynamic() {
        let cp = CopyPose::new(CTL_POSITIONX | CTL_ROTATIONZ,
                               CTL_ALL, 2.0, 1e-6, 100);
        assert_eq!(cp.nc, 2);
        assert_eq!(cp.output_dynamic, CTL_POSITIONX | CTL_ROTATIONZ);
        assert_eq!(cp.pose_cache_size, (3 + 2) + (3 + 2));
        assert_eq!(cp.cf.get(0, 0), 1.0);
        assert_eq!(cp.cf.get(1, 5), 1.0);
        let none = CopyPose::new(CTL_NONE, CTL_ALL, 1.0, 1e-6, 100);
        assert_eq!(none.nc, 0);
        assert_eq!(none.nvalues, 0);
    }
    #[test]
    fn output_feedback_and_error_cap() {
        let mut cp = CopyPose::new(CTL_POSITION, CTL_NONE, 1.0, 1e-6, 100);
        // Desired x=10 from origin: error capped at maxerror 0.5,
        // ydot = K * (0.5/10) * 10 = 20*0.5 = 10.
        cp.pos.output[0].yd = 10.0;
        cp.update_control_output(&Timestamp::default());
        assert!((cp.ydot[0] - 10.0).abs() < 1e-12);
        cp.pos.output[0].yd = 0.1;
        cp.update_control_output(&Timestamp::default());
        assert!((cp.ydot[0] - 2.0).abs() < 1e-12);
    }
    #[test]
    fn set_parameters_value_and_velocity() {
        let mut cp = CopyPose::default();
        let mut group = ConstraintValues {
            id: ID_POSITION, number: 1, ..Default::default() };
        group.values = vec![ConstraintSingleValue {
            id: ID_POSITIONX, action: ACT_VALUE, yd: 3.0,
            ..Default::default() }];
        cp.set_control_parameters(&[group.clone()], 0.0);
        assert_eq!(cp.pos.output[0].yd, 3.0);
        assert_eq!(cp.pos.output[0].yddot, 0.0);
        group.values[0].action = ACT_VELOCITY;
        group.values[0].yddot = 2.0;
        cp.set_control_parameters(&[group], 0.5);
        assert_eq!(cp.pos.output[0].nextyd, 4.0);
        assert_eq!(cp.pos.output[0].yddot, 2.0);
    }
    #[test]
    fn max_timestep_rotation_only() {
        let mut cp = CopyPose::default();
        cp.chidot = [100.0, 0.0, 0.0, 0.0, 2.6, 0.0];
        let mut dt = 1.0;
        assert!((cp.get_max_timestep(&mut dt) - 0.2).abs() < 1e-12);
    }
    #[test]
    fn pose_cache_round_trip() {
        let mut cp = CopyPose::new(CTL_ALL, CTL_ALL, 1.0, 1e-6, 100);
        assert_eq!(cp.pose_cache_size, MAX_POSE_CACHE_SIZE);
        cp.init_cache(true);
        cp.pos.output[0].yd = 1.5;
        cp.push_pose(100);
        cp.pos.output[0].yd = 9.0;
        cp.pose_cts = 999;
        assert!(cp.pop_pose(200));
        assert_eq!(cp.pos.output[0].yd, 1.5);
    }
}
