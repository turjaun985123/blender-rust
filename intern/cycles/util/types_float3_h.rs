//! Rust conversion of upstream Blender file `intern/cycles/util/types_float3.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_float3.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 200;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float3{pub x:f32,pub y:f32,pub z:f32}
pub fn make_float3(x:f32,y:f32,z:f32)->Float3{Float3{x,y,z}}
pub fn zero_float3()->Float3{Float3::default()}
pub fn one_float3()->Float3{Float3{x:1 as f32,y:1 as f32,z:1 as f32}}
impl Float3{
 pub fn splat(s:f32)->Self{Self{x:s,y:s,z:s}}
 pub fn to_array(self)->[f32;3]{[self.x,self.y,self.z]}
 pub fn from_array(a:[f32;3])->Self{Self{x:a[0],y:a[1],z:a[2]}}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn len(self)->f32{self.dot(self).sqrt()} pub fn len_squared(self)->f32{self.dot(self)}
 pub fn normalize(self)->Self{let l=self.len();if l>0.0{self/l}else{self}}
 pub fn min(self,o:Self)->Self{Self{x:self.x.min(o.x),y:self.y.min(o.y),z:self.z.min(o.z)}}
 pub fn max(self,o:Self)->Self{Self{x:self.x.max(o.x),y:self.y.max(o.y),z:self.z.max(o.z)}}
 pub fn reduce_min(self)->f32{self.to_array().into_iter().fold(f32::INFINITY,f32::min)}
 pub fn reduce_max(self)->f32{self.to_array().into_iter().fold(f32::NEG_INFINITY,f32::max)}
 pub fn reduce_add(self)->f32{self.to_array().into_iter().sum()}
}
impl std::ops::Add for Float3{type Output=Self;fn add(self,o:Self)->Self{Self{self.x+o.x,self.y+o.y,self.z+o.z}}}
impl std::ops::Sub for Float3{type Output=Self;fn sub(self,o:Self)->Self{Self{self.x-o.x,self.y-o.y,self.z-o.z}}}
impl std::ops::Mul for Float3{type Output=Self;fn mul(self,o:Self)->Self{Self{self.x*o.x,self.y*o.y,self.z*o.z}}}
impl std::ops::Add<f32> for Float3{type Output=Self;fn add(self,s:f32)->Self{Self{self.x+s,self.y+s,self.z+s}}}
impl std::ops::Sub<f32> for Float3{type Output=Self;fn sub(self,s:f32)->Self{Self{self.x-s,self.y-s,self.z-s}}}
impl std::ops::Mul<f32> for Float3{type Output=Self;fn mul(self,s:f32)->Self{Self{self.x*s,self.y*s,self.z*s}}}
impl std::ops::Div<f32> for Float3{type Output=Self;fn div(self,s:f32)->Self{Self{self.x/s,self.y/s,self.z/s}}}
impl std::ops::Neg for Float3{type Output=Self;fn neg(self)->Self{Self{x:-self.x,y:-self.y,z:-self.z}}}
impl std::ops::Index<usize> for Float3{type Output=f32;
 fn index(&self,i:usize)->&f32{match i{0=>&self.x,1=>&self.y,2=>&self.z,_=>panic!("index out of range")}}}

pub type PackedFloat3=Float3;
pub fn cross(a:Float3,b:Float3)->Float3{make_float3(a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x)}
pub fn make_float3_from_float2(v:Float2Standin,z:f32)->Float3{make_float3(v.x,v.y,z)}

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float2Standin{pub x:f32,pub y:f32}
pub fn load_float3(p:&[f32;3])->Float3{Float3::from_array(*p)}
pub fn store_float3(v:Float3)->[f32;3]{v.to_array()}

#[cfg(test)] mod tests{use super::*;#[test] fn t(){let a=Float3::splat(2 as f32);
 assert_eq!(a.reduce_add(),6 as f32);assert_eq!((a+a).reduce_add(),12 as f32);}}
