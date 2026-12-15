//! Rust port of Bullet LinearMath `btDefaultMotionState.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btDefaultMotionState.h";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{
 pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->f32{self.dot(self)}
 pub fn length(self)->f32{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>0.0{self.scale(1.0/l)}else{Self::default()}}
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Quat{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
impl Default for Quat{fn default()->Self{Self{x:0.0,y:0.0,z:0.0,w:1.0}}}
impl Quat{
 pub fn mul(self,o:Self)->Self{Self{
  x:self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
  y:self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
  z:self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w,
  w:self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z}}
 pub fn inverse(self)->Self{Self{x:-self.x,y:-self.y,z:-self.z,w:self.w}}
 pub fn rotate(self,v:Vec3)->Vec3{
  let q=Vec3::new(self.x,self.y,self.z);
  v.add(q.cross(v).scale(2.0*self.w)).add(q.cross(q.cross(v)).scale(2.0))}
}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Transform{pub origin:Vec3,pub rotation:Quat}
impl Transform{
 pub fn identity()->Self{Self::default()}
 pub fn apply(&self,p:Vec3)->Vec3{self.rotation.rotate(p).add(self.origin)}
 pub fn inverse(&self)->Self{let r=self.rotation.inverse();
  Self{origin:r.rotate(self.origin.scale(-1.0)),rotation:r}}
 pub fn mul(&self,o:&Self)->Self{
  Self{origin:self.apply(o.origin),rotation:self.rotation.mul(o.rotation)}}
}
/// btDefaultMotionState: graphics transform = world * center-of-mass offset^-1.
#[derive(Clone,Copy,Debug,Default)]
pub struct BtDefaultMotionState{
 pub graphics_world_trans:Transform,
 pub center_of_mass_offset:Transform,
 pub start_world_trans:Transform}
impl BtDefaultMotionState{
 pub fn new(start:Transform)->Self{Self{graphics_world_trans:start,
  center_of_mass_offset:Transform::identity(),start_world_trans:start}}
 pub fn with_offset(start:Transform,offset:Transform)->Self{
  Self{graphics_world_trans:start,center_of_mass_offset:offset,start_world_trans:start}}
 pub fn get_world_transform(&self)->Transform{
  self.graphics_world_trans.mul(&self.center_of_mass_offset)}
 pub fn set_world_transform(&mut self,world:Transform){
  self.graphics_world_trans=world.mul(&self.center_of_mass_offset.inverse());}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn round_trip(){
  let off=Transform{origin:Vec3::new(1.0,0.0,0.0),rotation:Quat::default()};
  let mut ms=BtDefaultMotionState::with_offset(Transform::identity(),off);
  let world=Transform{origin:Vec3::new(0.0,5.0,0.0),rotation:Quat::default()};
  ms.set_world_transform(world);
  assert_eq!(ms.get_world_transform().origin,world.origin);
  assert_eq!(ms.graphics_world_trans.origin,Vec3::new(-1.0,5.0,0.0));}}
