//! Rust port of `extern/bullet2/src/BulletSoftBody/btSoftBodyConcaveCollisionAlgorithm.h` (Blender upstream 7d892b4e).
//! Soft body vs concave triangle mesh collision algorithm declarations.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btSoftBodyConcaveCollisionAlgorithm.h";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written-partial: dispatcher/manifold/shape pointer types replaced by ids and contact records; TriIndex packing, triangle callback state, algorithm and create-func variants implemented (processing in the .cpp port)";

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

pub const MAX_NUM_PARTS_IN_BITS:u32=10;
/// Packed (partId, triangleIndex) plus child shape id (btTriIndex).
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub struct TriIndex{pub part_id_triangle_index:i32,pub child_shape:Option<u64>}
impl TriIndex{
 pub fn new(part_id:i32,triangle_index:i32,child_shape:Option<u64>)->Self{
  Self{part_id_triangle_index:(part_id<<(31-MAX_NUM_PARTS_IN_BITS))|triangle_index,
   child_shape}}
 pub fn triangle_index(&self)->i32{
  let y:u32=(!0u32)<<(31-MAX_NUM_PARTS_IN_BITS);
  (self.part_id_triangle_index as u32&!y) as i32}
 pub fn part_id(&self)->i32{
  self.part_id_triangle_index>>(31-MAX_NUM_PARTS_IN_BITS)}
}
/// Contact produced for one soft node against one mesh triangle.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct TriangleContact{pub node:usize,pub part_id:i32,
 pub triangle_index:i32,pub normal:Vec3,pub penetration:Scalar,
 pub barycentric:Vec3,pub point:Vec3}
/// btSoftBodyTriangleCallback state.
#[derive(Clone,Debug)]
pub struct SoftBodyTriangleCallback{
 pub soft_body:u64,pub tri_body:u64,pub is_swapped:bool,
 pub aabb_min:Vec3,pub aabb_max:Vec3,
 pub collision_margin_triangle:Scalar,
 pub shape_cache:Vec<TriIndex>,pub triangle_count:usize,
 pub contacts:Vec<TriangleContact>}
impl SoftBodyTriangleCallback{
 pub fn new(soft_body:u64,tri_body:u64,is_swapped:bool)->Self{
  Self{soft_body,tri_body,is_swapped,aabb_min:Vec3::ZERO,aabb_max:Vec3::ZERO,
   collision_margin_triangle:0.0,shape_cache:Vec::new(),triangle_count:0,
   contacts:Vec::new()}}
 pub fn set_time_step_and_counters(&mut self,margin:Scalar,
   aabb_min:Vec3,aabb_max:Vec3){
  self.collision_margin_triangle=margin;
  self.aabb_min=aabb_min;self.aabb_max=aabb_max;
  self.triangle_count=0;self.contacts.clear();}
 pub fn clear_cache(&mut self){self.shape_cache.clear();}
 pub fn aabb(&self)->(Vec3,Vec3){(self.aabb_min,self.aabb_max)}
 pub fn cache_contains(&self,key:TriIndex)->bool{
  self.shape_cache.contains(&key)}
}
#[derive(Clone,Debug)]
pub struct SoftBodyConcaveCollisionAlgorithm{
 pub is_swapped:bool,pub callback:SoftBodyTriangleCallback}
impl SoftBodyConcaveCollisionAlgorithm{
 pub fn new(soft_body:u64,tri_body:u64,is_swapped:bool)->Self{
  Self{is_swapped,callback:SoftBodyTriangleCallback::new(
   soft_body,tri_body,is_swapped)}}
 pub fn clear_cache(&mut self){self.callback.clear_cache();}
 /// getAllContactManifolds: contacts grouped count (manifold stand-in).
 pub fn contact_count(&self)->usize{self.callback.contacts.len()}
}
/// CreateFunc / SwappedCreateFunc: swapped flips body order.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ConcaveCreateFunc{Normal,Swapped}
impl ConcaveCreateFunc{
 pub fn create(&self,body0:u64,body1:u64)->SoftBodyConcaveCollisionAlgorithm{
  match self{
   Self::Normal=>SoftBodyConcaveCollisionAlgorithm::new(body0,body1,false),
   Self::Swapped=>SoftBodyConcaveCollisionAlgorithm::new(body1,body0,true)}}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn tri_index_packing(){
  let t=TriIndex::new(3,12345,Some(9));
  assert_eq!(t.part_id(),3);assert_eq!(t.triangle_index(),12345);
  let t=TriIndex::new(0,0,None);
  assert_eq!(t.part_id(),0);assert_eq!(t.triangle_index(),0);}
 #[test] fn create_funcs_swap(){
  let a=ConcaveCreateFunc::Normal.create(1,2);
  assert!(!a.is_swapped);assert_eq!(a.callback.soft_body,1);
  let b=ConcaveCreateFunc::Swapped.create(1,2);
  assert!(b.is_swapped);assert_eq!(b.callback.soft_body,2);}
 #[test] fn callback_counters_reset(){
  let mut c=SoftBodyTriangleCallback::new(1,2,false);
  c.triangle_count=5;
  c.set_time_step_and_counters(0.01,Vec3::ZERO,Vec3::new(1.0,1.0,1.0));
  assert_eq!(c.triangle_count,0);
  assert_eq!(c.collision_margin_triangle,0.01);}
}
