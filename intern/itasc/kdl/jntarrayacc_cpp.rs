//! Rust port of upstream Blender file `intern/itasc/kdl/jntarrayacc.cpp`.
//! Upstream commit: 7d892b4e. JntArrayAcc arithmetic incl. DoubleVel/DoubleAcc factors.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/kdl/jntarrayacc.cpp";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 173;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JointType { RotX, RotY, RotZ, TransX, TransY, TransZ, Sphere, Swing, None }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint {
    pub joint_type: JointType,
    pub scale: f64, pub offset: f64,
    pub inertia: f64, pub damping: f64, pub stiffness: f64,
}
impl Default for Joint {
    fn default() -> Self { Self::new(JointType::None) } }
impl Joint {
    pub fn new(joint_type: JointType) -> Self {
        Self { joint_type, scale: 1.0, offset: 0.0,
               inertia: 0.0, damping: 0.0, stiffness: 0.0 } }
    pub fn with_params(joint_type: JointType, scale: f64, offset: f64,
                       inertia: f64, damping: f64, stiffness: f64) -> Self {
        Self { joint_type, scale, offset, inertia, damping, stiffness } }
    pub fn type_name(&self) -> &'static str {
        match self.joint_type {
            JointType::RotX => "RotX", JointType::RotY => "RotY",
            JointType::RotZ => "RotZ", JointType::TransX => "TransX",
            JointType::TransY => "TransY", JointType::TransZ => "TransZ",
            JointType::Sphere => "Sphere", JointType::Swing => "Swing",
            JointType::None => "None",
        } }
    pub fn nr_dof(&self) -> usize {
        match self.joint_type {
            JointType::Sphere => 3,
            JointType::Swing => 2,
            JointType::None => 0,
            _ => 1,
        } }
    pub fn pose(&self, q: &[f64]) -> Frame {
        match self.joint_type {
            JointType::RotX => Frame::new(
                Rotation::rot_x(self.scale*q[0]+self.offset), Vector::zero()),
            JointType::RotY => Frame::new(
                Rotation::rot_y(self.scale*q[0]+self.offset), Vector::zero()),
            JointType::RotZ => Frame::new(
                Rotation::rot_z(self.scale*q[0]+self.offset), Vector::zero()),
            JointType::TransX => Frame::new(Rotation::identity(),
                Vector::new(self.scale*q[0]+self.offset, 0.0, 0.0)),
            JointType::TransY => Frame::new(Rotation::identity(),
                Vector::new(0.0, self.scale*q[0]+self.offset, 0.0)),
            JointType::TransZ => Frame::new(Rotation::identity(),
                Vector::new(0.0, 0.0, self.scale*q[0]+self.offset)),
            JointType::Sphere => {
                let v = Vector::new(q[0], q[1], q[2]);
                let angle = v.norm();
                if angle < EPSILON { Frame::identity() }
                else { Frame::new(Rotation::rot_axis_angle(&v, angle),
                                  Vector::zero()) } }
            JointType::Swing => {
                let v = Vector::new(q[0], 0.0, q[1]);
                let angle = v.norm();
                if angle < EPSILON { Frame::identity() }
                else { Frame::new(Rotation::rot_axis_angle(&v, angle),
                                  Vector::zero()) } }
            JointType::None => Frame::identity(),
        } }
    pub fn twist(&self, qdot: f64, dof: usize) -> Twist {
        let s = self.scale * qdot;
        let rot = |x: f64, y: f64, z: f64| Twist {
            vel: Vector::zero(), rot: Vector::new(x, y, z) };
        let lin = |x: f64, y: f64, z: f64| Twist {
            vel: Vector::new(x, y, z), rot: Vector::zero() };
        match self.joint_type {
            JointType::RotX => rot(s, 0.0, 0.0),
            JointType::RotY => rot(0.0, s, 0.0),
            JointType::RotZ => rot(0.0, 0.0, s),
            JointType::TransX => lin(s, 0.0, 0.0),
            JointType::TransY => lin(0.0, s, 0.0),
            JointType::TransZ => lin(0.0, 0.0, s),
            JointType::Swing => match dof {
                0 => rot(s, 0.0, 0.0),
                1 => rot(0.0, 0.0, s),
                _ => Twist::zero(),
            },
            JointType::Sphere => match dof {
                0 => rot(s, 0.0, 0.0),
                1 => rot(0.0, s, 0.0),
                2 => rot(0.0, 0.0, s),
                _ => Twist::zero(),
            },
            JointType::None => Twist::zero(),
        } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Inertia { pub data: [[f64; 6]; 6] }
impl Inertia {
    pub fn zero() -> Self { Self::default() }
    pub fn new(m: f64, ixx: f64, iyy: f64, izz: f64,
               ixy: f64, ixz: f64, iyz: f64) -> Self {
        // Index placement reproduced as upstream (note the shifted
        // off-diagonal slots: Ixy at (2,1), Ixz at (3,1), Iyz at (3,2)).
        let mut data = [[0.0; 6]; 6];
        data[0][0] = ixx; data[1][1] = iyy; data[2][2] = izz;
        data[2][1] = ixy; data[1][2] = ixy;
        data[3][1] = ixz; data[1][3] = ixz;
        data[3][2] = iyz; data[2][3] = iyz;
        for i in 0..3 { data[3+i][3+i] = m; }
        Self { data } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Segment {
    pub inertia: Inertia,
    pub joint: Joint,
    pub f_tip: Frame,
}
impl Segment {
    pub fn new(joint: Joint, f_tip: Frame, inertia: Inertia) -> Self {
        Self { inertia, joint, f_tip } }
    pub fn pose(&self, q: &[f64]) -> Frame { self.joint.pose(q) * self.f_tip }
    pub fn twist_q(&self, q: &[f64], qdot: f64, dof: usize) -> Twist {
        self.joint.twist(qdot, dof).ref_point(&self.pose(q).p) }
    pub fn twist_p(&self, p: &Vector, qdot: f64, dof: usize) -> Twist {
        self.joint.twist(qdot, dof).ref_point(p) }
    pub fn twist_frame(&self, f: &Frame, qdot: f64, dof: usize) -> Twist {
        f.m.apply_twist(&self.joint.twist(qdot, dof)).ref_point(&f.p) }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chain {
    pub segments: Vec<Segment>,
    pub nr_of_joints: usize,
}
impl Chain {
    pub fn new() -> Self { Self::default() }
    pub fn add_segment(&mut self, segment: Segment) {
        self.nr_of_joints += segment.joint.nr_dof();
        self.segments.push(segment);
    }
    pub fn add_chain(&mut self, chain: &Chain) {
        for s in chain.segments.iter() { self.add_segment(*s); } }
    pub fn nr_of_segments(&self) -> usize { self.segments.len() }
    pub fn get_segment(&self, nr: usize) -> &Segment { &self.segments[nr] }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JntArray { pub data: Vec<f64> }
impl JntArray {
    pub fn new(size: usize) -> Self { Self { data: vec![0.0; size] } }
    pub fn resize(&mut self, new_size: usize) { self.data.resize(new_size, 0.0); }
    pub fn rows(&self) -> usize { self.data.len() }
    pub fn columns(&self) -> usize { 0 } // upstream returns 0
}
#[derive(Clone, Debug, PartialEq)]
pub struct Jacobian {
    pub size: usize,
    pub nr_blocks: usize,
    pub twists: Vec<Twist>,
}
impl Jacobian {
    pub fn new(size: usize, nr_blocks: usize) -> Self {
        Self { size, nr_blocks, twists: vec![Twist::zero(); size * nr_blocks] } }
    pub fn rows(&self) -> usize { 6 * self.nr_blocks }
    pub fn columns(&self) -> usize { self.size }
    pub fn get(&self, i: usize, j: usize) -> f64 {
        self.twists[j + 6 * (i / 6)].get(i % 6) // upstream literal 6, not size }
    pub fn set(&mut self, i: usize, j: usize, v: f64) {
        let idx = j + 6 * (i / 6); // upstream literal 6, not size
        self.twists[idx].set(i % 6, v); }
    pub fn set_to_zero(&mut self) {
        for t in self.twists.iter_mut() { *t = Twist::zero(); } }
}
pub fn change_ref_point(src: &Jacobian, base_ab: &Vector, dest: &mut Jacobian) {
    assert_eq!(src.size, dest.size);
    assert_eq!(src.nr_blocks, dest.nr_blocks);
    for i in 0..src.twists.len() {
        dest.twists[i] = src.twists[i].ref_point(base_ab); } }
pub fn change_base_jac(src: &Jacobian, rot: &Rotation, dest: &mut Jacobian) {
    assert_eq!(src.size, dest.size);
    assert_eq!(src.nr_blocks, dest.nr_blocks);
    for i in 0..src.twists.len() {
        dest.twists[i] = rot.apply_twist(&src.twists[i]); } }
pub fn change_ref_frame(src: &Jacobian, frame: &Frame, dest: &mut Jacobian) {
    assert_eq!(src.size, dest.size);
    assert_eq!(src.nr_blocks, dest.nr_blocks);
    for i in 0..src.twists.len() {
        dest.twists[i] = frame.apply_twist(&src.twists[i]); } }

pub fn add_jnt(a: &JntArray, b: &JntArray, dest: &mut JntArray) {
    assert_eq!(a.rows(), b.rows()); assert_eq!(a.rows(), dest.rows());
    for i in 0..a.rows() { dest.data[i] = a.data[i] + b.data[i]; } }
pub fn subtract_jnt(a: &JntArray, b: &JntArray, dest: &mut JntArray) {
    assert_eq!(a.rows(), b.rows()); assert_eq!(a.rows(), dest.rows());
    for i in 0..a.rows() { dest.data[i] = a.data[i] - b.data[i]; } }
pub fn multiply_jnt(a: &JntArray, factor: f64, dest: &mut JntArray) {
    assert_eq!(a.rows(), dest.rows());
    for i in 0..a.rows() { dest.data[i] = a.data[i] * factor; } }
pub fn divide_jnt(a: &JntArray, factor: f64, dest: &mut JntArray) {
    assert_eq!(a.rows(), dest.rows());
    for i in 0..a.rows() { dest.data[i] = a.data[i] / factor; } }
pub fn set_to_zero_jnt(a: &mut JntArray) {
    for v in a.data.iter_mut() { *v = 0.0; } }
pub fn equal_jnt(a: &JntArray, b: &JntArray, eps: f64) -> bool {
    a.rows() == b.rows()
        && (0..a.rows()).all(|i| equal(a.data[i], b.data[i], eps)) }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoubleVel { pub t: f64, pub grad: f64 }
impl DoubleVel {
    pub fn new(t: f64, grad: f64) -> Self { Self { t, grad } }
    pub fn value(&self) -> f64 { self.t }
    pub fn deriv(&self) -> f64 { self.grad }
}
impl std::ops::Add for DoubleVel { type Output=DoubleVel;
    fn add(self,o:DoubleVel)->DoubleVel{ DoubleVel::new(self.t+o.t, self.grad+o.grad) } }
impl std::ops::Sub for DoubleVel { type Output=DoubleVel;
    fn sub(self,o:DoubleVel)->DoubleVel{ DoubleVel::new(self.t-o.t, self.grad-o.grad) } }
impl std::ops::Mul for DoubleVel { type Output=DoubleVel;
    fn mul(self,o:DoubleVel)->DoubleVel{
        DoubleVel::new(self.t*o.t, o.t*self.grad + self.t*o.grad) } }
impl std::ops::Div for DoubleVel { type Output=DoubleVel;
    fn div(self,o:DoubleVel)->DoubleVel{
        DoubleVel::new(self.t/o.t,
            (self.grad*o.t - self.t*o.grad) / (o.t*o.t)) } }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoubleAcc { pub t: f64, pub d: f64, pub dd: f64 }
impl DoubleAcc {
    pub fn new(t: f64, d: f64, dd: f64) -> Self { Self { t, d, dd } }
    pub fn value(&self) -> f64 { self.t }
    pub fn deriv(&self) -> f64 { self.d }
    pub fn dderiv(&self) -> f64 { self.dd }
}
impl std::ops::Add for DoubleAcc { type Output=DoubleAcc;
    fn add(self,o:DoubleAcc)->DoubleAcc{
        DoubleAcc::new(self.t+o.t, self.d+o.d, self.dd+o.dd) } }
impl std::ops::Sub for DoubleAcc { type Output=DoubleAcc;
    fn sub(self,o:DoubleAcc)->DoubleAcc{
        DoubleAcc::new(self.t-o.t, self.d-o.d, self.dd-o.dd) } }
impl std::ops::Mul for DoubleAcc { type Output=DoubleAcc;
    fn mul(self,o:DoubleAcc)->DoubleAcc{
        DoubleAcc::new(self.t*o.t, self.t*o.d + self.d*o.t,
                       self.t*o.dd + 2.0*self.d*o.d + self.dd*o.t) } }
impl std::ops::Div for DoubleAcc { type Output=DoubleAcc;
    fn div(self,o:DoubleAcc)->DoubleAcc{
        let t = self.t / o.t;
        let d = (self.d - t*o.d) / o.t;
        let dd = (self.dd - 2.0*d*o.d - t*o.dd) / o.t;
        DoubleAcc::new(t, d, dd) } }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct JntArrayVel { pub q: JntArray, pub qdot: JntArray }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JntArrayAcc {
    pub q: JntArray, pub qdot: JntArray, pub qdotdot: JntArray }
impl JntArrayAcc {
    pub fn new(size: usize) -> Self {
        Self { q: JntArray::new(size), qdot: JntArray::new(size),
               qdotdot: JntArray::new(size) } }
    pub fn from_all(q: JntArray, qdot: JntArray, qdotdot: JntArray) -> Self {
        Self { q, qdot, qdotdot } }
    pub fn from_q_qdot(q: JntArray, qdot: JntArray) -> Self {
        let n = q.rows(); Self { q, qdot, qdotdot: JntArray::new(n) } }
    pub fn from_q(q: JntArray) -> Self {
        let n = q.rows();
        Self { q, qdot: JntArray::new(n), qdotdot: JntArray::new(n) } }
    pub fn value(&self) -> JntArray { self.q.clone() }
    pub fn deriv(&self) -> JntArray { self.qdot.clone() }
    pub fn dderiv(&self) -> JntArray { self.qdotdot.clone() }
}
pub fn add_acc(a: &JntArrayAcc, b: &JntArrayAcc, dest: &mut JntArrayAcc) {
    add_jnt(&a.q, &b.q, &mut dest.q);
    add_jnt(&a.qdot, &b.qdot, &mut dest.qdot);
    add_jnt(&a.qdotdot, &b.qdotdot, &mut dest.qdotdot); }
pub fn add_acc_vel(a: &JntArrayAcc, b: &JntArrayVel, dest: &mut JntArrayAcc) {
    add_jnt(&a.q, &b.q, &mut dest.q);
    add_jnt(&a.qdot, &b.qdot, &mut dest.qdot);
    dest.qdotdot = a.qdotdot.clone(); }
pub fn add_acc_q(a: &JntArrayAcc, b: &JntArray, dest: &mut JntArrayAcc) {
    add_jnt(&a.q, b, &mut dest.q);
    dest.qdot = a.qdot.clone();
    dest.qdotdot = a.qdotdot.clone(); }
pub fn subtract_acc(a: &JntArrayAcc, b: &JntArrayAcc, dest: &mut JntArrayAcc) {
    subtract_jnt(&a.q, &b.q, &mut dest.q);
    subtract_jnt(&a.qdot, &b.qdot, &mut dest.qdot);
    subtract_jnt(&a.qdotdot, &b.qdotdot, &mut dest.qdotdot); }
pub fn subtract_acc_vel(a: &JntArrayAcc, b: &JntArrayVel, dest: &mut JntArrayAcc) {
    subtract_jnt(&a.q, &b.q, &mut dest.q);
    subtract_jnt(&a.qdot, &b.qdot, &mut dest.qdot);
    dest.qdotdot = a.qdotdot.clone(); }
pub fn subtract_acc_q(a: &JntArrayAcc, b: &JntArray, dest: &mut JntArrayAcc) {
    subtract_jnt(&a.q, b, &mut dest.q);
    dest.qdot = a.qdot.clone();
    dest.qdotdot = a.qdotdot.clone(); }
pub fn multiply_acc(a: &JntArrayAcc, factor: f64, dest: &mut JntArrayAcc) {
    multiply_jnt(&a.q, factor, &mut dest.q);
    multiply_jnt(&a.qdot, factor, &mut dest.qdot);
    multiply_jnt(&a.qdotdot, factor, &mut dest.qdotdot); }
pub fn multiply_acc_double_vel(a: &JntArrayAcc, f: DoubleVel,
                               dest: &mut JntArrayAcc) {
    for i in 0..a.q.rows() {
        dest.qdotdot.data[i] = a.qdotdot.data[i]*f.t + 2.0*a.qdot.data[i]*f.grad;
        dest.qdot.data[i] = a.qdot.data[i]*f.t + a.q.data[i]*f.grad;
        dest.q.data[i] = a.q.data[i] * f.t;
    } }
pub fn multiply_acc_double_acc(a: &JntArrayAcc, f: DoubleAcc,
                               dest: &mut JntArrayAcc) {
    for i in 0..a.q.rows() {
        dest.qdotdot.data[i] = a.qdotdot.data[i]*f.t
            + 2.0*a.qdot.data[i]*f.d + a.q.data[i]*f.dd;
        dest.qdot.data[i] = a.qdot.data[i]*f.t + a.q.data[i]*f.d;
        dest.q.data[i] = a.q.data[i] * f.t;
    } }
pub fn divide_acc(a: &JntArrayAcc, factor: f64, dest: &mut JntArrayAcc) {
    divide_jnt(&a.q, factor, &mut dest.q);
    divide_jnt(&a.qdot, factor, &mut dest.qdot);
    divide_jnt(&a.qdotdot, factor, &mut dest.qdotdot); }
pub fn divide_acc_double_vel(a: &JntArrayAcc, f: DoubleVel,
                             dest: &mut JntArrayAcc) {
    for i in 0..a.q.rows() {
        let q = a.q.data[i] / f.t;
        let qdot = (a.qdot.data[i] - q*f.grad) / f.t;
        dest.qdotdot.data[i] = (a.qdotdot.data[i] - 2.0*qdot*f.grad) / f.t;
        dest.qdot.data[i] = qdot;
        dest.q.data[i] = q;
    } }
pub fn divide_acc_double_acc(a: &JntArrayAcc, f: DoubleAcc,
                             dest: &mut JntArrayAcc) {
    for i in 0..a.q.rows() {
        let q = a.q.data[i] / f.t;
        let qdot = (a.qdot.data[i] - q*f.d) / f.t;
        dest.qdotdot.data[i] =
            (a.qdotdot.data[i] - 2.0*qdot*f.d - q*f.dd) / f.t;
        dest.qdot.data[i] = qdot;
        dest.q.data[i] = q;
    } }
pub fn set_to_zero_acc(a: &mut JntArrayAcc) {
    set_to_zero_jnt(&mut a.q);
    set_to_zero_jnt(&mut a.qdot);
    set_to_zero_jnt(&mut a.qdotdot); }
pub fn equal_acc(a: &JntArrayAcc, b: &JntArrayAcc, eps: f64) -> bool {
    equal_jnt(&a.q, &b.q, eps) && equal_jnt(&a.qdot, &b.qdot, eps)
        && equal_jnt(&a.qdotdot, &b.qdotdot, eps) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn multiply_double_acc() {
        let mut a = JntArrayAcc::new(1);
        a.q.data = vec![1.0]; a.qdot.data = vec![2.0];
        a.qdotdot.data = vec![3.0];
        let mut d = JntArrayAcc::new(1);
        multiply_acc_double_acc(&a, DoubleAcc::new(4.0, 5.0, 6.0), &mut d);
        assert_eq!(d.q.data, vec![4.0]);
        assert_eq!(d.qdot.data, vec![2.0*4.0 + 1.0*5.0]);
        assert_eq!(d.qdotdot.data, vec![3.0*4.0 + 2.0*2.0*5.0 + 1.0*6.0]);
    }
}
