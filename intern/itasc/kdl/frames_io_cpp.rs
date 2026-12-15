//! Rust port of upstream Blender file `intern/itasc/kdl/frames_io.cpp`.
//! Upstream commit: 7d892b4e. Vector/Twist/Wrench/Rotation/Frame/2D format and parse.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/kdl/frames_io.cpp";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 313;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: stream state/IOTrace stack modelled as Result errors";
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

pub const KDL_FRAME_WIDTH: usize = 12;
pub const DEG2RAD: f64 = 0.01745329251994329576923690768488;
pub const RAD2DEG: f64 = 57.2957795130823208767981548141052;
fn w(v: f64) -> String { format!("{:>width$}", v, width = KDL_FRAME_WIDTH) }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wrench { pub force: Vector, pub torque: Vector }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector2 { pub data: [f64; 2] }
impl Vector2 { pub fn new(x: f64, y: f64) -> Self { Self { data: [x, y] } } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotation2 { pub s: f64, pub c: f64 }
impl Default for Rotation2 { fn default() -> Self { Self { s: 0.0, c: 1.0 } } }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame2 { pub p: Vector2, pub m: Rotation2 }
pub fn format_vector(v: &Vector) -> String {
    format!("[{},{},{}]", w(v.data[0]), w(v.data[1]), w(v.data[2])) }
pub fn format_twist(t: &Twist) -> String {
    format!("[{}{}{}{}{}{}]", w(t.vel.data[0]), w(t.vel.data[1]),
            w(t.vel.data[2]), w(t.rot.data[0]), w(t.rot.data[1]),
            w(t.rot.data[2])) }
pub fn format_wrench(t: &Wrench) -> String {
    format!("[{}{}{}{}{}{}]", w(t.force.data[0]), w(t.force.data[1]),
            w(t.force.data[2]), w(t.torque.data[0]), w(t.torque.data[1]),
            w(t.torque.data[2])) }
pub fn format_rotation(r: &Rotation) -> String {
    // Default build: matrix rows separated by ";\n ".
    let mut out = String::from("[");
    for i in 0..3 {
        out += &format!("{},{},{}", w(r.get(i,0)), w(r.get(i,1)), w(r.get(i,2)));
        if i < 2 { out += ";\n "; } else { out += "]"; }
    }
    out }
pub fn format_rotation_rpy(r: &Rotation) -> String {
    // KDL_ROTATION_PROPERTIES_RPY variant; angles in radians here.
    let (roll, pitch, yaw) = r.get_rpy();
    format!("[RPY]\n[{},{},{}]", w(roll), w(pitch), w(yaw)) }
pub fn format_rotation_euler_zyx(r: &Rotation) -> String {
    let (z, y, x) = r.get_euler_zyx();
    format!("[EULERZYX]\n[{},{},{}]", w(z), w(y), w(x)) }
pub fn format_frame(t: &Frame) -> String {
    format!("[{}\n{}]", format_rotation(&t.m), format_vector(&t.p)) }
pub fn format_vector2(v: &Vector2) -> String {
    format!("[{},{}]", w(v.data[0]), w(v.data[1])) }
pub fn format_rotation2(r: &Rotation2) -> String {
    format!("[{}]", w(r.s.atan2(r.c) * RAD2DEG)) }
pub fn format_frame2(t: &Frame2) -> String {
    format!("{}{}", format_rotation2(&t.m), format_vector2(&t.p)) }

#[derive(Clone, Debug, PartialEq)]
pub enum FrameIoError {
    VectorUnexpectedId, FrameUnexpectedId, RotationUnexpectedId,
    ExpectedDelimiter, Unexpected,
}
impl FrameIoError {
    pub fn type_nr(&self) -> i32 {
        match self {
            FrameIoError::VectorUnexpectedId => 101,
            FrameIoError::FrameUnexpectedId => 102,
            FrameIoError::RotationUnexpectedId => 103,
            FrameIoError::ExpectedDelimiter => 2,
            FrameIoError::Unexpected => 4,
        } }
}
fn numbers(s: &str) -> Vec<f64> {
    s.replace(['[', ']', ',', ';'], " ")
        .split_whitespace()
        .filter_map(|t| t.parse::<f64>().ok())
        .collect() }
fn first_word(s: &str) -> String {
    s.trim_start().chars().take_while(|c| c.is_alphabetic())
        .collect::<String>().to_uppercase() }

pub fn parse_vector(s: &str) -> Result<Vector, FrameIoError> {
    if first_word(s) == "ZERO" { return Ok(Vector::zero()); }
    let n = numbers(s);
    if n.len() >= 3 { Ok(Vector::new(n[0], n[1], n[2])) }
    else { Err(FrameIoError::VectorUnexpectedId) } }
pub fn parse_twist(s: &str) -> Result<Twist, FrameIoError> {
    let n = numbers(s);
    if n.len() >= 6 {
        Ok(Twist { vel: Vector::new(n[0],n[1],n[2]),
                   rot: Vector::new(n[3],n[4],n[5]) })
    } else { Err(FrameIoError::ExpectedDelimiter) } }
pub fn parse_wrench(s: &str) -> Result<Wrench, FrameIoError> {
    let n = numbers(s);
    if n.len() >= 6 {
        Ok(Wrench { force: Vector::new(n[0],n[1],n[2]),
                    torque: Vector::new(n[3],n[4],n[5]) })
    } else { Err(FrameIoError::ExpectedDelimiter) } }
/// Rotation input: matrix, or EULERZYX/EULERZYZ/RPY [deg,deg,deg],
/// ROT [axis] [angle deg], IDENTITY.
pub fn parse_rotation(s: &str) -> Result<Rotation, FrameIoError> {
    let word = first_word(s);
    let n = numbers(s);
    match word.as_str() {
        "IDENTITY" => Ok(Rotation::identity()),
        "EULERZYX" if n.len() >= 3 => Ok(Rotation::euler_zyx(
            n[0]*DEG2RAD, n[1]*DEG2RAD, n[2]*DEG2RAD)),
        "EULERZYZ" if n.len() >= 3 => {
            let (sa,ca)=((n[0]*DEG2RAD).sin(),(n[0]*DEG2RAD).cos());
            let (sb,cb)=((n[1]*DEG2RAD).sin(),(n[1]*DEG2RAD).cos());
            let (sg,cg)=((n[2]*DEG2RAD).sin(),(n[2]*DEG2RAD).cos());
            Ok(Rotation::new(ca*cb*cg-sa*sg, -ca*cb*sg-sa*cg, ca*sb,
                             sa*cb*cg+ca*sg, -sa*cb*sg+ca*cg, sa*sb,
                             -sb*cg, sb*sg, cb)) }
        "RPY" if n.len() >= 3 => Ok(Rotation::rpy(
            n[0]*DEG2RAD, n[1]*DEG2RAD, n[2]*DEG2RAD)),
        "ROT" if n.len() >= 4 => Ok(Rotation::rot_axis_angle(
            &Vector::new(n[0], n[1], n[2]), n[3]*DEG2RAD)),
        "" if n.len() >= 9 => Ok(Rotation { data: [
            n[0],n[1],n[2], n[3],n[4],n[5], n[6],n[7],n[8]] }),
        _ => Err(FrameIoError::RotationUnexpectedId),
    } }
/// Frame input: [ rotation position ] or DH [a, alpha, d, theta]
/// (alpha/theta in degrees for I/O).
pub fn parse_frame(s: &str) -> Result<Frame, FrameIoError> {
    if first_word(s) == "DH" {
        let n = numbers(s);
        if n.len() >= 4 {
            let (a, alpha, d, theta) =
                (n[0], n[1]*DEG2RAD, n[2], n[3]*DEG2RAD);
            let (ct, st) = (theta.cos(), theta.sin());
            let (ca, sa) = (alpha.cos(), alpha.sin());
            return Ok(Frame::new(
                Rotation::new(ct, -st*ca, st*sa, st, ct*ca, -ct*sa,
                              0.0, sa, ca),
                Vector::new(a*ct, a*st, d)));
        }
        return Err(FrameIoError::FrameUnexpectedId);
    }
    let n = numbers(s);
    if n.len() >= 12 {
        Ok(Frame::new(Rotation { data: [n[0],n[1],n[2],n[3],n[4],n[5],
                                         n[6],n[7],n[8]] },
                      Vector::new(n[9], n[10], n[11])))
    } else { Err(FrameIoError::FrameUnexpectedId) } }
pub fn parse_vector2(s: &str) -> Result<Vector2, FrameIoError> {
    if first_word(s) == "ZERO" { return Ok(Vector2::default()); }
    let n = numbers(s);
    if n.len() >= 2 { Ok(Vector2::new(n[0], n[1])) }
    else { Err(FrameIoError::VectorUnexpectedId) } }
pub fn parse_rotation2(s: &str) -> Result<Rotation2, FrameIoError> {
    let n = numbers(s);
    if n.len() >= 1 {
        let a = n[0] * DEG2RAD;
        Ok(Rotation2 { s: a.sin(), c: a.cos() })
    } else { Err(FrameIoError::RotationUnexpectedId) } }
pub fn parse_frame2(s: &str) -> Result<Frame2, FrameIoError> {
    let n = numbers(s);
    if n.len() >= 3 {
        let a = n[0] * DEG2RAD;
        Ok(Frame2 { m: Rotation2 { s: a.sin(), c: a.cos() },
                    p: Vector2::new(n[1], n[2]) })
    } else { Err(FrameIoError::FrameUnexpectedId) } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn vector_roundtrip_and_zero() {
        let v = Vector::new(1.0, 2.0, 3.0);
        assert_eq!(parse_vector(&format_vector(&v)).unwrap(), v);
        assert_eq!(parse_vector("ZERO").unwrap(), Vector::zero());
        assert_eq!(parse_vector("bogus").unwrap_err().type_nr(), 101);
    }
    #[test] fn rotation_keywords_degrees() {
        let r = parse_rotation("RPY[0,0,90]").unwrap();
        assert!((r.get(0,0)).abs() < 1e-12);
        assert_eq!(parse_rotation("IDENTITY").unwrap(), Rotation::identity());
    }
}
