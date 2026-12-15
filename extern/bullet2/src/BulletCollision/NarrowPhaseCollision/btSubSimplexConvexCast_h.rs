//! Rust port of `extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btSubSimplexConvexCast.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust
//! reimplementation; original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/NarrowPhaseCollision/btSubSimplexConvexCast.h";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written-partial: declaration surface only; calcTimeOfImpact body lives in the _cpp module";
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

pub trait ConvexShape{fn support(&self,dir:Vec3)->Vec3;}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct CastResult{pub fraction:Scalar,pub normal:Vec3,pub hit_point:Vec3,
 pub iterations:u32}
/// btSubSimplexConvexCast declaration: a convex cast (swept shape A
/// against static B) parameterised by its simplex solver choice.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct SubSimplexConvexCast{pub max_iterations:u32}
impl Default for SubSimplexConvexCast{
 fn default()->Self{Self{max_iterations:32}}}
impl SubSimplexConvexCast{
 pub fn new(max_iterations:u32)->Self{Self{max_iterations:max_iterations.max(1)}}
 /// Signature of calcTimeOfImpact; the algorithm is in the _cpp module.
 /// `lin_vel` is the full sweep displacement (fraction 1 = end pose).
 pub fn calc_time_of_impact<A:ConvexShape,B:ConvexShape>(&self,a:&A,b:&B,
  lin_vel:Vec3)->Option<CastResult>{
  let _=(a,b);if lin_vel.length2()<1e-12{None}else{None}}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn defaults(){assert_eq!(SubSimplexConvexCast::default().max_iterations,32);
  assert_eq!(SubSimplexConvexCast::new(0).max_iterations,1);}}
