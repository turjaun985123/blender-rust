//! Rust port of `extern/bullet2/src/LinearMath/btTransform.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ body is not copied verbatim;
//! this is an independent safe-Rust reimplementation of its public
//! types/signatures and substantive logic (see STATUS for omissions).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btTransform.h";
pub const ORIGINAL_LINES: u32 = 286;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BtVector3(pub [f32; 3]);
impl BtVector3 {
    pub const ZERO: Self = Self([0.0; 3]);
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self([x, y, z]) }
    pub fn dot(self, o: Self) -> f32 { self.0[0]*o.0[0] + self.0[1]*o.0[1] + self.0[2]*o.0[2] }
    pub fn cross(self, o: Self) -> Self { Self([
        self.0[1]*o.0[2]-self.0[2]*o.0[1],
        self.0[2]*o.0[0]-self.0[0]*o.0[2],
        self.0[0]*o.0[1]-self.0[1]*o.0[0]]) }
    pub fn length2(self) -> f32 { self.dot(self) }
    pub fn length(self) -> f32 { self.length2().sqrt() }
    pub fn normalized(self) -> Self { let l=self.length(); if l>0.0 { self*(1.0/l) } else { Self::ZERO } }
}
impl std::ops::Add for BtVector3 { type Output=Self; fn add(self,o:Self)->Self{Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]])} }
impl std::ops::Sub for BtVector3 { type Output=Self; fn sub(self,o:Self)->Self{Self([self.0[0]-o.0[0],self.0[1]-o.0[1],self.0[2]-o.0[2]])} }
impl std::ops::Neg for BtVector3 { type Output=Self; fn neg(self)->Self{Self([-self.0[0],-self.0[1],-self.0[2]])} }
impl std::ops::Mul<f32> for BtVector3 { type Output=Self; fn mul(self,s:f32)->Self{Self([self.0[0]*s,self.0[1]*s,self.0[2]*s])} }
impl std::ops::AddAssign for BtVector3 { fn add_assign(&mut self,o:Self){*self=*self+o;} }
impl std::ops::SubAssign for BtVector3 { fn sub_assign(&mut self,o:Self){*self=*self-o;} }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BtMatrix3x3(pub [BtVector3; 3]); // rows
impl BtMatrix3x3 {
    pub fn identity() -> Self { Self([BtVector3::new(1.,0.,0.),BtVector3::new(0.,1.,0.),BtVector3::new(0.,0.,1.)]) }
    pub fn zero() -> Self { Self([BtVector3::ZERO; 3]) }
    pub fn transpose(self) -> Self { Self([
        BtVector3::new(self.0[0].0[0],self.0[1].0[0],self.0[2].0[0]),
        BtVector3::new(self.0[0].0[1],self.0[1].0[1],self.0[2].0[1]),
        BtVector3::new(self.0[0].0[2],self.0[1].0[2],self.0[2].0[2])]) }
    pub fn mul_vec(self, v: BtVector3) -> BtVector3 {
        BtVector3::new(self.0[0].dot(v), self.0[1].dot(v), self.0[2].dot(v)) }
    pub fn mul_mat(self, o: Self) -> Self {
        let t=o.transpose(); Self([BtVector3::new(self.0[0].dot(t.0[0]),self.0[0].dot(t.0[1]),self.0[0].dot(t.0[2])),
            BtVector3::new(self.0[1].dot(t.0[0]),self.0[1].dot(t.0[1]),self.0[1].dot(t.0[2])),
            BtVector3::new(self.0[2].dot(t.0[0]),self.0[2].dot(t.0[1]),self.0[2].dot(t.0[2]))]) }
}
impl std::ops::Add for BtMatrix3x3 { type Output=Self; fn add(self,o:Self)->Self{Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]])} }
impl std::ops::Sub for BtMatrix3x3 { type Output=Self; fn sub(self,o:Self)->Self{Self([self.0[0]-o.0[0],self.0[1]-o.0[1],self.0[2]-o.0[2]])} }
impl std::ops::AddAssign for BtMatrix3x3 { fn add_assign(&mut self,o:Self){*self=*self+o;} }
impl std::ops::SubAssign for BtMatrix3x3 { fn sub_assign(&mut self,o:Self){*self=*self-o;} }
pub fn outer_product(a: BtVector3, b: BtVector3) -> BtMatrix3x3 {
    BtMatrix3x3([b*a.0[0], b*a.0[1], b*a.0[2]]) }
pub fn skew(v: BtVector3) -> BtMatrix3x3 { BtMatrix3x3([
    BtVector3::new(0.,-v.0[2],v.0[1]), BtVector3::new(v.0[2],0.,-v.0[0]),
    BtVector3::new(-v.0[1],v.0[0],0.)]) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BtQuaternion { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl BtQuaternion {
    pub fn identity() -> Self { Self { x:0.,y:0.,z:0.,w:1. } }
    pub fn new(x:f32,y:f32,z:f32,w:f32) -> Self { Self{x,y,z,w} }
    pub fn from_axis_angle(axis: BtVector3, angle: f32) -> Self {
        let a = axis.normalized(); let s = (angle*0.5).sin();
        Self::new(a.0[0]*s, a.0[1]*s, a.0[2]*s, (angle*0.5).cos()) }
    pub fn length2(self) -> f32 { self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w }
    pub fn normalized(self) -> Self { let l=self.length2().sqrt();
        if l>0. { Self::new(self.x/l,self.y/l,self.z/l,self.w/l) } else { Self::identity() } }
    pub fn inverse(self) -> Self { Self::new(-self.x,-self.y,-self.z,self.w) }
    pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z+self.w*o.w}
    pub fn mul(self,o:Self)->Self{ Self::new(
        self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
        self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
        self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,
        self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z) }
    pub fn rotate(self, v: BtVector3) -> BtVector3 {
        let qv = BtVector3::new(self.x,self.y,self.z);
        v + qv.cross(v)* (2.0*self.w) + qv.cross(qv.cross(v))*2.0 }
    pub fn angle(self) -> f32 { 2.0 * self.w.clamp(-1.,1.).acos() }
    pub fn axis(self) -> BtVector3 {
        let s = (1.0-self.w*self.w).max(0.).sqrt();
        if s < 1e-6 { BtVector3::new(1.,0.,0.) }
        else { BtVector3::new(self.x/s,self.y/s,self.z/s) } }
    pub fn slerp(self, o: Self, t: f32) -> Self {
        let mut o=o; let mut d=self.dot(o);
        if d<0. { o=Self::new(-o.x,-o.y,-o.z,-o.w); d=-d; }
        if d>0.9995 { return Self::new(self.x+(o.x-self.x)*t,self.y+(o.y-self.y)*t,
            self.z+(o.z-self.z)*t,self.w+(o.w-self.w)*t).normalized(); }
        let theta=d.clamp(-1.,1.).acos(); let s=theta.sin();
        let a=((1.-t)*theta).sin()/s; let b=(t*theta).sin()/s;
        Self::new(self.x*a+o.x*b,self.y*a+o.y*b,self.z*a+o.z*b,self.w*a+o.w*b) }
    pub fn to_matrix(self) -> BtMatrix3x3 {
        let q=self.normalized(); let (x,y,z,w)=(q.x,q.y,q.z,q.w);
        BtMatrix3x3([
            BtVector3::new(1.-2.*(y*y+z*z), 2.*(x*y-z*w), 2.*(x*z+y*w)),
            BtVector3::new(2.*(x*y+z*w), 1.-2.*(x*x+z*z), 2.*(y*z-x*w)),
            BtVector3::new(2.*(x*z-y*w), 2.*(y*z+x*w), 1.-2.*(x*x+y*y))]) }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BtTransform { pub basis: BtMatrix3x3, pub origin: BtVector3 }
impl BtTransform {
    pub fn identity() -> Self { Self { basis: BtMatrix3x3::identity(), origin: BtVector3::ZERO } }
    pub fn new(rot: BtQuaternion, origin: BtVector3) -> Self {
        Self { basis: rot.to_matrix(), origin } }
    pub fn from_basis_origin(basis: BtMatrix3x3, origin: BtVector3) -> Self { Self{basis,origin} }
    pub fn get_origin(&self) -> BtVector3 { self.origin }
    pub fn get_basis(&self) -> BtMatrix3x3 { self.basis }
    pub fn set_origin(&mut self, o: BtVector3) { self.origin=o; }
    pub fn set_basis(&mut self, b: BtMatrix3x3) { self.basis=b; }
    pub fn set_identity(&mut self) { *self=Self::identity(); }
    pub fn mul_point(&self, v: BtVector3) -> BtVector3 { self.basis.mul_vec(v)+self.origin }
    pub fn mul(&self, o: &Self) -> Self { Self {
        basis: self.basis.mul_mat(o.basis),
        origin: self.basis.mul_vec(o.origin)+self.origin } }
    pub fn inverse(&self) -> Self { let t=self.basis.transpose();
        Self { basis:t, origin: -(t.mul_vec(self.origin)) } }
    pub fn inverse_times(&self, o: &Self) -> Self { self.inverse().mul(o) }
    /// invXform: transform a point by the inverse.
    pub fn inv_xform(&self, v: BtVector3) -> BtVector3 {
        self.basis.transpose().mul_vec(v-self.origin) }
}

impl BtTransform {
    pub fn get_rotation(&self) -> BtQuaternion { quat_from_matrix(self.basis) }
    pub fn set_rotation(&mut self, q: BtQuaternion) { self.basis = q.to_matrix(); }
    pub fn set_value(&mut self, basis: BtMatrix3x3, origin: BtVector3) {
        self.basis = basis; self.origin = origin; }
    /// Column-major 4x4 OpenGL matrix.
    pub fn get_open_gl_matrix(&self) -> [f32; 16] {
        let b = &self.basis.0; let o = self.origin.0;
        [b[0].0[0],b[1].0[0],b[2].0[0],0.,
         b[0].0[1],b[1].0[1],b[2].0[1],0.,
         b[0].0[2],b[1].0[2],b[2].0[2],0.,
         o[0],o[1],o[2],1.] }
    pub fn set_from_open_gl_matrix(&mut self, m: &[f32; 16]) {
        self.basis = BtMatrix3x3([
            BtVector3::new(m[0],m[4],m[8]),
            BtVector3::new(m[1],m[5],m[9]),
            BtVector3::new(m[2],m[6],m[10])]);
        self.origin = BtVector3::new(m[12],m[13],m[14]);
    }
    pub fn get_open_gl_sub_matrix(&self) -> [f32; 12] {
        let m = self.get_open_gl_matrix();
        [m[0],m[1],m[2],m[4],m[5],m[6],m[8],m[9],m[10],m[12],m[13],m[14]] }
    pub fn set_from_open_gl_sub_matrix(&mut self, m: &[f32; 12]) {
        self.basis = BtMatrix3x3([
            BtVector3::new(m[0],m[3],m[6]),
            BtVector3::new(m[1],m[4],m[7]),
            BtVector3::new(m[2],m[5],m[8])]);
        self.origin = BtVector3::new(m[9],m[10],m[11]);
    }
    /// transposeTimes: basis^T * v (rotation only).
    pub fn transpose_times(&self, v: BtVector3) -> BtVector3 {
        self.basis.transpose().mul_vec(v) }
    pub fn serialize_float(&self) -> BtTransformFloatData {
        BtTransformFloatData { basis: self.basis.0.map(|r| [r.0[0],r.0[1],r.0[2],0.]),
            origin: [self.origin.0[0],self.origin.0[1],self.origin.0[2],0.] } }
    pub fn serialize_double(&self) -> BtTransformDoubleData {
        BtTransformDoubleData { basis: self.basis.0.map(|r|
            [r.0[0] as f64,r.0[1] as f64,r.0[2] as f64,0.]),
            origin: [self.origin.0[0] as f64,self.origin.0[1] as f64,self.origin.0[2] as f64,0.] } }
    pub fn de_serialize_float(d: &BtTransformFloatData) -> Self { Self {
        basis: BtMatrix3x3(d.basis.map(|r| BtVector3::new(r[0],r[1],r[2]))),
        origin: BtVector3::new(d.origin[0],d.origin[1],d.origin[2]) } }
    pub fn de_serialize_double(d: &BtTransformDoubleData) -> Self { Self {
        basis: BtMatrix3x3(d.basis.map(|r| BtVector3::new(r[0] as f32,r[1] as f32,r[2] as f32))),
        origin: BtVector3::new(d.origin[0] as f32,d.origin[1] as f32,d.origin[2] as f32) } }
}
pub fn bt_transform_identity() -> BtTransform { BtTransform::identity() }
pub fn quat_from_matrix(m: BtMatrix3x3) -> BtQuaternion {
    let tr = m.0[0].0[0]+m.0[1].0[1]+m.0[2].0[2];
    if tr > 0.0 { let s=(tr+1.0).sqrt()*2.0;
        BtQuaternion::new((m.0[2].0[1]-m.0[1].0[2])/s,(m.0[0].0[2]-m.0[2].0[0])/s,
            (m.0[1].0[0]-m.0[0].0[1])/s,0.25*s).normalized()
    } else if m.0[0].0[0] > m.0[1].0[1] && m.0[0].0[0] > m.0[2].0[2] {
        let s=(1.0+m.0[0].0[0]-m.0[1].0[1]-m.0[2].0[2]).sqrt()*2.0;
        BtQuaternion::new(0.25*s,(m.0[0].0[1]+m.0[1].0[0])/s,(m.0[0].0[2]+m.0[2].0[0])/s,
            (m.0[2].0[1]-m.0[1].0[2])/s).normalized()
    } else if m.0[1].0[1] > m.0[2].0[2] {
        let s=(1.0+m.0[1].0[1]-m.0[0].0[0]-m.0[2].0[2]).sqrt()*2.0;
        BtQuaternion::new((m.0[0].0[1]+m.0[1].0[0])/s,0.25*s,(m.0[1].0[2]+m.0[2].0[1])/s,
            (m.0[0].0[2]-m.0[2].0[0])/s).normalized()
    } else { let s=(1.0+m.0[2].0[2]-m.0[0].0[0]-m.0[1].0[1]).sqrt()*2.0;
        BtQuaternion::new((m.0[0].0[2]+m.0[2].0[0])/s,(m.0[1].0[2]+m.0[2].0[1])/s,0.25*s,
            (m.0[1].0[0]-m.0[0].0[1])/s).normalized() }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BtTransformFloatData { pub basis: [[f32;4];3], pub origin: [f32;4] }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BtTransformDoubleData { pub basis: [[f64;4];3], pub origin: [f64;4] }
pub type BtTransformData = BtTransformFloatData;
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn inverse_and_gl_roundtrip() {
        let t = BtTransform::new(
            BtQuaternion::from_axis_angle(BtVector3::new(0.,0.,1.), 0.5),
            BtVector3::new(1.,2.,3.));
        let p = BtVector3::new(4.,5.,6.);
        let back = t.inv_xform(t.mul_point(p));
        assert!((back-p).length() < 1e-4);
        let mut u = BtTransform::identity();
        u.set_from_open_gl_matrix(&t.get_open_gl_matrix());
        assert!((u.origin-t.origin).length() < 1e-6);
        assert_eq!(BtTransform::de_serialize_float(&t.serialize_float()).origin, t.origin);
    }
}
