//! Rust port of Bullet LinearMath `btMotionState.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btMotionState.h";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quat{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
impl Default for Quat{fn default()->Self{Self{x:0.0,y:0.0,z:0.0,w:1.0}}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Transform{pub origin:Vec3,pub rotation:Quat}
impl Transform{pub fn identity()->Self{Self::default()}}
/// btMotionState interface: physics writes, graphics reads (or reverse
/// for kinematic bodies).
pub trait BtMotionState{
 fn get_world_transform(&self)->Transform;
 fn set_world_transform(&mut self,world:Transform);
}
/// Simplest concrete motion state storing the transform verbatim.
#[derive(Clone,Copy,Debug,Default)]
pub struct SimpleMotionState{pub world:Transform}
impl BtMotionState for SimpleMotionState{
 fn get_world_transform(&self)->Transform{self.world}
 fn set_world_transform(&mut self,world:Transform){self.world=world;}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn store(){let mut s=SimpleMotionState::default();
  let t=Transform{origin:Vec3::new(1.0,2.0,3.0),rotation:Quat::default()};
  s.set_world_transform(t);assert_eq!(s.get_world_transform(),t);}}
/// Interpolating motion state: blends previous/current transforms
/// for render interpolation between physics steps.
#[derive(Clone,Copy,Debug,Default)]
pub struct InterpolatingMotionState{
 pub previous:Transform,pub current:Transform,pub alpha:f32}
impl InterpolatingMotionState{
 pub fn interpolated(&self)->Transform{
  let t=self.alpha.clamp(0.0,1.0);
  let o=Vec3::new(
   self.previous.origin.x+(self.current.origin.x-self.previous.origin.x)*t,
   self.previous.origin.y+(self.current.origin.y-self.previous.origin.y)*t,
   self.previous.origin.z+(self.current.origin.z-self.previous.origin.z)*t);
  // nlerp rotation (adequate for small inter-step angles)
  let(p,c)=(self.previous.rotation,self.current.rotation);
  let sign=if p.x*c.x+p.y*c.y+p.z*c.z+p.w*c.w<0.0{-1.0}else{1.0};
  let mut q=Quat{x:p.x+(sign*c.x-p.x)*t,y:p.y+(sign*c.y-p.y)*t,
                 z:p.z+(sign*c.z-p.z)*t,w:p.w+(sign*c.w-p.w)*t};
  let l=(q.x*q.x+q.y*q.y+q.z*q.z+q.w*q.w).sqrt();
  if l>0.0{q.x/=l;q.y/=l;q.z/=l;q.w/=l;}
  Transform{origin:o,rotation:q}}
}
impl BtMotionState for InterpolatingMotionState{
 fn get_world_transform(&self)->Transform{self.interpolated()}
 fn set_world_transform(&mut self,world:Transform){
  self.previous=self.current;self.current=world;}
}
