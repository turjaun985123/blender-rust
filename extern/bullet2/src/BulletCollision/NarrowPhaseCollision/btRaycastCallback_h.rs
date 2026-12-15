//! Rust port of `extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btRaycastCallback.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btRaycastCallback.h";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written";
pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)} pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
 pub fn with_axis(mut self,i:usize,v:Scalar)->Self{match i{0=>self.x=v,1=>self.y=v,_=>self.z=v}self}}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}
pub fn clamp(v:Scalar,lo:Scalar,hi:Scalar)->Scalar{v.max(lo).min(hi)}

pub const FLAG_FILTER_BACKFACES:u32=1;
pub const FLAG_KEEP_UNFLIPPED_NORMAL:u32=2;
pub const FLAG_USE_SUBSIMPLEX_CONVEX_CAST_RAYTEST:u32=4;
pub const FLAG_USE_GJK_CONVEX_CAST_RAYTEST:u32=8;
pub const FLAG_USE_SUBSIMPLEX_CONVEX_CAST_PENETRATION:u32=16;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LocalRayResult{pub collision_object:u64,pub part_id:i32,
 pub triangle_index:i32,pub hit_fraction:Scalar,pub hit_normal:Vec3}
/// btCollisionWorld::RayResultCallback interface: needs_collision is the
/// broadphase filter hook; add_single_result returns the fraction up to
/// which further hits are still interesting.
pub trait RayResultCallback{
 fn needs_collision(&self,collision_object:u64,group:u32,mask:u32)->bool{
  let _=collision_object;group&mask!=0}
 fn add_single_result(&mut self,result:LocalRayResult)->Scalar;
 fn has_hit(&self)->bool;}
#[derive(Clone,Debug,PartialEq)]
pub struct TriangleRaycastCallback{pub from:Vec3,pub to:Vec3,pub flags:u32,
 pub hit_fraction:Scalar,pub hit_normal:Vec3}
impl TriangleRaycastCallback{
 pub fn new(from:Vec3,to:Vec3,flags:u32)->Self{Self{from,to,flags,
  hit_fraction:1.0,hit_normal:Vec3::ZERO}}
 pub fn filters_backfaces(&self)->bool{self.flags&FLAG_FILTER_BACKFACES!=0}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct ClosestRayResultCallback{pub from:Vec3,pub to:Vec3,
 pub closest_hit_fraction:Scalar,pub collision_object:Option<u64>,
 pub hit_point:Vec3,pub hit_normal:Vec3,pub flags:u32,
 pub collision_filter_group:u32,pub collision_filter_mask:u32}
impl RayResultCallback for ClosestRayResultCallback{
 fn add_single_result(&mut self,r:LocalRayResult)->Scalar{
  if r.hit_fraction<self.closest_hit_fraction{
   self.closest_hit_fraction=r.hit_fraction;
   self.collision_object=Some(r.collision_object);self.hit_normal=r.hit_normal;
   self.hit_point=self.from+(self.to-self.from)*r.hit_fraction;}
  self.closest_hit_fraction}
 fn has_hit(&self)->bool{self.collision_object.is_some()}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct AllHitsRayResultCallback{pub from:Vec3,pub to:Vec3,
 pub results:Vec<LocalRayResult>,pub flags:u32,
 pub collision_filter_group:u32,pub collision_filter_mask:u32}
impl RayResultCallback for AllHitsRayResultCallback{
 fn add_single_result(&mut self,r:LocalRayResult)->Scalar{self.results.push(r);1.0}
 fn has_hit(&self)->bool{!self.results.is_empty()}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn filter_hook(){let cb=ClosestRayResultCallback::default();
  assert!(cb.needs_collision(1,2,2));assert!(!cb.needs_collision(1,2,4));}}
