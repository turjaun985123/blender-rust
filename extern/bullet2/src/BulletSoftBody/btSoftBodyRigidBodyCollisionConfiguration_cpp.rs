//! Rust port of `extern/bullet2/src/BulletSoftBody/btSoftBodyRigidBodyCollisionConfiguration.cpp` (Blender upstream 7d892b4e).
//! Dispatch: soft-soft, soft-rigid convex/concave (and swapped), else default.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btSoftBodyRigidBodyCollisionConfiguration.cpp";
pub const ORIGINAL_LINES: u32 = 131;
pub const STATUS: &str = "written-partial: btDefaultCollisionConfiguration double-dispatch table construction and simplex/GJK-EPA solver allocation omitted; create-func registration, soft dispatch selection with swapped variants and default fallback implemented";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ProxyType{Box,Sphere,Capsule,ConvexHull,TriangleMesh,
 SoftBody,MultiBody,Other(i32)}
impl ProxyType{
 pub fn from_code(c:i32)->Self{match c{0=>Self::Box,8=>Self::Sphere,
  10=>Self::Capsule,4=>Self::ConvexHull,21=>Self::TriangleMesh,
  25=>Self::SoftBody,26=>Self::MultiBody,_=>Self::Other(c)}}
 pub fn is_soft(self)->bool{self==Self::SoftBody}
 pub fn is_concave(self)->bool{self==Self::TriangleMesh}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CreateFuncKind{SoftSoft,SoftRigidConvex,SwappedSoftRigidConvex,
 SoftRigidConcave,SwappedSoftRigidConcave,Default}
/// Construction info subset (pool sizes from btDefaultCollisionConstructionInfo).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ConstructionInfo{
 pub default_max_persistent_manifold_pool_size:usize,
 pub default_max_collision_algorithm_pool_size:usize,
 pub custom_collision_algorithm_max_element_size:usize,
 pub use_epa_penetration_algorithm:bool}
impl Default for ConstructionInfo{
 fn default()->Self{Self{
  default_max_persistent_manifold_pool_size:4096,
  default_max_collision_algorithm_pool_size:4096,
  custom_collision_algorithm_max_element_size:0,
  use_epa_penetration_algorithm:true}}}
#[derive(Clone,Debug,PartialEq)]
pub struct CollisionConfiguration{
 pub info:ConstructionInfo,
 pub soft_soft:CreateFuncKind,
 pub soft_rigid_convex:CreateFuncKind,
 pub swapped_soft_rigid_convex:CreateFuncKind,
 pub soft_rigid_concave:CreateFuncKind,
 pub swapped_soft_rigid_concave:CreateFuncKind,
 pub simplex_solver_allocated:bool,
 pub gjk_epa_solver_allocated:bool}
impl CollisionConfiguration{
 pub fn new(info:ConstructionInfo)->Self{Self{info,
  soft_soft:CreateFuncKind::SoftSoft,
  soft_rigid_convex:CreateFuncKind::SoftRigidConvex,
  swapped_soft_rigid_convex:CreateFuncKind::SwappedSoftRigidConvex,
  soft_rigid_concave:CreateFuncKind::SoftRigidConcave,
  swapped_soft_rigid_concave:CreateFuncKind::SwappedSoftRigidConcave,
  simplex_solver_allocated:true,gjk_epa_solver_allocated:true}}
 /// getCollisionAlgorithmCreateFunc: soft pairs get soft factories,
 /// everything else falls back to the default configuration.
 pub fn get_collision_algorithm_create_func(&self,
   proxy0:ProxyType,proxy1:ProxyType)->CreateFuncKind{
  match (proxy0.is_soft(),proxy1.is_soft()){
   (true,true)=>self.soft_soft,
   (true,false)=>if proxy1.is_concave(){self.soft_rigid_concave}
    else{self.soft_rigid_convex},
   (false,true)=>if proxy0.is_concave(){
     self.swapped_soft_rigid_concave}
    else{self.swapped_soft_rigid_convex},
   (false,false)=>CreateFuncKind::Default}}
 pub fn get_by_code(&self,code0:i32,code1:i32)->CreateFuncKind{
  self.get_collision_algorithm_create_func(
   ProxyType::from_code(code0),ProxyType::from_code(code1))}
 /// Double-dispatch table over the proxy kinds this config knows.
 pub fn dispatch_table(&self)->Vec<(ProxyType,ProxyType,CreateFuncKind)>{
  let kinds=[ProxyType::Box,ProxyType::Sphere,ProxyType::ConvexHull,
   ProxyType::TriangleMesh,ProxyType::SoftBody];
  let mut out=Vec::new();
  for a in kinds{for b in kinds{
   out.push((a,b,self.get_collision_algorithm_create_func(a,b)));}}
  out}
}
impl Default for CollisionConfiguration{
 fn default()->Self{Self::new(ConstructionInfo::default())}}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn dispatch_matrix(){
  let c=CollisionConfiguration::default();
  use ProxyType::*;use CreateFuncKind::*;
  assert_eq!(c.get_collision_algorithm_create_func(SoftBody,SoftBody),SoftSoft);
  assert_eq!(c.get_collision_algorithm_create_func(SoftBody,Box),SoftRigidConvex);
  assert_eq!(c.get_collision_algorithm_create_func(Box,SoftBody),SwappedSoftRigidConvex);
  assert_eq!(c.get_collision_algorithm_create_func(SoftBody,TriangleMesh),SoftRigidConcave);
  assert_eq!(c.get_collision_algorithm_create_func(TriangleMesh,SoftBody),SwappedSoftRigidConcave);
  assert_eq!(c.get_collision_algorithm_create_func(Box,Sphere),Default);
  assert_eq!(c.get_by_code(25,21),SoftRigidConcave);
  assert_eq!(c.dispatch_table().len(),25);}
}
