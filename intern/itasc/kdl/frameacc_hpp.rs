//! Rust port of upstream Blender file `intern/itasc/kdl/frameacc.hpp`.
//! Upstream commit: 7d892b4e. VectorAcc/RotationAcc/FrameAcc/TwistAcc with 2nd derivatives.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/kdl/frameacc.hpp";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 266;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: operator set reduced to core algebra";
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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VectorAcc { pub p: Vector, pub v: Vector, pub dv: Vector }
impl VectorAcc {
    pub fn new(p: Vector, v: Vector, dv: Vector) -> Self { Self { p, v, dv } }
    pub fn from_value(p: Vector) -> Self {
        Self { p, v: Vector::zero(), dv: Vector::zero() } }
    pub fn zero() -> Self { Self::default() }
    pub fn value(&self) -> Vector { self.p }
    pub fn deriv(&self) -> Vector { self.v }
    pub fn dderiv(&self) -> Vector { self.dv }
    pub fn reverse_sign(&mut self) {
        self.p = -self.p; self.v = -self.v; self.dv = -self.dv; }
    pub fn norm(&self) -> DoubleAcc {
        let n = self.p.norm();
        if n < EPSILON { return DoubleAcc::new(n, 0.0, 0.0); }
        let d = self.p.dot(&self.v) / n;
        let dd = (self.v.dot(&self.v) + self.p.dot(&self.dv) - d*d) / n;
        DoubleAcc::new(n, d, dd) }
}
impl std::ops::Add for VectorAcc { type Output=VectorAcc;
    fn add(self,o:VectorAcc)->VectorAcc{
        VectorAcc::new(self.p+o.p, self.v+o.v, self.dv+o.dv) } }
impl std::ops::Sub for VectorAcc { type Output=VectorAcc;
    fn sub(self,o:VectorAcc)->VectorAcc{
        VectorAcc::new(self.p-o.p, self.v-o.v, self.dv-o.dv) } }
impl std::ops::Neg for VectorAcc { type Output=VectorAcc;
    fn neg(self)->VectorAcc{ VectorAcc::new(-self.p, -self.v, -self.dv) } }
impl std::ops::Mul<f64> for VectorAcc { type Output=VectorAcc;
    fn mul(self,s:f64)->VectorAcc{
        VectorAcc::new(self.p*s, self.v*s, self.dv*s) } }
impl std::ops::Div<f64> for VectorAcc { type Output=VectorAcc;
    fn div(self,s:f64)->VectorAcc{
        VectorAcc::new(self.p/s, self.v/s, self.dv/s) } }
pub fn cross_acc(a: &VectorAcc, b: &VectorAcc) -> VectorAcc {
    VectorAcc::new(a.p.cross(&b.p),
                   a.v.cross(&b.p) + a.p.cross(&b.v),
                   a.dv.cross(&b.p) + a.v.cross(&b.v)*2.0
                       + a.p.cross(&b.dv)) }
pub fn dot_acc(a: &VectorAcc, b: &VectorAcc) -> DoubleAcc {
    DoubleAcc::new(a.p.dot(&b.p),
                   a.v.dot(&b.p) + a.p.dot(&b.v),
                   a.dv.dot(&b.p) + 2.0*a.v.dot(&b.v) + a.p.dot(&b.dv)) }
pub fn mul_double_acc(a: &VectorAcc, s: DoubleAcc) -> VectorAcc {
    VectorAcc::new(a.p*s.t, a.v*s.t + a.p*s.d,
                   a.dv*s.t + a.v*(2.0*s.d) + a.p*s.dd) }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RotationAcc { pub r: Rotation, pub w: Vector, pub dw: Vector }
impl RotationAcc {
    pub fn new(r: Rotation, w: Vector, dw: Vector) -> Self { Self { r, w, dw } }
    pub fn from_value(r: Rotation) -> Self {
        Self { r, w: Vector::zero(), dw: Vector::zero() } }
    pub fn value(&self) -> Rotation { self.r }
    pub fn deriv(&self) -> Vector { self.w }
    pub fn dderiv(&self) -> Vector { self.dw }
    pub fn inverse(&self) -> RotationAcc {
        let ri = self.r.inverse();
        let w = -(ri.apply(&self.w));
        // dw_inv = -R^-1 dw - w_inv x (R^-1 w) ... via derivative of -R^-1 w.
        let dw = -(ri.apply(&self.dw)) - w.cross(&(ri.apply(&self.w)));
        RotationAcc::new(ri, w, dw) }
    pub fn apply(&self, v: &VectorAcc) -> VectorAcc {
        let rp = self.r.apply(&v.p);
        let rv = self.r.apply(&v.v);
        VectorAcc::new(rp,
                       rv + self.w.cross(&rp),
                       self.r.apply(&v.dv) + self.dw.cross(&rp)
                           + self.w.cross(&(self.w.cross(&rp)))
                           + self.w.cross(&rv)*2.0) }
}
impl std::ops::Mul for RotationAcc { type Output=RotationAcc;
    fn mul(self,o:RotationAcc)->RotationAcc{
        RotationAcc::new(self.r*o.r,
                         self.w + self.r.apply(&o.w),
                         self.dw + self.r.apply(&o.dw)
                             + self.w.cross(&self.r.apply(&o.w))) } }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TwistAcc { pub vel: VectorAcc, pub rot: VectorAcc }
impl TwistAcc {
    pub fn zero() -> Self { Self::default() }
    pub fn value(&self) -> Twist {
        Twist { vel: self.vel.value(), rot: self.rot.value() } }
    pub fn deriv(&self) -> Twist {
        Twist { vel: self.vel.deriv(), rot: self.rot.deriv() } }
    pub fn dderiv(&self) -> Twist {
        Twist { vel: self.vel.dderiv(), rot: self.rot.dderiv() } }
    pub fn ref_point(&self, base_ab: &VectorAcc) -> TwistAcc {
        TwistAcc { vel: self.vel + cross_acc(&self.rot, base_ab),
                   rot: self.rot } }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameAcc { pub m: RotationAcc, pub p: VectorAcc }
impl FrameAcc {
    pub fn identity() -> Self {
        Self { m: RotationAcc::from_value(Rotation::identity()),
               p: VectorAcc::zero() } }
    pub fn from_frame_twists(t: &Frame, twist: &Twist, dtwist: &Twist) -> Self {
        Self { m: RotationAcc::new(t.m, twist.rot, dtwist.rot),
               p: VectorAcc::new(t.p, twist.vel, dtwist.vel) } }
    pub fn value(&self) -> Frame { Frame::new(self.m.value(), self.p.value()) }
    pub fn deriv(&self) -> Twist {
        Twist { vel: self.p.deriv(), rot: self.m.deriv() } }
    pub fn dderiv(&self) -> Twist {
        Twist { vel: self.p.dderiv(), rot: self.m.dderiv() } }
    pub fn inverse(&self) -> FrameAcc {
        let mi = self.m.inverse();
        let p = mi.apply(&(-self.p));
        FrameAcc { m: mi, p } }
    pub fn apply_point(&self, v: &VectorAcc) -> VectorAcc {
        self.m.apply(v) + self.p }
}
impl std::ops::Mul for FrameAcc { type Output=FrameAcc;
    fn mul(self,o:FrameAcc)->FrameAcc{
        FrameAcc { m: self.m*o.m, p: self.m.apply(&o.p) + self.p } } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn frame_acc_value_deriv() {
        let f = FrameAcc::from_frame_twists(
            &Frame::identity(),
            &Twist { vel: Vector::new(1.0,0.0,0.0), rot: Vector::zero() },
            &Twist { vel: Vector::new(0.0,2.0,0.0), rot: Vector::zero() });
        assert_eq!(f.deriv().vel.data, [1.0,0.0,0.0]);
        assert_eq!(f.dderiv().vel.data, [0.0,2.0,0.0]);
    }
}
