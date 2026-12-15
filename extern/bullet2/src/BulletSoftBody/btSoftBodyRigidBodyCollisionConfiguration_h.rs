//! Rust port of `extern/bullet2/src/BulletSoftBody/btSoftBodyRigidBodyCollisionConfiguration.h` (Blender upstream 7d892b4e).
//! Collision configuration registering soft-body algorithm factories.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btSoftBodyRigidBodyCollisionConfiguration.h";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written-partial: btDefaultCollisionConfiguration base and create-func pointers replaced by an algorithm-kind dispatch table; soft-soft/soft-rigid create-func slots implemented (dispatch in the .cpp port)";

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
 pub fn component_mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)}
 pub fn component_min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn component_max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Scalar> for Vec3{type Output=Self;fn div(self,s:Scalar)->Self{self*(1.0/s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

/// Broadphase proxy types relevant to soft dispatch (subset).
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ProxyType{Box,Sphere,Capsule,ConvexHull,TriangleMesh,
 SoftBody,MultiBody,Other(i32)}
impl ProxyType{
 pub fn code(self)->i32{match self{Self::Box=>0,Self::Sphere=>8,
  Self::Capsule=>10,Self::ConvexHull=>4,Self::TriangleMesh=>21,
  Self::SoftBody=>25,Self::MultiBody=>26,Self::Other(c)=>c}}
 pub fn from_code(c:i32)->Self{match c{0=>Self::Box,8=>Self::Sphere,
  10=>Self::Capsule,4=>Self::ConvexHull,21=>Self::TriangleMesh,
  25=>Self::SoftBody,26=>Self::MultiBody,_=>Self::Other(c)}}
 pub fn is_soft(self)->bool{self==Self::SoftBody}
 pub fn is_concave(self)->bool{self==Self::TriangleMesh}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CreateFuncKind{SoftSoft,SoftRigidConvex,SwappedSoftRigidConvex,
 SoftRigidConcave,SwappedSoftRigidConcave,Default}
#[derive(Clone,Debug,PartialEq)]
pub struct SoftBodyRigidBodyCollisionConfiguration{
 pub soft_soft_create_func:Option<CreateFuncKind>,
 pub soft_rigid_convex_create_func:Option<CreateFuncKind>,
 pub swapped_soft_rigid_convex_create_func:Option<CreateFuncKind>,
 pub soft_rigid_concave_create_func:Option<CreateFuncKind>,
 pub swapped_soft_rigid_concave_create_func:Option<CreateFuncKind>,
 pub default_max_persistent_manifold_pool_size:usize}
impl Default for SoftBodyRigidBodyCollisionConfiguration{
 fn default()->Self{Self{
  soft_soft_create_func:Some(CreateFuncKind::SoftSoft),
  soft_rigid_convex_create_func:Some(CreateFuncKind::SoftRigidConvex),
  swapped_soft_rigid_convex_create_func:
   Some(CreateFuncKind::SwappedSoftRigidConvex),
  soft_rigid_concave_create_func:Some(CreateFuncKind::SoftRigidConcave),
  swapped_soft_rigid_concave_create_func:
   Some(CreateFuncKind::SwappedSoftRigidConcave),
  default_max_persistent_manifold_pool_size:4096}}}
impl SoftBodyRigidBodyCollisionConfiguration{
 pub fn new()->Self{Self::default()}
 pub fn registered_count(&self)->usize{
  [self.soft_soft_create_func,self.soft_rigid_convex_create_func,
   self.swapped_soft_rigid_convex_create_func,
   self.soft_rigid_concave_create_func,
   self.swapped_soft_rigid_concave_create_func]
   .iter().filter(|f|f.is_some()).count()}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn defaults_register_all(){
  let c=SoftBodyRigidBodyCollisionConfiguration::new();
  assert_eq!(c.registered_count(),5);
  assert!(ProxyType::from_code(25).is_soft());
  assert!(ProxyType::TriangleMesh.is_concave());}
}
