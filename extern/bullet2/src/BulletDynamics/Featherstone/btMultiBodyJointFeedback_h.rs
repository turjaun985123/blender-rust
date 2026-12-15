//! Rust port of `extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyJointFeedback.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Google Inc.). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Featherstone/btMultiBodyJointFeedback.h";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";

pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)}
 pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

/// Spatial force vector: torque (top) + force (bottom), btSpatialForceVector.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct SpatialForce{pub torque:Vec3,pub force:Vec3}
impl SpatialForce{
 pub fn new(torque:Vec3,force:Vec3)->Self{Self{torque,force}}
 pub fn zero()->Self{Self::default()}
 /// Power against a spatial velocity (angular, linear).
 pub fn power(&self,ang_vel:Vec3,lin_vel:Vec3)->Scalar{
  self.torque.dot(ang_vel)+self.force.dot(lin_vel)}
}
impl std::ops::Add for SpatialForce{type Output=Self;
 fn add(self,o:Self)->Self{Self::new(self.torque+o.torque,self.force+o.force)}}
impl std::ops::Sub for SpatialForce{type Output=Self;
 fn sub(self,o:Self)->Self{Self::new(self.torque-o.torque,self.force-o.force)}}
/// btMultiBodyJointFeedback: reaction forces reported per joint.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct MultiBodyJointFeedback{pub reaction_forces:SpatialForce}
impl MultiBodyJointFeedback{
 pub fn new()->Self{Self::default()}
 pub fn set(&mut self,torque:Vec3,force:Vec3){
  self.reaction_forces=SpatialForce::new(torque,force);}
 pub fn clear(&mut self){self.reaction_forces=SpatialForce::zero();}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn feedback(){let mut f=MultiBodyJointFeedback::new();
  f.set(Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,2.0,0.0));
  assert_eq!(f.reaction_forces.power(Vec3::new(3.0,0.0,0.0),Vec3::new(0.0,1.0,0.0)),5.0);
  f.clear();assert_eq!(f.reaction_forces,SpatialForce::zero());}}
