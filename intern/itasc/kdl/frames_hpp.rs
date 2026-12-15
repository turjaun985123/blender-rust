//! Rust port of upstream Blender file `intern/itasc/kdl/frames.hpp`.
//! Upstream commit: 7d892b4e. Vector/Rotation/Frame/Twist/Wrench/2D types and diff/addDelta.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/kdl/frames.hpp";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1108;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: inline bodies from frames.inl (outside batch) folded in for core ops; OpenGL setValue/getValue omitted";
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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wrench { pub force: Vector, pub torque: Vector }
impl Wrench {
    pub fn zero() -> Self { Self::default() }
    pub fn get(&self, i: usize) -> f64 {
        if i < 3 { self.force.data[i] } else { self.torque.data[i-3] } }
    pub fn ref_point(&self, base_ab: &Vector) -> Wrench {
        Wrench { force: self.force,
                 torque: self.torque + self.force.cross(base_ab) } }
    pub fn reverse_sign(&mut self) {
        self.force = -self.force; self.torque = -self.torque; }
}
impl std::ops::Add for Wrench { type Output=Wrench;
    fn add(self,o:Wrench)->Wrench{ Wrench{force:self.force+o.force, torque:self.torque+o.torque} } }
impl std::ops::Sub for Wrench { type Output=Wrench;
    fn sub(self,o:Wrench)->Wrench{ Wrench{force:self.force-o.force, torque:self.torque-o.torque} } }
impl std::ops::Mul<f64> for Wrench { type Output=Wrench;
    fn mul(self,s:f64)->Wrench{ Wrench{force:self.force*s, torque:self.torque*s} } }
pub fn dot_twist_wrench(t: &Twist, w: &Wrench) -> f64 {
    t.vel.dot(&w.force) + t.rot.dot(&w.torque) }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AccelerationTwist { pub trans: Vector, pub rot: Vector }
impl AccelerationTwist {
    pub fn zero() -> Self { Self::default() }
    pub fn get(&self, i: usize) -> f64 {
        if i < 3 { self.trans.data[i] } else { self.rot.data[i-3] } }
    pub fn ref_point(&self, base_ab: &Vector) -> AccelerationTwist {
        AccelerationTwist { trans: self.trans + self.rot.cross(base_ab),
                            rot: self.rot } }
}

impl Rotation {
    pub fn unit_x(&self) -> Vector {
        Vector::new(self.data[0], self.data[3], self.data[6]) }
    pub fn unit_y(&self) -> Vector {
        Vector::new(self.data[1], self.data[4], self.data[7]) }
    pub fn unit_z(&self) -> Vector {
        Vector::new(self.data[2], self.data[5], self.data[8]) }
    pub fn set_unit_x(&mut self, v: &Vector) {
        self.data[0]=v.data[0]; self.data[3]=v.data[1]; self.data[6]=v.data[2]; }
    pub fn set_unit_y(&mut self, v: &Vector) {
        self.data[1]=v.data[0]; self.data[4]=v.data[1]; self.data[7]=v.data[2]; }
    pub fn set_unit_z(&mut self, v: &Vector) {
        self.data[2]=v.data[0]; self.data[5]=v.data[1]; self.data[8]=v.data[2]; }
    pub fn do_rot_x(&mut self, angle: f64) { *self = *self * Rotation::rot_x(angle); }
    pub fn do_rot_y(&mut self, angle: f64) { *self = *self * Rotation::rot_y(angle); }
    pub fn do_rot_z(&mut self, angle: f64) { *self = *self * Rotation::rot_z(angle); }
    pub fn euler_zyz(alfa: f64, beta: f64, gamma: f64) -> Rotation {
        let (sa,ca)=(alfa.sin(),alfa.cos());
        let (sb,cb)=(beta.sin(),beta.cos());
        let (sg,cg)=(gamma.sin(),gamma.cos());
        Rotation::new(ca*cb*cg-sa*sg, -ca*cb*sg-sa*cg, ca*sb,
                      sa*cb*cg+ca*sg, -sa*cb*sg+ca*cg, sa*sb,
                      -sb*cg,          sb*sg,           cb) }
    pub fn get_euler_zyz(&self) -> (f64,f64,f64) {
        let d=&self.data;
        if d[6].abs() < EPSILON {
            if d[8] > 0.0 { (0.0, 0.0, (-d[1]).atan2(d[0])) }
            else { (0.0, PI, d[1].atan2(-d[0])) }
        } else {
            (d[5].atan2(d[2]),
             (sqr(d[6])+sqr(d[7])).sqrt().atan2(d[8]),
             d[7].atan2(-d[6]))
        } }
    pub fn ortho(&mut self) {
        for col in 0..3 {
            let n = (sqr(self.data[col]) + sqr(self.data[3+col])
                     + sqr(self.data[6+col])).sqrt();
            let s = if n > 1e-10 { 1.0 / n } else { 0.0 };
            self.data[col] *= s; self.data[3+col] *= s; self.data[6+col] *= s;
        } }
    pub fn get_xz_rot(&self) -> Vector2 {
        let mut axis = Vector2::new(self.data[7], -self.data[1]);
        let mut norm = axis.normalize(EPSILON);
        if norm < EPSILON {
            norm = if self.data[4] < 0.0 { PI } else { 0.0 };
        } else {
            norm = self.data[4].acos();
        }
        axis * norm }
    pub fn get_rot_angle(&self, eps: f64) -> (f64, Vector) {
        let d=&self.data;
        let ca = (d[0]+d[4]+d[8]-1.0)/2.0;
        if ca > 1.0 - eps {
            return (0.0, Vector::new(0.0,0.0,1.0));
        }
        if ca < -1.0 + eps {
            let z = ((d[8]+1.0)/2.0).sqrt();
            let x = d[2]/2.0/z;
            let y = d[5]/2.0/z;
            return (PI, Vector::new(x,y,z));
        }
        let angle = ca.acos();
        let sa = angle.sin();
        (angle, Vector::new((d[7]-d[5])/2.0/sa, (d[2]-d[6])/2.0/sa,
                            (d[3]-d[1])/2.0/sa)) }
    pub fn apply_wrench(&self, w: &Wrench) -> Wrench {
        Wrench { force: self.apply(&w.force), torque: self.apply(&w.torque) } }
}
impl Frame {
    pub fn apply_wrench(&self, w: &Wrench) -> Wrench {
        let force = self.m.apply(&w.force);
        Wrench { force, torque: self.m.apply(&w.torque) + self.p.cross(&force) } }
    pub fn inverse_wrench(&self, w: &Wrench) -> Wrench {
        let shifted = Wrench { force: w.force,
            torque: w.torque - self.p.cross(&w.force) };
        self.m.inverse().apply_wrench(&shifted) }
    pub fn get(&self, i: usize, j: usize) -> f64 {
        if i == 3 { if j == 3 { 1.0 } else { 0.0 } }
        else if j == 3 { self.p.data[i] }
        else { self.m.get(i, j) } }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector2 { pub data: [f64; 2] }
impl Vector2 {
    pub fn new(x: f64, y: f64) -> Self { Self { data: [x, y] } }
    pub fn zero() -> Self { Self::default() }
    pub fn norm(&self) -> f64 {
        let (a, b) = (self.data[0].abs(), self.data[1].abs());
        if a >= b {
            if b == 0.0 { 0.0 } else { a * (1.0 + sqr(b/a)).sqrt() }
        } else { b * (1.0 + sqr(a/b)).sqrt() } }
    pub fn normalize(&mut self, eps: f64) -> f64 {
        let v = self.norm();
        if v < eps { *self = Vector2::new(1.0, 0.0); v }
        else { *self = *self / v; v } }
    pub fn reverse_sign(&mut self) { self.data = [-self.data[0], -self.data[1]]; }
    pub fn set_3d_xy(&mut self, v: &Vector) { self.data = [v.data[0], v.data[1]]; }
    pub fn set_3d_yz(&mut self, v: &Vector) { self.data = [v.data[1], v.data[2]]; }
    pub fn set_3d_zx(&mut self, v: &Vector) { self.data = [v.data[2], v.data[0]]; }
}
impl std::ops::Add for Vector2 { type Output=Vector2;
    fn add(self,o:Vector2)->Vector2{ Vector2::new(self.data[0]+o.data[0], self.data[1]+o.data[1]) } }
impl std::ops::Sub for Vector2 { type Output=Vector2;
    fn sub(self,o:Vector2)->Vector2{ Vector2::new(self.data[0]-o.data[0], self.data[1]-o.data[1]) } }
impl std::ops::Neg for Vector2 { type Output=Vector2;
    fn neg(self)->Vector2{ Vector2::new(-self.data[0], -self.data[1]) } }
impl std::ops::Mul<f64> for Vector2 { type Output=Vector2;
    fn mul(self,s:f64)->Vector2{ Vector2::new(self.data[0]*s, self.data[1]*s) } }
impl std::ops::Div<f64> for Vector2 { type Output=Vector2;
    fn div(self,s:f64)->Vector2{ Vector2::new(self.data[0]/s, self.data[1]/s) } }
/// Component-wise product (upstream operator* for Vector2).
pub fn mul_vector2(a: &Vector2, b: &Vector2) -> Vector2 {
    Vector2::new(a.data[0]*b.data[0], a.data[1]*b.data[1]) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotation2 { pub s: f64, pub c: f64 }
impl Default for Rotation2 { fn default() -> Self { Self::identity() } }
impl Rotation2 {
    pub fn identity() -> Self { Self { s: 0.0, c: 1.0 } }
    pub fn from_angle(angle_rad: f64) -> Self {
        Self { s: angle_rad.sin(), c: angle_rad.cos() } }
    pub fn new(ca: f64, sa: f64) -> Self { Self { s: sa, c: ca } }
    pub fn apply(&self, v: &Vector2) -> Vector2 {
        Vector2::new(self.c*v.data[0] - self.s*v.data[1],
                     self.s*v.data[0] + self.c*v.data[1]) }
    pub fn get(&self, i: usize, j: usize) -> f64 {
        match (i, j) { (0,0) => self.c, (0,1) => -self.s,
                       (1,0) => self.s, _ => self.c } }
    pub fn inverse(&self) -> Rotation2 { Rotation2 { s: -self.s, c: self.c } }
    pub fn set_inverse(&mut self) { self.s = -self.s; }
    pub fn set_identity(&mut self) { *self = Self::identity(); }
    pub fn set_rot(&mut self, angle: f64) { *self = Self::from_angle(angle); }
    pub fn inverse_apply(&self, v: &Vector2) -> Vector2 { self.inverse().apply(v) }
    pub fn angle(&self) -> f64 { self.s.atan2(self.c) }
}
impl std::ops::Mul for Rotation2 { type Output=Rotation2;
    fn mul(self,o:Rotation2)->Rotation2{
        Rotation2{ s: self.s*o.c + self.c*o.s, c: self.c*o.c - self.s*o.s } } }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame2 { pub p: Vector2, pub m: Rotation2 }
impl Frame2 {
    pub fn identity() -> Self { Self::default() }
    pub fn new(m: Rotation2, p: Vector2) -> Self { Self { p, m } }
    pub fn inverse(&self) -> Frame2 {
        let mi = self.m.inverse();
        Frame2 { p: -(mi.apply(&self.p)), m: mi } }
    pub fn apply_point(&self, v: &Vector2) -> Vector2 { self.m.apply(v) + self.p }
}
impl std::ops::Mul for Frame2 { type Output=Frame2;
    fn mul(self,o:Frame2)->Frame2{
        Frame2{ p: self.m.apply(&o.p)+self.p, m: self.m*o.m } } }

pub fn equal_vector(a: &Vector, b: &Vector, eps: f64) -> bool {
    (0..3).all(|i| equal(a.data[i], b.data[i], eps)) }
pub fn equal_rotation(a: &Rotation, b: &Rotation, eps: f64) -> bool {
    (0..9).all(|i| equal(a.data[i], b.data[i], eps)) }
pub fn equal_twist(a: &Twist, b: &Twist, eps: f64) -> bool {
    equal_vector(&a.vel, &b.vel, eps) && equal_vector(&a.rot, &b.rot, eps) }
pub fn equal_wrench(a: &Wrench, b: &Wrench, eps: f64) -> bool {
    equal_vector(&a.force, &b.force, eps) && equal_vector(&a.torque, &b.torque, eps) }
pub fn diff_vector(a: &Vector, b: &Vector, dt: f64) -> Vector { (*b - *a) / dt }
pub fn diff_twist(a: &Twist, b: &Twist, dt: f64) -> Twist {
    Twist { vel: diff_vector(&a.vel, &b.vel, dt),
            rot: diff_vector(&a.rot, &b.rot, dt) } }
pub fn diff_wrench(a: &Wrench, b: &Wrench, dt: f64) -> Wrench {
    Wrench { force: diff_vector(&a.force, &b.force, dt),
             torque: diff_vector(&a.torque, &b.torque, dt) } }
pub fn add_delta_vector(a: &Vector, da: &Vector, dt: f64) -> Vector { *a + *da * dt }
pub fn add_delta_rotation(a: &Rotation, da: &Vector, dt: f64) -> Rotation {
    // Rotation::Rot(da*dt) * a, upstream addDelta for Rotation.
    let w = *da * dt;
    let angle = w.norm();
    if angle < EPSILON { *a }
    else { Rotation::rot_axis_angle(&w, angle) * *a } }
pub fn add_delta_frame(a: &Frame, da: &Twist, dt: f64) -> Frame {
    Frame::new(add_delta_rotation(&a.m, &da.rot, dt),
               add_delta_vector(&a.p, &da.vel, dt)) }
pub fn add_delta_twist(a: &Twist, da: &Twist, dt: f64) -> Twist {
    Twist { vel: add_delta_vector(&a.vel, &da.vel, dt),
            rot: add_delta_vector(&a.rot, &da.rot, dt) } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rpy_roundtrip() {
        let r = Rotation::rpy(0.3, -0.2, 0.5);
        let (roll, pitch, yaw) = r.get_rpy();
        assert!(equal_rotation(&r, &Rotation::rpy(roll, pitch, yaw), 1e-12));
    }
    #[test] fn frame_inverse() {
        let f = Frame::new(Rotation::rpy(0.1,0.2,0.3), Vector::new(1.0,2.0,3.0));
        assert!(equal_frame(&(f * f.inverse()), &Frame::identity(), 1e-12));
    }
    #[test] fn ref_point() {
        let t = Twist { vel: Vector::zero(), rot: Vector::new(0.0,0.0,1.0) };
        let t2 = t.ref_point(&Vector::new(1.0,0.0,0.0));
        assert_eq!(t2.vel.data, [0.0, 1.0, 0.0]);
    }
}
