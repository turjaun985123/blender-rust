//! Rust port of `extern/bullet2/src/LinearMath/btSpatialAlgebra.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ body is not copied verbatim;
//! this is an independent safe-Rust reimplementation of its public
//! types/signatures and substantive logic (see STATUS for omissions).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btSpatialAlgebra.h";
pub const ORIGINAL_LINES: u32 = 389;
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

/// Force vector: top = linear, bottom = angular (upstream storage order).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BtSpatialForceVector { pub top: BtVector3, pub bottom: BtVector3 }
impl BtSpatialForceVector {
    pub fn new(angular: BtVector3, linear: BtVector3) -> Self { Self { top: linear, bottom: angular } }
    pub fn from_components(ax:f32,ay:f32,az:f32,lx:f32,ly:f32,lz:f32) -> Self {
        Self::new(BtVector3::new(ax,ay,az), BtVector3::new(lx,ly,lz)) }
    pub fn linear(&self) -> BtVector3 { self.top }
    pub fn angular(&self) -> BtVector3 { self.bottom }
    pub fn set_linear(&mut self, v: BtVector3) { self.top = v; }
    pub fn set_angular(&mut self, v: BtVector3) { self.bottom = v; }
    pub fn add_linear(&mut self, v: BtVector3) { self.top += v; }
    pub fn add_angular(&mut self, v: BtVector3) { self.bottom += v; }
    pub fn set_zero(&mut self) { *self = Self::default(); }
}
impl std::ops::Add for BtSpatialForceVector { type Output=Self;
    fn add(self,o:Self)->Self{Self{top:self.top+o.top,bottom:self.bottom+o.bottom}} }
impl std::ops::Sub for BtSpatialForceVector { type Output=Self;
    fn sub(self,o:Self)->Self{Self{top:self.top-o.top,bottom:self.bottom-o.bottom}} }
impl std::ops::Neg for BtSpatialForceVector { type Output=Self;
    fn neg(self)->Self{Self{top:-self.top,bottom:-self.bottom}} }
impl std::ops::Mul<f32> for BtSpatialForceVector { type Output=Self;
    fn mul(self,s:f32)->Self{Self{top:self.top*s,bottom:self.bottom*s}} }
impl std::ops::AddAssign for BtSpatialForceVector { fn add_assign(&mut self,o:Self){*self=*self+o;} }
impl std::ops::SubAssign for BtSpatialForceVector { fn sub_assign(&mut self,o:Self){*self=*self-o;} }
/// Motion vector: top = angular, bottom = linear (dual storage order).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BtSpatialMotionVector { pub top: BtVector3, pub bottom: BtVector3 }
impl BtSpatialMotionVector {
    pub fn new(angular: BtVector3, linear: BtVector3) -> Self { Self { top: angular, bottom: linear } }
    pub fn from_components(ax:f32,ay:f32,az:f32,lx:f32,ly:f32,lz:f32) -> Self {
        Self::new(BtVector3::new(ax,ay,az), BtVector3::new(lx,ly,lz)) }
    pub fn angular(&self) -> BtVector3 { self.top }
    pub fn linear(&self) -> BtVector3 { self.bottom }
    pub fn set_angular(&mut self, v: BtVector3) { self.top = v; }
    pub fn set_linear(&mut self, v: BtVector3) { self.bottom = v; }
    pub fn add_angular(&mut self, v: BtVector3) { self.top += v; }
    pub fn add_linear(&mut self, v: BtVector3) { self.bottom += v; }
    pub fn set_zero(&mut self) { *self = Self::default(); }
    /// Power pairing with a force vector.
    pub fn dot_force(&self, f: &BtSpatialForceVector) -> f32 {
        self.bottom.dot(f.top) + self.top.dot(f.bottom) }
    /// Spatial cross product for motion (v x) applied to another motion.
    pub fn cross_motion(&self, b: &Self) -> Self { Self {
        top: self.top.cross(b.top),
        bottom: self.bottom.cross(b.top) + self.top.cross(b.bottom) } }
    /// Spatial cross product for force (v x*) applied to a force.
    pub fn cross_force(&self, f: &BtSpatialForceVector) -> BtSpatialForceVector {
        BtSpatialForceVector {
            top: self.top.cross(f.top),
            bottom: self.bottom.cross(f.top) + self.top.cross(f.bottom) } }
}
impl std::ops::Add for BtSpatialMotionVector { type Output=Self;
    fn add(self,o:Self)->Self{Self{top:self.top+o.top,bottom:self.bottom+o.bottom}} }
impl std::ops::Sub for BtSpatialMotionVector { type Output=Self;
    fn sub(self,o:Self)->Self{Self{top:self.top-o.top,bottom:self.bottom-o.bottom}} }
impl std::ops::Neg for BtSpatialMotionVector { type Output=Self;
    fn neg(self)->Self{Self{top:-self.top,bottom:-self.bottom}} }
impl std::ops::Mul<f32> for BtSpatialMotionVector { type Output=Self;
    fn mul(self,s:f32)->Self{Self{top:self.top*s,bottom:self.bottom*s}} }
impl std::ops::AddAssign for BtSpatialMotionVector { fn add_assign(&mut self,o:Self){*self=*self+o;} }
impl std::ops::SubAssign for BtSpatialMotionVector { fn sub_assign(&mut self,o:Self){*self=*self-o;} }
/// Symmetric 6x6 spatial dyad stored as three 3x3 blocks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BtSymmetricSpatialDyad {
    pub top_left: BtMatrix3x3, pub top_right: BtMatrix3x3, pub bottom_left: BtMatrix3x3 }
impl BtSymmetricSpatialDyad {
    pub fn new(tl: BtMatrix3x3, tr: BtMatrix3x3, bl: BtMatrix3x3) -> Self {
        Self { top_left: tl, top_right: tr, bottom_left: bl } }
    pub fn identity() -> Self { Self::new(BtMatrix3x3::identity(),
        BtMatrix3x3::identity(), BtMatrix3x3::identity()) }
    pub fn zero() -> Self { Self::new(BtMatrix3x3::zero(),BtMatrix3x3::zero(),BtMatrix3x3::zero()) }
    pub fn add(&mut self, tl: BtMatrix3x3, tr: BtMatrix3x3, bl: BtMatrix3x3) {
        self.top_left += tl; self.top_right += tr; self.bottom_left += bl; }
    /// Dyad of a motion vector with itself (inertia-like outer product).
    pub fn from_motion(a: &BtSpatialMotionVector) -> Self { Self {
        top_left: outer_product(a.top, a.bottom),
        top_right: outer_product(a.top, a.top),
        bottom_left: outer_product(a.bottom, a.bottom) } }
    pub fn mul_motion(&self, v: &BtSpatialMotionVector) -> BtSpatialForceVector {
        BtSpatialForceVector {
            top: self.bottom_left.mul_vec(v.bottom) + self.top_left.transpose().mul_vec(v.top),
            bottom: self.top_left.mul_vec(v.bottom) + self.top_right.mul_vec(v.top) } }
}
impl std::ops::AddAssign for BtSymmetricSpatialDyad {
    fn add_assign(&mut self,o:Self){ self.add(o.top_left,o.top_right,o.bottom_left); } }
impl std::ops::SubAssign for BtSymmetricSpatialDyad {
    fn sub_assign(&mut self,o:Self){ self.top_left-=o.top_left;
        self.top_right-=o.top_right; self.bottom_left-=o.bottom_left; } }
/// Rigid spatial transform: rotation + translation vector.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BtSpatialTransformationMatrix { pub rot: BtMatrix3x3, pub trn: BtVector3 }
impl BtSpatialTransformationMatrix {
    pub fn new(rot: BtMatrix3x3, trn: BtVector3) -> Self { Self { rot, trn } }
    pub fn identity() -> Self { Self::new(BtMatrix3x3::identity(), BtVector3::ZERO) }
    pub fn transform_motion(&self, v: &BtSpatialMotionVector) -> BtSpatialMotionVector {
        let top = self.rot.mul_vec(v.top);
        BtSpatialMotionVector { top,
            bottom: -self.trn.cross(top) + self.rot.mul_vec(v.bottom) } }
    pub fn transform_force(&self, f: &BtSpatialForceVector) -> BtSpatialForceVector {
        BtSpatialForceVector { top: self.rot.mul_vec(f.top),
            bottom: self.rot.mul_vec(f.bottom) } }
    pub fn inverse_transform_motion(&self, v: &BtSpatialMotionVector) -> BtSpatialMotionVector {
        let rt = self.rot.transpose();
        BtSpatialMotionVector { top: rt.mul_vec(v.top),
            bottom: rt.mul_vec(v.bottom + self.trn.cross(v.top)) } }
    pub fn inverse_transform_force(&self, f: &BtSpatialForceVector) -> BtSpatialForceVector {
        let rt = self.rot.transpose();
        BtSpatialForceVector { top: rt.mul_vec(f.top), bottom: rt.mul_vec(f.bottom) } }
    /// Conjugate a dyad: X^-T I X^-1 in block form (upstream formula).
    pub fn transform_dyad(&self, m: &BtSymmetricSpatialDyad) -> BtSymmetricSpatialDyad {
        let r_cross = skew(self.trn);
        let rt = self.rot.transpose();
        BtSymmetricSpatialDyad {
            top_left: rt.mul_mat(m.top_left - m.top_right.mul_mat(r_cross)).mul_mat(self.rot),
            top_right: rt.mul_mat(m.top_right).mul_mat(self.rot),
            bottom_left: m.bottom_left }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn power_and_cross() {
        let m = BtSpatialMotionVector::from_components(0.,0.,1., 1.,0.,0.);
        let f = BtSpatialForceVector::from_components(0.,0.,2., 3.,0.,0.);
        assert_eq!(m.dot_force(&f), 5.0);
        let x = BtSpatialTransformationMatrix::identity();
        assert_eq!(x.transform_motion(&m), m);
        assert_eq!(x.inverse_transform_motion(&m), m);
    }
}
