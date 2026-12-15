//! Rust conversion of upstream Blender file `intern/cycles/util/types_float3x3.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_float3x3.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 122;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float3{pub x:f32,pub y:f32,pub z:f32}
pub fn make_float3(x:f32,y:f32,z:f32)->Float3{Float3{x,y,z}}
fn dot(a:Float3,b:Float3)->f32{a.x*b.x+a.y*b.y+a.z*b.z}
fn cross(a:Float3,b:Float3)->Float3{make_float3(a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x)}
/// 3x3 matrix, rows x/y/z.
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float3x3{pub x:Float3,pub y:Float3,pub z:Float3}
pub type PackedFloat3x3=Float3x3;
impl Float3x3{
 pub fn identity()->Self{Self{x:make_float3(1.0,0.0,0.0),y:make_float3(0.0,1.0,0.0),z:make_float3(0.0,0.0,1.0)}}
 pub fn from_rows(x:Float3,y:Float3,z:Float3)->Self{Self{x,y,z}}
 pub fn from_frame(x:Float3,y:Float3,z:Float3)->Self{
  // Coordinate-system constructor: basis vectors become columns.
  Self{x:make_float3(x.x,y.x,z.x),y:make_float3(x.y,y.y,z.y),z:make_float3(x.z,y.z,z.z)}}
 pub fn transpose(self)->Self{Self{
  x:make_float3(self.x.x,self.y.x,self.z.x),y:make_float3(self.x.y,self.y.y,self.z.y),
  z:make_float3(self.x.z,self.y.z,self.z.z)}}
 pub fn determinant(self)->f32{dot(self.x,cross(self.y,self.z))}
 pub fn inverse(self)->Self{
  let r0=cross(self.y,self.z);let r1=cross(self.z,self.x);let r2=cross(self.x,self.y);
  let det=dot(self.x,r0);if det==0.0{return Self::identity();}
  let inv=1.0/det;
  Self{x:make_float3(r0.x*inv,r1.x*inv,r2.x*inv),
       y:make_float3(r0.y*inv,r1.y*inv,r2.y*inv),
       z:make_float3(r0.z*inv,r1.z*inv,r2.z*inv)}}
 pub fn mul_vec(self,v:Float3)->Float3{make_float3(dot(self.x,v),dot(self.y,v),dot(self.z,v))}}
impl std::ops::Mul for Float3x3{type Output=Self;fn mul(self,o:Self)->Self{
 let t=o.transpose();
 Self{x:make_float3(dot(self.x,t.x),dot(self.x,t.y),dot(self.x,t.z)),
      y:make_float3(dot(self.y,t.x),dot(self.y,t.y),dot(self.y,t.z)),
      z:make_float3(dot(self.z,t.x),dot(self.z,t.y),dot(self.z,t.z))}}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){
 let m=Float3x3::from_rows(make_float3(2.0,0.0,0.0),make_float3(0.0,4.0,0.0),make_float3(0.0,0.0,1.0));
 assert_eq!(m.inverse().x.x,0.5);assert_eq!(m.determinant(),8.0);}}
