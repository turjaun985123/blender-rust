//! Rust port of upstream Blender file `intern/itasc/Armature.hpp`.
//! Upstream commit: 7d892b4e. Armature declaration: effector/joint-constraint/joint records, IDs, tree state.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/Armature.hpp";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 140;
/// Conversion status of this file.
pub const STATUS: &str = "written";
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
/// Sentinel selecting every constraint (ControlledObject.hpp).
pub const CONSTRAINT_ID_ALL: u32 = u32::MAX;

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
    pub fn is_rotation(&self) -> bool {
        matches!(self, JointType::RotX | JointType::RotY | JointType::RotZ
                 | JointType::Sphere | JointType::Swing)
    }
}

/// A KDL joint: type plus scale/offset applied to its coordinate.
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
}

/// One tree segment: joint, frame to tip, parent segment name and
/// first joint-coordinate index (`q_nr`).
#[derive(Clone, Debug)]
pub struct Segment {
    pub name: String,
    pub parent_name: String,
    pub joint: Joint,
    pub frame_to_tip: Frame,
    pub q_nr: usize,
}

/// Constraint value IDs for joint constraints. Translation IDs reuse
/// the rotation numbers upstream.
pub const ID_JOINT: u32 = 1;
pub const ID_JOINT_RX: u32 = 2;
pub const ID_JOINT_RY: u32 = 3;
pub const ID_JOINT_RZ: u32 = 4;
pub const ID_JOINT_TX: u32 = 2;
pub const ID_JOINT_TY: u32 = 3;
pub const ID_JOINT_TZ: u32 = 4;

/// Root segment name of the kinematic tree.
pub const ROOT: &str = "root";
/// Defaults stamped on every joint-constraint value group.
pub const JOINT_CONSTRAINT_FEEDBACK: f64 = 20.0;
pub const JOINT_CONSTRAINT_TOLERANCE: f64 = 1.0;

/// An end effector with current and previous pose.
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

/// A general constraint on one segment's joint: up to 3 values
/// (sphere), first output index `y_nr`, callback and its parameter.
#[derive(Clone, Debug)]
pub struct JointConstraint {
    pub segment_name: String,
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
    /// IDs and `v_nr` follow the joint type: 1 for single-axis,
    /// RX/RZ for swing, RX/RY/RZ for sphere, 0 for a fixed joint.
    pub fn new(segment_name: &str, q_nr: usize, joint_type: JointType,
               y_nr: usize, function: Option<ConstraintCallback>,
               param: u64, free_param: bool, substep: bool) -> Self {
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
        Self { segment_name: segment_name.to_string(), q_nr, joint_type,
               value, values, function, v_nr: ids.len(), y_nr,
               param, free_param, substep }
    }
}

/// Per-coordinate joint bookkeeping: type, dof count of its joint,
/// limit use, lock state, rest position and limits.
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

/// Armature declaration: kinematic tree segments, joint arrays,
/// effectors, joint constraints and cache-channel state.
#[derive(Clone, Debug)]
pub struct Armature {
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
    pub armlength: f64,
    pub effectors: Vec<Effector>,
    pub constraints: Vec<JointConstraint>,
    pub joints: Vec<JointStruct>,
}
impl Default for Armature {
    fn default() -> Self { Self::new() }
}
impl Armature {
    pub fn new() -> Self {
        Self { segments: Vec::new(), njoint: 0, nconstraint: 0,
               noutput: 0, neffector: 0, finalized: false,
               has_cache: false, q_cch: -1, q_cts: 0, y_cch: -1,
               q_kdl: Vec::new(), oldq_kdl: Vec::new(),
               newq_kdl: Vec::new(), qdot_kdl: Vec::new(),
               armlength: 0.0, effectors: Vec::new(),
               constraints: Vec::new(), joints: Vec::new() }
    }
    pub fn get_arm_length(&self) -> f64 { self.armlength }
}

/// Operations declared for Armature (implemented in Armature.cpp).
pub trait ArmatureOps {
    fn add_segment(&mut self, segment_name: &str, hook_name: &str,
                   joint: Joint, q_rest: &[f64], f_tip: Frame) -> bool;
    fn add_constraint(&mut self, segment_name: &str,
                      function: Option<ConstraintCallback>, param: u64,
                      free_param: bool, substep: bool) -> i32;
    fn add_limit_constraint(&mut self, segment_name: &str, dof: usize,
                            min: f64, max: f64) -> i32;
    fn get_max_joint_change(&self) -> f64;
    fn get_max_end_effector_change(&self) -> f64;
    fn finalize(&mut self) -> bool;
    fn add_end_effector(&mut self, name: &str) -> i32;
    fn get_pose(&self, end_effector: usize) -> Frame;
    fn update_kinematics(&mut self, timestamp: &Timestamp);
    fn push_cache(&mut self, timestamp: &Timestamp);
    fn update_control_output(&mut self, timestamp: &Timestamp);
    fn set_control_parameter(&mut self, constraint_id: u32, value_id: u32,
                             action: u32, value: f64, timestep: f64) -> bool;
    fn init_cache(&mut self, cache_present: bool);
    fn set_joint_array(&mut self, joints: &[f64]) -> bool;
    fn get_joint_array(&self) -> &[f64];
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn joint_ndof_and_ids() {
        assert_eq!(JointType::None.ndof(), 0);
        assert_eq!(JointType::RotX.ndof(), 1);
        assert_eq!(JointType::Swing.ndof(), 2);
        assert_eq!(JointType::Sphere.ndof(), 3);
        assert_eq!((ID_JOINT, ID_JOINT_RX, ID_JOINT_RZ), (1, 2, 4));
        assert_eq!(ID_JOINT_TX, ID_JOINT_RX);
    }
    #[test]
    fn joint_constraint_ids_by_type() {
        let sphere = JointConstraint::new("s", 0, JointType::Sphere, 0,
                                          None, 0, false, false);
        assert_eq!(sphere.v_nr, 3);
        assert_eq!(sphere.value[1].id, ID_JOINT_RY);
        assert_eq!(sphere.values[0].feedback, 20.0);
        assert_eq!(sphere.values[0].tolerance, 1.0);
        let swing = JointConstraint::new("s", 0, JointType::Swing, 0,
                                         None, 0, false, false);
        assert_eq!(swing.v_nr, 2);
        assert_eq!(swing.value[1].id, ID_JOINT_RZ);
        let fixed = JointConstraint::new("s", 0, JointType::None, 0,
                                         None, 0, false, false);
        assert_eq!(fixed.v_nr, 0);
    }
    #[test]
    fn declaration_defaults() {
        let a = Armature::new();
        assert!(!a.finalized);
        assert_eq!((a.q_cch, a.y_cch), (-1, -1));
        assert_eq!(a.get_arm_length(), 0.0);
        let e = Effector::new("hand");
        assert_eq!(e.pose, Frame::identity());
    }
}
