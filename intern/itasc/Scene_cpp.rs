//! Rust port of upstream Blender file `intern/itasc/Scene.cpp`.
//! Upstream commit: 7d892b4e. Scene assembly A=Cq-Cf*Jf^-1*Jq, substepping, joint-lock resolve.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/Scene.cpp";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 645;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: ControlledObject/ConstraintSet/Solver as callback stand-ins; Eigen SVD via Jacobi stand-in";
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneParam { MinTimestep = 0, MaxTimestep = 1 }
pub const SCENE_PARAM_COUNT: usize = 2;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Range { pub start: usize, pub count: usize }
impl Range {
    pub fn new(start: usize, count: usize) -> Self { Self { start, count } }
    pub fn end(&self) -> usize { self.start + self.count }
}
/// Object bookkeeping: ranges into the global q / constraint / Xu vectors.
#[derive(Clone, Debug)]
pub struct ObjectStruct {
    pub name: String,
    pub controlled: bool,
    pub base_name: Option<String>,
    pub base_frame_index: usize,
    pub constraint_range: Range,
    pub joint_range: Range,
    pub coordinate_range: Range,
}
#[derive(Clone, Debug)]
pub struct ConstraintSetStruct {
    pub name: String,
    pub object1: String, pub object2: String,
    pub ee1_index: usize, pub ee2_index: usize,
    pub constraint_range: Range,
    pub feature_range: Range,
}

use std::collections::BTreeMap;

/// Per-object data the scene pulls each step (stand-in for the
/// ControlledObject/UncontrolledObject virtual surface).
#[derive(Clone, Debug, Default)]
pub struct SceneObject {
    pub controlled: bool,
    pub nr_coordinates: usize,
    pub nr_constraints: usize,
    pub base_is_world: bool,
    pub base_nr_coordinates: usize,
    pub base_frame_index: i32,
    pub poses: Vec<Frame>,
    pub base_poses: Vec<Frame>,
    pub updated: bool,
    pub control_output: Vec<f64>,
    pub wy: Vec<f64>,
    pub wq: Matrix,
    pub cq: Matrix,
    pub xudot: Vec<f64>,
    pub ju: Vec<Matrix>,
    pub jq: Vec<Matrix>,
    pub joint_velocity: Vec<f64>,
    pub max_timestep: f64,
    /// (q_nr, ndof, qdot) joints locked during updateJoint.
    pub locked: Vec<(usize, usize, Vec<f64>)>,
}
#[derive(Clone, Debug, Default)]
pub struct SceneConstraint {
    pub nr_constraints: usize,
    pub cf: Matrix,
    pub jf: Matrix,
    pub control_output: Vec<f64>,
    pub wy: Vec<f64>,
    pub external_pose: Frame,
    pub joint_velocity: [f64; 6],
    pub substep: bool,
    pub max_timestep: f64,
}
pub trait SceneSolver {
    fn init(&mut self, nq: usize, nc: usize, gc: &[bool]) -> bool;
    fn solve(&mut self, a: &Matrix, wy: &[f64], ydot: &[f64], wq: &Matrix,
             qdot: &mut [f64], nlcoef: &mut f64) -> bool;
}

pub struct Scene {
    pub a: Matrix, pub b: Matrix, pub a_temp: Matrix, pub wq: Matrix,
    pub jf: Matrix, pub jq: Matrix, pub ju: Matrix,
    pub cf: Matrix, pub cq: Matrix, pub jf_inv: Matrix,
    pub wy: Vec<f64>, pub ydot: Vec<f64>, pub qdot: Vec<f64>, pub xdot: Vec<f64>,
    pub min_step: f64, pub max_step: f64,
    pub nc_total: usize, pub nq_total: usize, pub nu_total: usize, pub nsets: usize,
    pub ytask: Vec<bool>,
    pub objects: BTreeMap<String, ObjectStruct>,
    pub constraints: BTreeMap<String, ConstraintSetStruct>,
    pub solver: Option<Box<dyn SceneSolver>>,
    pub has_cache: bool,
}
impl Scene {
    pub fn new() -> Self {
        Self { a: Matrix::default(), b: Matrix::default(), a_temp: Matrix::default(),
               wq: Matrix::default(), jf: Matrix::default(), jq: Matrix::default(),
               ju: Matrix::default(), cf: Matrix::default(), cq: Matrix::default(),
               jf_inv: Matrix::default(), wy: Vec::new(), ydot: Vec::new(),
               qdot: Vec::new(), xdot: Vec::new(),
               min_step: 0.01, max_step: 0.06,
               nc_total: 0, nq_total: 0, nu_total: 0, nsets: 0,
               ytask: Vec::new(), objects: BTreeMap::new(),
               constraints: BTreeMap::new(), solver: None, has_cache: false } }
    pub fn set_param(&mut self, param: SceneParam, value: f64) -> bool {
        match param {
            SceneParam::MinTimestep => { self.min_step = value; true }
            SceneParam::MaxTimestep => { self.max_step = value; true }
        } }
    pub fn add_object(&mut self, name: &str, obj: &SceneObject,
                      base_name: Option<&str>) -> bool {
        if obj.controlled {
            if obj.base_frame_index < 0 { return false; }
            let coordinate_range = if obj.base_nr_coordinates == 0 {
                Range::new(0, 0)
            } else {
                // Base must already be in the scene.
                match base_name.and_then(|b| self.objects.get(b)) {
                    Some(base) => base.coordinate_range,
                    None => return false,
                }
            };
            let entry = ObjectStruct {
                name: name.to_string(), controlled: true,
                base_name: base_name.map(|s| s.to_string()),
                base_frame_index: obj.base_frame_index as usize,
                constraint_range: Range::new(self.nc_total, obj.nr_constraints),
                joint_range: Range::new(self.nq_total, obj.nr_coordinates),
                coordinate_range };
            if self.objects.insert(name.to_string(), entry).is_some() {
                return false; }
            self.nq_total += obj.nr_coordinates;
            self.nc_total += obj.nr_constraints;
            true
        } else {
            if !obj.base_is_world { return false; }
            let entry = ObjectStruct {
                name: name.to_string(), controlled: false,
                base_name: base_name.map(|s| s.to_string()),
                base_frame_index: 0,
                constraint_range: Range::new(0, 0),
                joint_range: Range::new(0, 0),
                coordinate_range: Range::new(self.nu_total, obj.nr_coordinates) };
            if self.objects.insert(name.to_string(), entry).is_some() {
                return false; }
            self.nu_total += obj.nr_coordinates;
            true
        }
    }
    pub fn add_constraint_set(&mut self, name: &str, nr_constraints: usize,
                              object1: &str, object2: &str,
                              ee1_index: i32, ee2_index: i32) -> bool {
        if !self.objects.contains_key(object1)
            || !self.objects.contains_key(object2) { return false; }
        if ee1_index < 0 || ee2_index < 0 { return false; }
        let entry = ConstraintSetStruct {
            name: name.to_string(),
            object1: object1.to_string(), object2: object2.to_string(),
            ee1_index: ee1_index as usize, ee2_index: ee2_index as usize,
            constraint_range: Range::new(self.nc_total, nr_constraints),
            feature_range: Range::new(6 * self.nsets, 6) };
        if self.constraints.insert(name.to_string(), entry).is_some() {
            return false; }
        self.nc_total += nr_constraints;
        self.nsets += 1;
        true
    }
    pub fn add_solver(&mut self, solver: Box<dyn SceneSolver>) -> bool {
        if self.solver.is_some() { false }
        else { self.solver = Some(solver); true } }
    pub fn add_cache(&mut self) -> bool {
        if self.has_cache { false } else { self.has_cache = true; true } }

    pub fn initialize(&mut self, objects: &BTreeMap<String, SceneObject>,
                      constraints: &mut BTreeMap<String, SceneConstraint>) -> bool {
        if self.nc_total == 0 || self.nq_total == 0 || self.nsets == 0 {
            return false; }
        self.a = Matrix::zero(self.nc_total, self.nq_total);
        if self.nu_total > 0 {
            self.b = Matrix::zero(self.nc_total, self.nu_total);
            self.xdot = vec![0.0; self.nu_total];
            self.ju = Matrix::zero(6 * self.nsets, self.nu_total);
        }
        self.a_temp = Matrix::zero(self.nc_total, 6 * self.nsets);
        self.ydot = vec![0.0; self.nc_total];
        self.qdot = vec![0.0; self.nq_total];
        self.wq = Matrix::zero(self.nq_total, self.nq_total);
        self.wy = vec![0.0; self.nc_total];
        self.jq = Matrix::zero(6 * self.nsets, self.nq_total);
        self.jf = Matrix::zero(6 * self.nsets, 6 * self.nsets);
        self.jf_inv = self.jf.clone();
        self.cf = Matrix::zero(self.nc_total, 6 * self.nsets);
        self.cq = Matrix::zero(self.nc_total, self.nq_total);
        let object_entries: Vec<(String, ObjectStruct)> = self.objects.iter()
            .map(|(k, v)| (k.clone(), v.clone())).collect();
        for (name, os) in object_entries.iter() {
            if os.constraint_range.count > 0 {
                if let Some(obj) = objects.get(name) {
                    copy_block(&mut self.cq, os.constraint_range, os.joint_range, &obj.cq);
                } }
        }
        self.ytask = vec![false; self.nc_total];
        let mut toggle = true;
        let mut count = 0usize;
        let mut result = true;
        let constraint_entries: Vec<(String, ConstraintSetStruct)> =
            self.constraints.iter()
            .map(|(k, v)| (k.clone(), v.clone())).collect();
        for (name, cs) in constraint_entries.iter() {
            if let Some(task) = constraints.get_mut(name) {
                task.external_pose = self.constraint_pose(cs, objects);
                copy_block(&mut self.cf, cs.constraint_range, cs.feature_range, &task.cf);
            }
            for _ in 0..cs.constraint_range.count {
                if count < self.ytask.len() { self.ytask[count] = toggle; }
                count += 1;
            }
            toggle = !toggle;
        }
        match self.solver.as_mut() {
            Some(solver) => { solver.init(self.nq_total, self.nc_total, &self.ytask); }
            None => return false,
        }
        result
    }
    /// (base1*ee1)^-1 * (base2*ee2).
    pub fn constraint_pose(&self, cs: &ConstraintSetStruct,
                           objects: &BTreeMap<String, SceneObject>) -> Frame {
        let pose_of = |name: &str, ee: usize| -> Frame {
            match objects.get(name) {
                Some(o) => {
                    let base = o.base_poses.first().cloned().unwrap_or_default();
                    let tip = o.poses.get(ee).cloned().unwrap_or_default();
                    base * tip }
                None => Frame::identity(),
            } };
        pose_of(&cs.object1, cs.ee1_index).inverse()
            * pose_of(&cs.object2, cs.ee2_index)
    }
    pub fn update(&mut self, timestamp: f64, timestep: f64,
                  num_substep_in: u32, reiterate: bool, cache: bool,
                  interpolate: bool,
                  objects: &mut BTreeMap<String, SceneObject>,
                  constraints: &mut BTreeMap<String, SceneConstraint>) -> bool {
        if timestamp < EPSILON || timestep < 0.0 { return false; }
        let mut ts = Timestamp {
            real_timestamp: timestamp, real_timestep: timestep,
            cache_timestamp: (timestamp * 1000.0 + 0.5) as u32,
            substep: false, reiterate, interpolate, cache };
        let autosubstep = num_substep_in == 0;
        let mut numsubstep = if num_substep_in < 1 { 1 } else { num_substep_in };
        let mut timesubstep = timestep / numsubstep as f64;
        let mut timeleft = timestep;
        if timeleft == 0.0 {
            // Cache-only request: upstream pushes object/constraint caches.
            return true;
        }
        let mut nlcoef = 0.0f64;
        while numsubstep > 0 {
            // Gather controlled outputs / uncontrolled velocities.
            let object_entries: Vec<(String, ObjectStruct)> = self.objects.iter()
                .map(|(k, v)| (k.clone(), v.clone())).collect();
            let constraint_entries: Vec<(String, ConstraintSetStruct)> =
                self.constraints.iter()
                .map(|(k, v)| (k.clone(), v.clone())).collect();
            for (name, os) in object_entries.iter() {
                if let Some(obj) = objects.get(name) {
                    if os.controlled {
                        copy_vec(&mut self.ydot, os.constraint_range, &obj.control_output);
                        copy_vec(&mut self.wy, os.constraint_range, &obj.wy);
                        copy_block(&mut self.wq, os.joint_range, os.joint_range, &obj.wq);
                    } else if obj.nr_coordinates != 0 && !ts.substep {
                        copy_vec(&mut self.xdot, os.coordinate_range, &obj.xudot);
                    }
                } }
            // Constraint sets: Jf (world base), its SVD pseudo-inverse, Jq/Ju.
            for (name, cs) in constraint_entries.iter() {
                let ob1 = self.objects.get(&cs.object1).cloned();
                let ob2 = self.objects.get(&cs.object2).cloned();
                let (ob1, ob2) = match (ob1, ob2) { (Some(a), Some(b)) => (a, b),
                                                     _ => continue };
                if let Some(task) = constraints.get_mut(name) {
                    let moved = [objects.get(&cs.object1), objects.get(&cs.object2)]
                        .iter().any(|o| o.map(|x| x.updated).unwrap_or(false));
                    if moved {
                        task.external_pose = self.constraint_pose(cs, objects);
                    }
                    copy_vec(&mut self.ydot, cs.constraint_range, &task.control_output);
                    if !ts.substep || task.substep {
                        copy_vec(&mut self.wy, cs.constraint_range, &task.wy);
                    }
                    copy_block(&mut self.jf, cs.feature_range, cs.feature_range, &task.jf);
                }
                // changeBase(Jf block, base1*ee1 pose)
                let base_pose = {
                    let o = objects.get(&cs.object1);
                    match o { Some(o) => o.base_poses.first().cloned().unwrap_or_default()
                                  * o.poses.get(cs.ee1_index).cloned().unwrap_or_default(),
                              None => Frame::identity() } };
                change_base_block(&mut self.jf, cs.feature_range, &base_pose);
                // Jf_inv block = V * diag(1/S) * U^T, zeroing S < epsilon.
                let jf_block = block(&self.jf, cs.feature_range, cs.feature_range);
                let (u, svals, v) = svd(&jf_block);
                let mut scaled_u = u.clone();
                for i in 0..6.min(svals.len()) {
                    for r in 0..6 {
                        let x = if svals[i] < EPSILON { 0.0 }
                                else { u.get(r, i) / svals[i] };
                        scaled_u.set(r, i, x);
                    } }
                let inv = v.mul(&scaled_u.transpose());
                copy_block(&mut self.jf_inv, cs.feature_range, cs.feature_range, &inv);
                // Jq / Ju for both objects (object2 negated: reversed loop).
                self.fill_jacobians(cs, &ob1, true, objects);
                self.fill_jacobians(cs, &ob2, false, objects);
            }
            // A = Cq - Cf*Jf_inv*Jq ; ydot += Cf*Jf_inv*Ju*xdot
            self.a_temp = self.cf.mul(&self.jf_inv);
            let at_jq = self.a_temp.mul(&self.jq);
            for i in 0..self.a.rows { for j in 0..self.a.cols {
                self.a.set(i, j, self.cq.get(i, j) - at_jq.get(i, j)); } }
            if self.nu_total > 0 {
                self.b = self.a_temp.mul(&self.ju);
                let bx = self.b.mul_vec(&self.xdot);
                for i in 0..self.ydot.len() { self.ydot[i] += bx[i]; }
            }
            if !self.solve_once(&mut nlcoef) { return false; }
            self.distribute_qdot(objects);
            // Constraint joint velocity from -external twist via Jf_inv.
            for (name, cs) in constraint_entries.iter() {
                let mut external_vel = [0.0f64; 6];
                for ob_name in [&cs.object1, &cs.object2] {
                    if let Some(os) = self.objects.get(ob_name) {
                        accumulate(&self.jq, cs.feature_range, os.joint_range,
                                   &self.qdot, &mut external_vel);
                        accumulate(&self.ju, cs.feature_range, os.coordinate_range,
                                   &self.xdot, &mut external_vel);
                    } }
                let inv = block(&self.jf_inv, cs.feature_range, cs.feature_range);
                let neg: Vec<f64> = external_vel.iter().map(|x| -x).collect();
                let est = inv.mul_vec(&neg);
                if let Some(task) = constraints.get_mut(name) {
                    task.joint_velocity.copy_from_slice(&est[..6]);
                } }
            if autosubstep {
                timesubstep = timeleft;
                let mut maxsubstep = nlcoef * self.max_step;
                if maxsubstep < self.min_step { maxsubstep = self.min_step; }
                if timesubstep > maxsubstep { timesubstep = maxsubstep; }
                for obj in objects.values() {
                    if obj.controlled && obj.max_timestep > 0.0
                        && obj.max_timestep < timesubstep {
                        timesubstep = obj.max_timestep; } }
                for task in constraints.values() {
                    if task.max_timestep > 0.0 && task.max_timestep < timesubstep {
                        timesubstep = task.max_timestep; } }
                // Even divisors of the timestep for regularity.
                maxsubstep = 2.0 * (timestep / 2.0 / timesubstep - 0.66666).floor();
                timesubstep = if maxsubstep < 0.0 { timestep }
                              else { timestep / (2.0 + maxsubstep) };
                if timesubstep >= timeleft - (self.min_step / 2.0) {
                    timesubstep = timeleft;
                    numsubstep = 1;
                    timeleft = 0.0;
                } else {
                    numsubstep = 2;
                    timeleft -= timesubstep;
                }
            }
            ts.substep = numsubstep > 1;
            ts.real_timestep = timesubstep;
            // Joint-lock loop: locked joints zero their Wq rows, ydot is
            // corrected by -A.col*qdot, and the solver reruns.
            loop {
                let mut locked_any = false;
                for (name, os) in object_entries.iter() {
                    if !os.controlled { continue; }
                    if let Some(obj) = objects.get(name) {
                        for (q_nr, ndof, qdot_locked) in obj.locked.iter() {
                            let q0 = q_nr + os.joint_range.start;
                            for r in 0..*ndof {
                                for c in os.joint_range.start..os.joint_range.end() {
                                    self.wq.set(q0 + r, c, 0.0);
                                }
                                for i in 0..self.ydot.len() {
                                    self.ydot[i] -= self.a.get(i, q0 + r)
                                        * qdot_locked.get(r).cloned().unwrap_or(0.0);
                                } }
                            locked_any = true;
                        } } }
                if !locked_any { break; }
                if !self.solve_once(&mut nlcoef) { return false; }
                self.distribute_qdot(objects);
                // Stand-in objects report locks once; clear to terminate.
                for obj in objects.values_mut() { obj.locked.clear(); }
            }
            for obj in objects.values_mut() { obj.updated = false; }
            numsubstep -= 1;
        }
        true
    }
    fn solve_once(&mut self, nlcoef: &mut f64) -> bool {
        match self.solver.as_mut() {
            Some(solver) => solver.solve(&self.a, &self.wy, &self.ydot,
                                         &self.wq, &mut self.qdot, nlcoef),
            None => false,
        } }
    fn distribute_qdot(&self, objects: &mut BTreeMap<String, SceneObject>) {
        for (name, os) in self.objects.iter() {
            if os.controlled {
                if let Some(obj) = objects.get_mut(name) {
                    obj.joint_velocity =
                        self.qdot[os.joint_range.start..os.joint_range.end()].to_vec();
                } } } }
    fn fill_jacobians(&mut self, cs: &ConstraintSetStruct, os: &ObjectStruct,
                      first: bool,
                      objects: &BTreeMap<String, SceneObject>) {
        let obj = match objects.get(&os.name) { Some(o) => o, None => return };
        let ee = if first { cs.ee1_index } else { cs.ee2_index };
        if os.controlled {
            if let Some(jq) = obj.jq.get(ee) {
                let sign = if first { 1.0 } else { -1.0 };
                let mut block_m = jq.clone();
                if sign < 0.0 {
                    for v in block_m.data.iter_mut() { *v = -*v; } }
                let base = obj.base_poses.first().cloned().unwrap_or_default();
                change_base_matrix(&mut block_m, &base);
                if !first && cs.object1 == cs.object2 {
                    add_block(&mut self.jq, cs.feature_range, os.joint_range, &block_m);
                } else {
                    copy_block(&mut self.jq, cs.feature_range, os.joint_range, &block_m);
                } }
            if obj.base_nr_coordinates != 0 {
                if let Some(ju) = obj.ju.get(os.base_frame_index) {
                    if first {
                        copy_block(&mut self.ju, cs.feature_range,
                                   os.coordinate_range, ju);
                    } else {
                        add_block_scaled(&mut self.ju, cs.feature_range,
                                         os.coordinate_range, ju, -1.0);
                    } } }
        } else if obj.nr_coordinates != 0 {
            if let Some(ju) = obj.ju.get(ee) {
                if first {
                    copy_block(&mut self.ju, cs.feature_range, os.coordinate_range, ju);
                } else {
                    add_block_scaled(&mut self.ju, cs.feature_range,
                                     os.coordinate_range, ju, -1.0);
                } } }
    }
}
pub fn copy_vec(dst: &mut [f64], r: Range, src: &[f64]) {
    for i in 0..r.count.min(src.len()) {
        if r.start + i < dst.len() { dst[r.start + i] = src[i]; } } }
pub fn block(m: &Matrix, r: Range, c: Range) -> Matrix {
    let mut out = Matrix::zero(r.count, c.count);
    for i in 0..r.count { for j in 0..c.count {
        out.set(i, j, m.get(r.start+i, c.start+j)); } }
    out }
pub fn copy_block(dst: &mut Matrix, r: Range, c: Range, src: &Matrix) {
    for i in 0..r.count.min(src.rows) { for j in 0..c.count.min(src.cols) {
        dst.set(r.start+i, c.start+j, src.get(i, j)); } } }
pub fn add_block(dst: &mut Matrix, r: Range, c: Range, src: &Matrix) {
    add_block_scaled(dst, r, c, src, 1.0); }
pub fn add_block_scaled(dst: &mut Matrix, r: Range, c: Range, src: &Matrix, s: f64) {
    for i in 0..r.count.min(src.rows) { for j in 0..c.count.min(src.cols) {
        let v = dst.get(r.start+i, c.start+j) + s * src.get(i, j);
        dst.set(r.start+i, c.start+j, v); } } }
pub fn accumulate(m: &Matrix, rows: Range, cols: Range, v: &[f64], out: &mut [f64; 6]) {
    if cols.count == 0 { return; }
    for i in 0..6.min(rows.count) {
        let mut sum = 0.0;
        for j in 0..cols.count {
            sum += m.get(rows.start+i, cols.start+j)
                * v.get(cols.start+j).cloned().unwrap_or(0.0);
        }
        out[i] += sum;
    } }
pub fn change_base_matrix(j: &mut Matrix, t: &Frame) {
    if j.rows != 6 { return; }
    for col in 0..j.cols {
        let mut tw = Twist::zero();
        for i in 0..6 { tw.set(i, j.get(i, col)); }
        let out = t.apply_twist(&tw);
        for i in 0..6 { j.set(i, col, out.get(i)); }
    } }
pub fn change_base_block(m: &mut Matrix, r: Range, t: &Frame) {
    let mut b = block(m, r, r);
    change_base_matrix(&mut b, t);
    copy_block(m, r, r, &b);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults_and_params() {
        let mut s = Scene::new();
        assert_eq!(s.min_step, 0.01);
        assert_eq!(s.max_step, 0.06);
        assert!(s.set_param(SceneParam::MinTimestep, 0.02));
        assert_eq!(s.min_step, 0.02);
    }
    #[test] fn add_object_ranges() {
        let mut s = Scene::new();
        let mut obj = SceneObject::default();
        obj.controlled = true; obj.nr_coordinates = 3;
        obj.nr_constraints = 1; obj.base_frame_index = 0;
        assert!(s.add_object("arm", &obj, None));
        assert_eq!(s.nq_total, 3); assert_eq!(s.nc_total, 1);
        assert!(!s.add_object("arm", &obj, None));
    }
}
