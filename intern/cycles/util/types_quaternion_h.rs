//! Rust conversion of upstream Blender file `intern/cycles/util/types_quaternion.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_quaternion.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 28;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq)] pub struct Quaternion{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
impl Default for Quaternion{fn default()->Self{Self{x:0.0,y:0.0,z:0.0,w:1.0}}}
impl Quaternion{
 pub fn identity()->Self{Self::default()}
 pub fn from_axis_angle(axis:[f32;3],angle:f32)->Self{
  let l=(axis[0]*axis[0]+axis[1]*axis[1]+axis[2]*axis[2]).sqrt();
  if l==0.0{return Self::identity();}
  let s=(angle*0.5).sin()/l;
  Self{x:axis[0]*s,y:axis[1]*s,z:axis[2]*s,w:(angle*0.5).cos()}}
 pub fn conjugate(self)->Self{Self{x:-self.x,y:-self.y,z:-self.z,w:self.w}}
 pub fn norm(self)->f32{(self.x*self.x+self.y*self.y+self.z*self.z+self.w*self.w).sqrt()}
 pub fn normalize(self)->Self{let n=self.norm();
  if n>0.0{Self{x:self.x/n,y:self.y/n,z:self.z/n,w:self.w/n}}else{self}}
 pub fn inverse(self)->Self{let n2=self.norm()*self.norm();
  if n2>0.0{let c=self.conjugate();Self{x:c.x/n2,y:c.y/n2,z:c.z/n2,w:c.w/n2}}else{self}}
 pub fn rotate(self,v:[f32;3])->[f32;3]{
  let qv=[self.x,self.y,self.z];
  let uv=[qv[1]*v[2]-qv[2]*v[1],qv[2]*v[0]-qv[0]*v[2],qv[0]*v[1]-qv[1]*v[0]];
  let uuv=[qv[1]*uv[2]-qv[2]*uv[1],qv[2]*uv[0]-qv[0]*uv[2],qv[0]*uv[1]-qv[1]*uv[0]];
  [v[0]+2.0*(self.w*uv[0]+uuv[0]),v[1]+2.0*(self.w*uv[1]+uuv[1]),v[2]+2.0*(self.w*uv[2]+uuv[2])]}}
impl std::ops::Mul for Quaternion{type Output=Self;fn mul(self,o:Self)->Self{
 Self{w:self.w*o.w-self.x*o.x-self.y*o.y-self.z*o.z,
  x:self.w*o.x+self.x*o.w+self.y*o.z-self.z*o.y,
  y:self.w*o.y-self.x*o.z+self.y*o.w+self.z*o.x,
  z:self.w*o.z+self.x*o.y-self.y*o.x+self.z*o.w}}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){
 let q=Quaternion::from_axis_angle([0.0,0.0,1.0],std::f32::consts::FRAC_PI_2);
 let v=q.rotate([1.0,0.0,0.0]);assert!(v[0].abs()<1e-5&&(v[1]-1.0).abs()<1e-5);}}
