//! Rust port of upstream Blender file `intern/itasc/Armature.cpp`.
//! Upstream commit: 7d892b4e. Armature implementation: segments, constraints, limits, finalize, joint integration/locking, FK/Jacobian, control output.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/Armature.cpp";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 778;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Tree FK/Jacobian solvers modelled by direct chain walk (sphere/swing Jacobian axes in parent frame); segment inertia not modelled; cache channel as in-object Vec; callback param as id";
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
/// Sentinel selecting every constraint.
pub const CONSTRAINT_ID_ALL: u32 = u32::MAX;
/// Joint constraint value IDs (translation reuses rotation numbers).
pub const ID_JOINT: u32 = 1;
pub const ID_JOINT_RX: u32 = 2;
pub const ID_JOINT_RY: u32 = 3;
pub const ID_JOINT_RZ: u32 = 4;
pub const ID_JOINT_TX: u32 = 2;
pub const ID_JOINT_TY: u32 = 3;
pub const ID_JOINT_TZ: u32 = 4;
/// Root segment name.
pub const ROOT: &str = "root";
/// Defaults stamped on joint-constraint value groups.
pub const JOINT_CONSTRAINT_FEEDBACK: f64 = 20.0;
pub const JOINT_CONSTRAINT_TOLERANCE: f64 = 1.0;
/// Largest joint change in one timestep (ControlledObject).
pub const MAX_DELTA_Q: f64 = 0.52;

/// One scalar constraint channel.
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

pub type ConstraintCallback =
    fn(timestamp: &Timestamp, values: &mut [ConstraintValues], param: u64) -> bool;

/// Joint-lock callback (ControlledObject.hpp).
pub trait JointLockCallback {
    fn lock_joint(&mut self, q_nr: usize, ndof: usize);
    fn lock_joint_with_velocity(&mut self, q_nr: usize, ndof: usize,
                                qdot: &[f64]);
}

/// Joint kinds (KDL `Joint::JointType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum JointType {
    #[default]
    None,
    RotX,
    RotY,
    RotZ,
    TransX,
    TransY,
    TransZ,
    Sphere,
    Swing,
}
impl JointType {
    pub fn ndof(&self) -> usize {
        match self {
            JointType::None => 0,
            JointType::Sphere => 3,
            JointType::Swing => 2,
            _ => 1,
        }
    }
}

/// Rotation from a rotation vector (axis * angle), KDL `Rot(Vector)`.
pub fn rot_from_vector(v: &Vector) -> Rotation {
    let angle = v.norm();
    if angle < EPSILON {
        Rotation::identity()
    } else {
        Rotation::rot_axis_angle(v, angle)
    }
}
/// Inverse of `Rot(Vector(x, 0, z))`: KDL `GetXZRot`.
pub fn get_xz_rot(r: &Rotation) -> [f64; 2] {
    let mut axis = [r.data[7], -r.data[1]];
    let norm = (axis[0] * axis[0] + axis[1] * axis[1]).sqrt();
    let angle = if norm < EPSILON {
        if r.data[4] < 0.0 { PI } else { 0.0 }
    } else {
        axis[0] /= norm;
        axis[1] /= norm;
        r.data[4].clamp(-1.0, 1.0).acos()
    };
    [axis[0] * angle, axis[1] * angle]
}

/// A KDL joint: type plus scale/offset on its coordinate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint {
    pub joint_type: JointType,
    pub scale: f64,
    pub offset: f64,
}
impl Default for Joint {
    fn default() -> Self {
        Self { joint_type: JointType::None, scale: 1.0, offset: 0.0 }
    }
}
impl Joint {
    pub fn new(joint_type: JointType) -> Self {
        Self { joint_type, scale: 1.0, offset: 0.0 }
    }
    pub fn get_type(&self) -> JointType { self.joint_type }
    pub fn get_ndof(&self) -> usize { self.joint_type.ndof() }
    /// Joint frame at coordinates `q` (KDL `Joint::pose`).
    pub fn pose(&self, q: &[f64]) -> Frame {
        let at = |i: usize| q.get(i).copied().unwrap_or(0.0);
        match self.joint_type {
            JointType::RotX =>
                Frame::new(Rotation::rot_x(self.scale * at(0) + self.offset),
                           Vector::zero()),
            JointType::RotY =>
                Frame::new(Rotation::rot_y(self.scale * at(0) + self.offset),
                           Vector::zero()),
            JointType::RotZ =>
                Frame::new(Rotation::rot_z(self.scale * at(0) + self.offset),
                           Vector::zero()),
            JointType::TransX => Frame::new(Rotation::identity(),
                Vector::new(self.scale * at(0) + self.offset, 0.0, 0.0)),
            JointType::TransY => Frame::new(Rotation::identity(),
                Vector::new(0.0, self.scale * at(0) + self.offset, 0.0)),
            JointType::TransZ => Frame::new(Rotation::identity(),
                Vector::new(0.0, 0.0, self.scale * at(0) + self.offset)),
            JointType::Sphere => Frame::new(
                rot_from_vector(&Vector::new(at(0), at(1), at(2))),
                Vector::zero()),
            JointType::Swing => Frame::new(
                rot_from_vector(&Vector::new(at(0), 0.0, at(1))),
                Vector::zero()),
            JointType::None => Frame::identity(),
        }
    }
    /// Local axis of dof `dof` and whether it rotates.
    pub fn axis(&self, dof: usize) -> (Vector, bool) {
        let e = |i: usize| {
            let mut v = [0.0; 3];
            v[i] = 1.0;
            Vector { data: v }
        };
        match self.joint_type {
            JointType::RotX | JointType::TransX => (e(0), self.joint_type == JointType::RotX),
            JointType::RotY | JointType::TransY => (e(1), self.joint_type == JointType::RotY),
            JointType::RotZ | JointType::TransZ => (e(2), self.joint_type == JointType::RotZ),
            JointType::Sphere => (e(dof.min(2)), true),
            JointType::Swing => (e(if dof == 0 { 0 } else { 2 }), true),
            JointType::None => (Vector::zero(), false),
        }
    }
}

/// One tree segment.
#[derive(Clone, Debug)]
pub struct Segment {
    pub name: String,
    pub parent: Option<usize>,
    pub joint: Joint,
    pub frame_to_tip: Frame,
    pub q_nr: usize,
}
impl Segment {
    /// Segment frame at `q`: joint pose composed with frame-to-tip.
    pub fn pose(&self, q: &[f64]) -> Frame {
        self.joint.pose(q) * self.frame_to_tip
    }
}

/// End effector with current/previous pose.
#[derive(Clone, Debug)]
pub struct Effector {
    pub name: String,
    pub oldpose: Frame,
    pub pose: Frame,
}
impl Effector {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(),
               oldpose: Frame::identity(), pose: Frame::identity() }
    }
}

/// General constraint on one segment's joint.
#[derive(Clone, Debug)]
pub struct JointConstraint {
    pub segment_name: String,
    pub segment_index: usize,
    pub q_nr: usize,
    pub joint_type: JointType,
    pub value: [ConstraintSingleValue; 3],
    pub values: [ConstraintValues; 3],
    pub function: Option<ConstraintCallback>,
    pub v_nr: usize,
    pub y_nr: usize,
    pub param: u64,
    pub free_param: bool,
    pub substep: bool,
}
impl JointConstraint {
    pub fn new(segment_name: &str, segment_index: usize, q_nr: usize,
               joint_type: JointType, y_nr: usize,
               function: Option<ConstraintCallback>, param: u64,
               free_param: bool, substep: bool) -> Self {
        let mut value = [ConstraintSingleValue::default(); 3];
        let mut values: [ConstraintValues; 3] = Default::default();
        for i in 0..3 {
            values[i].feedback = JOINT_CONSTRAINT_FEEDBACK;
            values[i].tolerance = JOINT_CONSTRAINT_TOLERANCE;
            values[i].number = 1;
        }
        let ids: &[u32] = match joint_type {
            JointType::RotX | JointType::TransX => &[ID_JOINT_RX],
            JointType::RotY | JointType::TransY => &[ID_JOINT_RY],
            JointType::RotZ | JointType::TransZ => &[ID_JOINT_RZ],
            JointType::Sphere => &[ID_JOINT_RX, ID_JOINT_RY, ID_JOINT_RZ],
            JointType::Swing => &[ID_JOINT_RX, ID_JOINT_RZ],
            JointType::None => &[],
        };
        for (i, id) in ids.iter().enumerate() {
            value[i].id = *id;
            values[i].id = *id;
        }
        Self { segment_name: segment_name.to_string(), segment_index,
               q_nr, joint_type, value, values, function,
               v_nr: ids.len(), y_nr, param, free_param, substep }
    }
}

/// Per-coordinate joint bookkeeping.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JointStruct {
    pub joint_type: JointType,
    pub ndof: u16,
    pub use_limit: bool,
    pub locked: bool,
    pub rest: f64,
    pub min: f64,
    pub max: f64,
}
impl JointStruct {
    pub fn new(joint_type: JointType, ndof: usize, rest: f64) -> Self {
        Self { joint_type, ndof: ndof as u16, use_limit: false,
               locked: false, rest, min: 0.0, max: 0.0 }
    }
}

/// Armature: kinematic tree of segments driven by joint coordinates,
/// with joint constraints, limits, end effectors and a joint cache.
/// Tree FK/Jacobian solvers are modelled by direct chain walks; the
/// cache channel is an in-object vector.
#[derive(Clone, Debug)]
pub struct Armature {
    // ControlledObject base state.
    pub max_delta_q: f64,
    pub nq: usize,
    pub nc: usize,
    pub nee: usize,
    pub wq: Matrix,
    pub cq: Matrix,
    pub wy: Vec<f64>,
    pub ydot: Vec<f64>,
    pub qdot: Vec<f64>,
    pub jq_array: Vec<Matrix>,
    pub updated: bool,
    // Armature state.
    pub segments: Vec<Segment>,
    pub njoint: usize,
    pub nconstraint: usize,
    pub noutput: usize,
    pub neffector: usize,
    pub finalized: bool,
    pub has_cache: bool,
    pub q_cch: i32,
    pub q_cts: CacheTs,
    pub y_cch: i32,
    pub q_kdl: Vec<f64>,
    pub oldq_kdl: Vec<f64>,
    pub newq_kdl: Vec<f64>,
    pub qdot_kdl: Vec<f64>,
    pub jac: Matrix,
    pub armlength: f64,
    pub effectors: Vec<Effector>,
    pub constraints: Vec<JointConstraint>,
    pub joints: Vec<JointStruct>,
    pub q_cache: Vec<(CacheTs, Vec<f64>)>,
}
impl Default for Armature {
    fn default() -> Self { Self::new() }
}
impl Armature {
    pub fn new() -> Self {
        Self { max_delta_q: MAX_DELTA_Q, nq: 0, nc: 0, nee: 0,
               wq: Matrix::default(), cq: Matrix::default(),
               wy: Vec::new(), ydot: Vec::new(), qdot: Vec::new(),
               jq_array: Vec::new(), updated: false,
               segments: vec![Segment {
                   name: ROOT.to_string(), parent: None,
                   joint: Joint::default(),
                   frame_to_tip: Frame::identity(), q_nr: 0 }],
               njoint: 0, nconstraint: 0, noutput: 0, neffector: 0,
               finalized: false, has_cache: false, q_cch: -1, q_cts: 0,
               y_cch: -1, q_kdl: Vec::new(), oldq_kdl: Vec::new(),
               newq_kdl: Vec::new(), qdot_kdl: Vec::new(),
               jac: Matrix::default(), armlength: 0.0,
               effectors: Vec::new(), constraints: Vec::new(),
               joints: Vec::new(), q_cache: Vec::new() }
    }
    fn segment_index(&self, name: &str) -> Option<usize> {
        self.segments.iter().position(|s| s.name == name)
    }
    /// Ancestor chain of a segment, root first, segment last.
    fn chain(&self, mut index: usize) -> Vec<usize> {
        let mut chain = Vec::new();
        loop {
            chain.push(index);
            match self.segments[index].parent {
                Some(parent) => index = parent,
                None => break,
            }
        }
        chain.reverse();
        chain
    }
    fn q_at(&self, q_nr: usize, ndof: usize) -> Vec<f64> {
        (0..ndof).map(|d| self.q_kdl.get(q_nr + d).copied()
            .unwrap_or_else(|| self.joints.get(q_nr + d)
                .map(|j| j.rest).unwrap_or(0.0))).collect()
    }
    /// World pose of a segment by walking its chain.
    pub fn segment_pose(&self, index: usize) -> Frame {
        let mut pose = Frame::identity();
        for seg_index in self.chain(index) {
            let seg = &self.segments[seg_index];
            let q = self.q_at(seg.q_nr, seg.joint.get_ndof());
            pose = pose * seg.pose(&q);
        }
        pose
    }

    pub fn init_cache(&mut self, cache_present: bool) {
        self.has_cache = cache_present;
        self.q_cch = -1;
        self.y_cch = -1;
        if cache_present {
            self.q_cch = 0;
            self.push_q(0);
        }
    }
    pub fn push_q(&mut self, timestamp: CacheTs) {
        if self.q_cch >= 0 {
            // Keep the future cache when joints are unchanged.
            let data = self.q_kdl.clone();
            let mut done = false;
            if let Some(slot) = self.q_cache.iter_mut()
                .find(|(ts, _)| *ts == timestamp) {
                if slot.1.len() == data.len() && slot.1.iter().zip(&data)
                    .all(|(a, b)| (a - b).abs() <= EPSILON) {
                    slot.1 = data.clone();
                    done = true;
                }
            }
            if !done {
                self.q_cache.retain(|(ts, _)| *ts < timestamp);
                self.q_cache.push((timestamp, data));
            }
            self.q_cts = timestamp;
        }
    }
    /// Load the cached joint position before `timestamp`; true when a
    /// cache position exists (or no cache channel is open).
    pub fn pop_q(&mut self, timestamp: CacheTs) -> bool {
        if self.q_cch < 0 {
            return true;
        }
        let found = self.q_cache.iter()
            .filter(|(ts, _)| *ts < timestamp).last()
            .map(|(ts, data)| (*ts, data.clone()));
        match found {
            None => false,
            Some((actual, item)) => {
                if self.q_cts != actual {
                    let n = self.q_kdl.len().min(item.len());
                    self.q_kdl[..n].copy_from_slice(&item[..n]);
                    self.q_cts = actual;
                    self.update_jacobian();
                }
                true
            }
        }
    }

    /// Add a segment under `hook_name`; false when finalized, the
    /// hook is unknown, or the name already exists.
    pub fn add_segment(&mut self, segment_name: &str, hook_name: &str,
                       joint: Joint, q_rest: &[f64], f_tip: Frame) -> bool {
        if self.finalized {
            return false;
        }
        let parent = match self.segment_index(hook_name) {
            Some(p) => p,
            None => return false,
        };
        if self.segment_index(segment_name).is_some() {
            return false;
        }
        let ndof = joint.get_ndof();
        let q_nr = self.njoint;
        for dof in 0..ndof {
            let rest = q_rest.get(dof).copied().unwrap_or(0.0);
            self.joints.push(JointStruct::new(joint.get_type(), ndof, rest));
        }
        self.segments.push(Segment {
            name: segment_name.to_string(), parent: Some(parent),
            joint, frame_to_tip: f_tip, q_nr });
        self.njoint += ndof;
        true
    }
    /// Joint, rest/current coordinates and frame-to-tip of a segment.
    pub fn get_segment(&self, name: &str, q_size: usize)
        -> Option<(Joint, Vec<f64>, Vec<f64>, Frame)> {
        let seg = &self.segments[self.segment_index(name)?];
        if q_size < seg.joint.get_ndof() {
            return None;
        }
        let rest: Vec<f64> = (0..seg.joint.get_ndof())
            .map(|d| self.joints[seg.q_nr + d].rest).collect();
        let q = self.q_at(seg.q_nr, seg.joint.get_ndof());
        Some((seg.joint, rest, q, seg.frame_to_tip))
    }
    pub fn get_max_joint_change(&self) -> f64 {
        if !self.finalized {
            return 0.0;
        }
        (0..self.njoint)
            .map(|i| (self.oldq_kdl[i] - self.q_kdl[i]).abs())
            .fold(0.0, f64::max)
    }
    pub fn get_max_end_effector_change(&self) -> f64 {
        if !self.finalized {
            return 0.0;
        }
        let mut max_delta = 0.0;
        for effector in &self.effectors {
            let twist = diff_frame(&effector.pose, &effector.oldpose, 1.0);
            max_delta = max_delta.max(twist.rot.norm()).max(twist.vel.norm());
        }
        max_delta
    }
    /// Add or redefine a general joint constraint; returns its index
    /// or -1 (unknown segment, or new constraint after finalize).
    pub fn add_constraint(&mut self, segment_name: &str,
                          function: Option<ConstraintCallback>, param: u64,
                          free_param: bool, substep: bool) -> i32 {
        let seg_index = match self.segment_index(segment_name) {
            Some(i) => i,
            None => return -1,
        };
        for (i, constraint) in self.constraints.iter_mut().enumerate() {
            if constraint.segment_index == seg_index {
                constraint.function = function;
                constraint.param = param;
                constraint.free_param = free_param;
                constraint.substep = substep;
                return i as i32;
            }
        }
        if self.finalized {
            return -1;
        }
        let seg = &self.segments[seg_index];
        let constraint = JointConstraint::new(
            segment_name, seg_index, seg.q_nr, seg.joint.get_type(),
            self.noutput, function, param, free_param, substep);
        self.noutput += constraint.v_nr;
        self.constraints.push(constraint);
        let index = self.nconstraint;
        self.nconstraint += 1;
        index as i32
    }
    /// Limit one dof of a 1-dof or swing joint; 0 on success, -1 on
    /// unknown segment, sphere joint, or out-of-range dof.
    pub fn add_limit_constraint(&mut self, segment_name: &str, dof: usize,
                                min: f64, max: f64) -> i32 {
        let seg_index = match self.segment_index(segment_name) {
            Some(i) => i,
            None => return -1,
        };
        let joint = self.segments[seg_index].joint;
        if joint.get_ndof() != 1 && joint.get_type() != JointType::Swing {
            return -1;
        }
        if (joint.get_ndof() == 1 && dof > 0)
            || (joint.get_ndof() == 2 && dof > 1) {
            return -1;
        }
        let q_nr = self.segments[seg_index].q_nr;
        let joint_struct = &mut self.joints[q_nr + dof];
        joint_struct.min = min;
        joint_struct.max = max;
        joint_struct.use_limit = true;
        0
    }
    /// Register an end effector; existing names return their index.
    pub fn add_end_effector(&mut self, name: &str) -> i32 {
        if self.segment_index(name).is_none() {
            return -1;
        }
        for (ee, effector) in self.effectors.iter().enumerate() {
            if effector.name == name {
                return ee as i32;
            }
        }
        if self.finalized {
            return -1;
        }
        self.effectors.push(Effector::new(name));
        let ee = self.neffector;
        self.neffector += 1;
        ee as i32
    }
    /// Freeze the structure: size solver state, seed joints at rest,
    /// compute Jacobians and estimate the arm length.
    pub fn finalize(&mut self) -> bool {
        if self.finalized {
            return true;
        }
        if self.njoint == 0 {
            return false;
        }
        // ControlledObject::initialize(njoint, noutput, neffector).
        self.nq = self.njoint;
        self.nc = self.noutput;
        self.nee = self.neffector;
        self.wq = Matrix::identity(self.nq);
        self.qdot = vec![0.0; self.nq];
        self.wy = vec![1.0; self.nc];
        self.ydot = vec![0.0; self.nc];
        self.cq = Matrix::zero(self.nc, self.nq);
        self.jq_array = vec![Matrix::zero(6, self.nq); self.nee + 1];
        let mut c = 0usize;
        for constraint in &self.constraints {
            for j in 0..constraint.v_nr {
                self.cq.set(c, constraint.q_nr + j, 1.0);
                self.wy[c] = constraint.values[j].alpha;
                c += 1;
            }
        }
        self.jac = Matrix::zero(6, self.njoint);
        self.q_kdl = self.joints.iter().map(|j| j.rest).collect();
        self.oldq_kdl = self.q_kdl.clone();
        self.newq_kdl = self.q_kdl.clone();
        self.qdot_kdl = vec![0.0; self.njoint];
        self.update_jacobian();
        // Estimate the maximum arm length over the effectors.
        self.armlength = 0.0;
        for ee in 0..self.neffector {
            let mut length = 0.0;
            let mut index = self.segment_index(&self.effectors[ee].name)
                .unwrap_or(0);
            while self.segments[index].name != ROOT {
                let seg = &self.segments[index];
                let q: Vec<f64> = (0..3)
                    .map(|d| self.q_kdl.get(seg.q_nr + d)
                        .copied().unwrap_or(0.0)).collect();
                length += seg.pose(&q).p.norm();
                index = seg.parent.unwrap_or(0);
            }
            if length > self.armlength {
                self.armlength = length;
            }
        }
        if self.armlength < EPSILON {
            self.armlength = EPSILON;
        }
        self.finalized = true;
        true
    }
    pub fn push_cache(&mut self, timestamp: &Timestamp) {
        if !timestamp.substep && timestamp.cache {
            self.push_q(timestamp.cache_timestamp);
        }
    }
    pub fn set_joint_array(&mut self, joints: &[f64]) -> bool {
        if !self.finalized || joints.len() != self.q_kdl.len() {
            return false;
        }
        self.q_kdl = joints.to_vec();
        self.update_jacobian();
        true
    }
    pub fn get_joint_array(&self) -> &[f64] { &self.q_kdl }
    pub fn get_arm_length(&self) -> f64 { self.armlength }

    /// Integrate joint velocities one step, clamping at limits and
    /// locking clamped joints through the callback. True when a
    /// joint locked and other joints remain unlocked (re-run solver).
    pub fn update_joint(&mut self, timestamp: &Timestamp,
                        callback: &mut dyn JointLockCallback) -> bool {
        if !self.finalized {
            return false;
        }
        for i in 0..self.nq {
            self.qdot_kdl[i] = self.qdot[i];
        }
        let dt = timestamp.real_timestep;
        let mut locked = false;
        let mut unlocked = 0usize;
        let mut q_nr = 0usize;
        let mut stopped = false;
        while q_nr < self.nq && !stopped {
            let joint = self.joints[q_nr];
            let ndof = (joint.ndof as usize).max(1);
            if !joint.locked {
                match joint.joint_type {
                    JointType::Swing => {
                        let q = [self.q_kdl[q_nr], self.q_kdl[q_nr + 1]];
                        let qdot = [self.qdot_kdl[q_nr],
                                    self.qdot_kdl[q_nr + 1]];
                        let base = rot_from_vector(
                            &Vector::new(q[0], 0.0, q[1]));
                        let step = rot_from_vector(
                            &Vector::new(qdot[0], 0.0, qdot[1]) * dt);
                        let mut newq = get_xz_rot(&(base * step));
                        let j0 = self.joints[q_nr];
                        let j1 = self.joints[q_nr + 1];
                        if j0.use_limit && j1.use_limit {
                            // Elliptical limit, per quadrant.
                            let (mut sx, mut sz) = (1.0, 1.0);
                            let (mut qx, mut qz) = (newq[0], newq[1]);
                            let (cx, cz);
                            if qx > 0.0 && qz > 0.0 {
                                cx = j0.max; cz = j1.max;
                            } else if qx <= 0.0 && qz > 0.0 {
                                cx = -j0.min; cz = j1.max;
                                qx = -qx; sx = -1.0;
                            } else if qx <= 0.0 && qz <= 0.0 {
                                cx = -j0.min; cz = -j1.min;
                                qx = -qx; qz = -qz; sx = -1.0; sz = -1.0;
                            } else {
                                // Upstream reads joint[0].min here.
                                cx = j0.max; cz = -j0.min;
                                qz = -qz; sz = -1.0;
                            }
                            if cx < EPSILON || cz < EPSILON {
                                if qx > cx {
                                    newq[0] = cx * sx;
                                    self.joints[q_nr].locked = true;
                                }
                                if qz > cz {
                                    newq[1] = cz * sz;
                                    self.joints[q_nr].locked = true;
                                }
                            } else {
                                qx /= cx;
                                qz /= cz;
                                let norm = (sqr(qx) + sqr(qz)).sqrt();
                                if norm > 1.0 {
                                    let inv = 1.0 / norm;
                                    newq[0] = qx * inv * cx * sx;
                                    newq[1] = qz * inv * cz * sz;
                                    self.joints[q_nr].locked = true;
                                }
                            }
                        } else if j0.use_limit {
                            if newq[0] > j0.max {
                                newq[0] = j0.max;
                                self.joints[q_nr].locked = true;
                            } else if newq[0] < j0.min {
                                newq[0] = j0.min;
                                self.joints[q_nr].locked = true;
                            }
                        } else if j1.use_limit {
                            if newq[1] > j1.max {
                                newq[1] = j1.max;
                                self.joints[q_nr].locked = true;
                            } else if newq[1] < j1.min {
                                newq[1] = j1.min;
                                self.joints[q_nr].locked = true;
                            }
                        }
                        self.newq_kdl[q_nr] = newq[0];
                        self.newq_kdl[q_nr + 1] = newq[1];
                        if self.joints[q_nr].locked {
                            locked = true;
                            let norm = sqr(newq[0] - q[0])
                                + sqr(newq[1] - q[1]);
                            if norm < EPSILON * EPSILON {
                                callback.lock_joint(q_nr, 2);
                            } else {
                                let delta = get_xz_rot(&(base.inverse()
                                    * rot_from_vector(&Vector::new(
                                        newq[0], 0.0, newq[1]))));
                                callback.lock_joint_with_velocity(
                                    q_nr, 2, &[delta[0] / dt, delta[1] / dt]);
                                stopped = true;
                            }
                        } else {
                            unlocked += 1;
                        }
                    }
                    JointType::Sphere => {
                        let q = Vector::new(self.q_kdl[q_nr],
                                            self.q_kdl[q_nr + 1],
                                            self.q_kdl[q_nr + 2]);
                        let qdot = Vector::new(self.qdot_kdl[q_nr],
                                               self.qdot_kdl[q_nr + 1],
                                               self.qdot_kdl[q_nr + 2]);
                        let new_rot = rot_from_vector(&q)
                            * rot_from_vector(&(qdot * dt));
                        let newq = new_rot.get_rot();
                        for i in 0..3 {
                            self.newq_kdl[q_nr + i] = newq.data[i];
                        }
                        unlocked += 1;
                    }
                    _ => {
                        let mut newq = [0.0; 3];
                        for i in 0..ndof {
                            newq[i] = self.q_kdl[q_nr + i]
                                + self.qdot_kdl[q_nr + i] * dt;
                            let ji = self.joints[q_nr + i];
                            if ji.use_limit {
                                if newq[i] > ji.max {
                                    newq[i] = ji.max;
                                    self.joints[q_nr].locked = true;
                                } else if newq[i] < ji.min {
                                    newq[i] = ji.min;
                                    self.joints[q_nr].locked = true;
                                }
                            }
                            self.newq_kdl[q_nr + i] = newq[i];
                        }
                        if self.joints[q_nr].locked {
                            locked = true;
                            let mut delta = [0.0; 3];
                            let mut norm = 0.0;
                            for i in 0..ndof {
                                delta[i] = newq[i] - self.q_kdl[q_nr + i];
                                norm += delta[i] * delta[i];
                            }
                            if norm < EPSILON * EPSILON {
                                callback.lock_joint(q_nr, ndof);
                            } else {
                                for i in 0..ndof {
                                    delta[i] /= dt;
                                }
                                callback.lock_joint_with_velocity(
                                    q_nr, ndof, &delta[..ndof]);
                                stopped = true;
                            }
                        } else {
                            unlocked += 1;
                        }
                    }
                }
            }
            if !stopped {
                q_nr += ndof;
            }
        }
        // Count any remaining unlocked joints past the stop point.
        while q_nr < self.nq {
            let joint = self.joints[q_nr];
            if !joint.locked {
                unlocked += 1;
            }
            q_nr += (joint.ndof as usize).max(1);
        }
        if unlocked > 0 { locked } else { false }
    }
    pub fn update_kinematics(&mut self, timestamp: &Timestamp) {
        if !self.finalized {
            return;
        }
        self.q_kdl = self.newq_kdl.clone();
        self.push_cache(timestamp);
        self.update_jacobian();
    }
    /// Recompute effector poses and Jacobians. Columns are the joint
    /// twists in world frame, re-referenced to the base point.
    pub fn update_jacobian(&mut self) {
        for ee in 0..self.nee {
            let seg_index = match self.segment_index(&self.effectors[ee].name) {
                Some(i) => i,
                None => continue,
            };
            let pose = self.segment_pose(seg_index);
            self.effectors[ee].pose = pose;
            let mut jac = Matrix::zero(6, self.nq.max(self.njoint));
            for seg_i in self.chain(seg_index) {
                let seg = self.segments[seg_i].clone();
                let ndof = seg.joint.get_ndof();
                if ndof == 0 {
                    continue;
                }
                let parent_pose = match seg.parent {
                    Some(parent) => self.segment_pose(parent),
                    None => Frame::identity(),
                };
                for dof in 0..ndof {
                    let (axis_local, rotates) = seg.joint.axis(dof);
                    let axis = parent_pose.m.apply(&axis_local)
                        * seg.joint.scale;
                    let twist = if rotates {
                        Twist { vel: axis.cross(&(pose.p - parent_pose.p)),
                                rot: axis }
                    } else {
                        Twist { vel: axis, rot: Vector::zero() }
                    };
                    let twist = twist.ref_point(&(-pose.p));
                    for row in 0..6 {
                        jac.set(row, seg.q_nr + dof, twist.get(row));
                    }
                }
            }
            self.jac = jac.clone();
            if ee < self.jq_array.len() {
                self.jq_array[ee] = jac;
            }
        }
        self.updated = true;
    }
    pub fn get_pose(&self, ee: usize) -> Frame {
        if !self.finalized || ee >= self.nee {
            Frame::identity()
        } else {
            self.effectors[ee].pose
        }
    }
    pub fn get_relative_frame(&self, segment_name: &str,
                              base_name: &str) -> Option<Frame> {
        if !self.finalized {
            return None;
        }
        let seg = self.segment_index(segment_name)?;
        let base = self.segment_index(base_name)?;
        Some(self.segment_pose(base).inverse() * self.segment_pose(seg))
    }
    pub fn update_control_output(&mut self, timestamp: &Timestamp) {
        if !self.finalized {
            return;
        }
        if !timestamp.substep && !timestamp.reiterate
            && timestamp.interpolate {
            self.pop_q(timestamp.cache_timestamp);
        }
        if !timestamp.substep {
            self.oldq_kdl = self.q_kdl.clone();
            for effector in self.effectors.iter_mut() {
                effector.oldpose = effector.pose;
            }
        }
        for joint in self.joints.iter_mut() {
            joint.locked = false;
        }
        for ci in 0..self.constraints.len() {
            let (q_nr, v_nr, y_nr, function, param, substep) = {
                let c = &self.constraints[ci];
                (c.q_nr, c.v_nr, c.y_nr, c.function, c.param, c.substep)
            };
            for i in 0..v_nr {
                self.constraints[ci].value[i].y = self.q_kdl[q_nr + i];
                self.constraints[ci].value[i].ydot = self.qdot_kdl[q_nr + i];
                self.constraints[ci].values[i].values =
                    vec![self.constraints[ci].value[i]];
            }
            if let Some(callback) = function {
                if substep || (!timestamp.reiterate && !timestamp.substep) {
                    let constraint = &mut self.constraints[ci];
                    callback(timestamp, &mut constraint.values[..v_nr], param);
                    for i in 0..v_nr {
                        if let Some(v) = constraint.values[i].values.first() {
                            constraint.value[i].yd = v.yd;
                            constraint.value[i].yddot = v.yddot;
                        }
                    }
                }
            }
            for i in 0..v_nr {
                let constraint = &self.constraints[ci];
                self.wy[y_nr + i] = constraint.values[i].alpha;
                self.ydot[y_nr + i] = constraint.value[i].yddot
                    + constraint.values[i].feedback
                        * (constraint.value[i].yd - constraint.value[i].y);
            }
        }
    }
    pub fn set_control_parameter(&mut self, constraint_id: u32,
                                 value_id: u32, action: u32, value: f64,
                                 _timestep: f64) -> bool {
        let (start, last) = if constraint_id == CONSTRAINT_ID_ALL {
            (0, self.nconstraint)
        } else if (constraint_id as usize) < self.nconstraint {
            (constraint_id as usize, constraint_id as usize + 1)
        } else {
            return false;
        };
        for ci in start..last {
            let v_nr = self.constraints[ci].v_nr;
            for i in 0..v_nr {
                let applies = value_id == ID_JOINT
                    || value_id == self.constraints[ci].value[i].id;
                if !applies {
                    continue;
                }
                if value_id == ID_JOINT {
                    match action {
                        ACT_TOLERANCE =>
                            self.constraints[ci].values[i].tolerance = value,
                        ACT_FEEDBACK =>
                            self.constraints[ci].values[i].feedback = value,
                        ACT_ALPHA =>
                            self.constraints[ci].values[i].alpha = value,
                        _ => {}
                    }
                } else {
                    match action {
                        ACT_VALUE =>
                            self.constraints[ci].value[i].yd = value,
                        ACT_VELOCITY =>
                            self.constraints[ci].value[i].yddot = value,
                        ACT_TOLERANCE =>
                            self.constraints[ci].values[i].tolerance = value,
                        ACT_FEEDBACK =>
                            self.constraints[ci].values[i].feedback = value,
                        ACT_ALPHA =>
                            self.constraints[ci].values[i].alpha = value,
                        _ => {}
                    }
                }
            }
            if self.finalized {
                let y_nr = self.constraints[ci].y_nr;
                for i in 0..v_nr {
                    self.wy[y_nr + i] = self.constraints[ci].values[i].alpha;
                }
            }
        }
        true
    }
    pub fn set_joint_velocity(&mut self, qdot_in: Vec<f64>) {
        self.qdot = qdot_in;
    }
    pub fn get_control_output(&self) -> &[f64] { &self.ydot }
    pub fn get_jq(&self, ee: usize) -> &Matrix {
        &self.jq_array[if ee > self.nee { self.nee } else { ee }]
    }
    pub fn get_max_timestep(&self, timestep: &mut f64) -> f64 {
        let max_qdot = self.qdot.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
        if *timestep * max_qdot > self.max_delta_q {
            *timestep = self.max_delta_q / max_qdot;
        }
        *timestep
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn two_link() -> Armature {
        let mut a = Armature::new();
        let tip = Frame::new(Rotation::identity(), Vector::new(1.0, 0.0, 0.0));
        assert!(a.add_segment("upper", ROOT, Joint::new(JointType::RotZ),
                              &[0.0], tip));
        assert!(a.add_segment("fore", "upper", Joint::new(JointType::RotZ),
                              &[0.0], tip));
        assert_eq!(a.add_end_effector("fore"), 0);
        assert_eq!(a.add_end_effector("fore"), 0);
        assert_eq!(a.add_end_effector("nope"), -1);
        assert!(a.finalize());
        a
    }
    #[test]
    fn finalize_pose_and_armlength() {
        let a = two_link();
        assert_eq!(a.njoint, 2);
        assert!((a.armlength - 2.0).abs() < 1e-12);
        let pose = a.get_pose(0);
        assert!((pose.p.x() - 2.0).abs() < 1e-12);
        assert_eq!(a.get_pose(5), Frame::identity());
        // Jacobian column 0 after changeRefPoint(-p): vel = -z x p_j = 0
        // for the base joint, rot = z. Column 1: vel = -(z x (1,0,0)).
        let jac = a.get_jq(0);
        assert!((jac.get(5, 0) - 1.0).abs() < 1e-12);
        assert!((jac.get(1, 1) + 1.0).abs() < 1e-12);
    }
    #[test]
    fn segment_and_relative_frame() {
        let mut a = two_link();
        let (joint, rest, q, _tip) = a.get_segment("fore", 1).unwrap();
        assert_eq!(joint.get_type(), JointType::RotZ);
        assert_eq!((rest, q), (vec![0.0], vec![0.0]));
        assert!(a.get_segment("fore", 0).is_none());
        assert!(a.set_joint_array(&[PI / 2.0, 0.0]));
        let pose = a.get_pose(0);
        assert!(pose.p.x().abs() < 1e-12 && (pose.p.y() - 2.0).abs() < 1e-12);
        let rel = a.get_relative_frame("fore", "upper").unwrap();
        assert!((rel.p.x() - 1.0).abs() < 1e-12);
        assert!(!a.set_joint_array(&[0.0]));
    }
    struct Recorder { locks: Vec<(usize, usize, Vec<f64>)> }
    impl JointLockCallback for Recorder {
        fn lock_joint(&mut self, q_nr: usize, ndof: usize) {
            self.locks.push((q_nr, ndof, Vec::new()));
        }
        fn lock_joint_with_velocity(&mut self, q_nr: usize, ndof: usize,
                                    qdot: &[f64]) {
            self.locks.push((q_nr, ndof, qdot.to_vec()));
        }
    }
    #[test]
    fn limit_lock_integration() {
        let mut a = Armature::new();
        let tip = Frame::new(Rotation::identity(), Vector::new(1.0, 0.0, 0.0));
        a.add_segment("upper", ROOT, Joint::new(JointType::RotZ), &[0.0], tip);
        a.add_segment("fore", "upper", Joint::new(JointType::RotZ), &[0.0], tip);
        assert_eq!(a.add_limit_constraint("upper", 0, -0.5, 0.5), 0);
        assert_eq!(a.add_limit_constraint("upper", 1, -0.5, 0.5), -1);
        a.add_end_effector("fore");
        assert!(a.finalize());
        a.set_joint_velocity(vec![2.0, 0.0]);
        let ts = Timestamp { real_timestep: 1.0, ..Default::default() };
        let mut rec = Recorder { locks: Vec::new() };
        assert!(a.update_joint(&ts, &mut rec));
        assert_eq!(a.newq_kdl[0], 0.5);
        assert_eq!(rec.locks.len(), 1);
        assert!((rec.locks[0].2[0] - 0.5).abs() < 1e-12);
    }
    #[test]
    fn constraint_output_and_parameters() {
        let mut a = Armature::new();
        let tip = Frame::new(Rotation::identity(), Vector::new(1.0, 0.0, 0.0));
        a.add_segment("upper", ROOT, Joint::new(JointType::RotZ), &[0.25], tip);
        assert_eq!(a.add_constraint("upper", None, 0, false, false), 0);
        // Redefinition returns the same index.
        assert_eq!(a.add_constraint("upper", None, 0, false, false), 0);
        a.add_end_effector("upper");
        assert!(a.finalize());
        assert_eq!(a.cq.get(0, 0), 1.0);
        assert!(a.set_control_parameter(0, ID_JOINT_RZ, ACT_VALUE, 0.75, 0.0));
        assert!(a.set_control_parameter(CONSTRAINT_ID_ALL, ID_JOINT,
                                        ACT_ALPHA, 0.5, 0.0));
        assert_eq!(a.wy[0], 0.5);
        assert!(!a.set_control_parameter(9, ID_JOINT, ACT_ALPHA, 0.5, 0.0));
        a.update_control_output(&Timestamp::default());
        // ydot = 0 + feedback 20 * (0.75 - 0.25) = 10.
        assert!((a.ydot[0] - 10.0).abs() < 1e-12);
    }
    #[test]
    fn xz_rot_round_trip() {
        let r = rot_from_vector(&Vector::new(0.3, 0.0, -0.2));
        let xz = get_xz_rot(&r);
        assert!((xz[0] - 0.3).abs() < 1e-12);
        assert!((xz[1] + 0.2).abs() < 1e-12);
    }
}
