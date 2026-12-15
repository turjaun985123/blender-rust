//! Rust conversion of upstream Blender file `intern/cycles/util/types_float4.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_float4.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 169;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float4{pub x:f32,pub y:f32,pub z:f32,pub w:f32}
pub fn make_float4(x:f32,y:f32,z:f32,w:f32)->Float4{Float4{x,y,z,w}}
pub fn zero_float4()->Float4{Float4::default()}
pub fn one_float4()->Float4{Float4{x:1 as f32,y:1 as f32,z:1 as f32,w:1 as f32}}
impl Float4{
 pub fn splat(s:f32)->Self{Self{x:s,y:s,z:s,w:s}}
 pub fn to_array(self)->[f32;4]{[self.x,self.y,self.z,self.w]}
 pub fn from_array(a:[f32;4])->Self{Self{x:a[0],y:a[1],z:a[2],w:a[3]}}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z+self.w*o.w}
 pub fn len(self)->f32{self.dot(self).sqrt()} pub fn len_squared(self)->f32{self.dot(self)}
 pub fn normalize(self)->Self{let l=self.len();if l>0.0{self/l}else{self}}
 pub fn min(self,o:Self)->Self{Self{x:self.x.min(o.x),y:self.y.min(o.y),z:self.z.min(o.z),w:self.w.min(o.w)}}
 pub fn max(self,o:Self)->Self{Self{x:self.x.max(o.x),y:self.y.max(o.y),z:self.z.max(o.z),w:self.w.max(o.w)}}
 pub fn reduce_min(self)->f32{self.to_array().into_iter().fold(f32::INFINITY,f32::min)}
 pub fn reduce_max(self)->f32{self.to_array().into_iter().fold(f32::NEG_INFINITY,f32::max)}
 pub fn reduce_add(self)->f32{self.to_array().into_iter().sum()}
}
impl std::ops::Add for Float4{type Output=Self;fn add(self,o:Self)->Self{Self{self.x+o.x,self.y+o.y,self.z+o.z,self.w+o.w}}}
impl std::ops::Sub for Float4{type Output=Self;fn sub(self,o:Self)->Self{Self{self.x-o.x,self.y-o.y,self.z-o.z,self.w-o.w}}}
impl std::ops::Mul for Float4{type Output=Self;fn mul(self,o:Self)->Self{Self{self.x*o.x,self.y*o.y,self.z*o.z,self.w*o.w}}}
impl std::ops::Add<f32> for Float4{type Output=Self;fn add(self,s:f32)->Self{Self{self.x+s,self.y+s,self.z+s,self.w+s}}}
impl std::ops::Sub<f32> for Float4{type Output=Self;fn sub(self,s:f32)->Self{Self{self.x-s,self.y-s,self.z-s,self.w-s}}}
impl std::ops::Mul<f32> for Float4{type Output=Self;fn mul(self,s:f32)->Self{Self{self.x*s,self.y*s,self.z*s,self.w*s}}}
impl std::ops::Div<f32> for Float4{type Output=Self;fn div(self,s:f32)->Self{Self{self.x/s,self.y/s,self.z/s,self.w/s}}}
impl std::ops::Neg for Float4{type Output=Self;fn neg(self)->Self{Self{x:-self.x,y:-self.y,z:-self.z,w:-self.w}}}
impl std::ops::Index<usize> for Float4{type Output=f32;
 fn index(&self,i:usize)->&f32{match i{0=>&self.x,1=>&self.y,2=>&self.z,3=>&self.w,_=>panic!("index out of range")}}}

pub type PackedFloat4=Float4;
pub fn make_float4_from_float3(v:Float3Standin,w:f32)->Float4{make_float4(v.x,v.y,v.z,w)}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float3Standin{pub x:f32,pub y:f32,pub z:f32}
pub fn xyz(v:Float4)->Float3Standin{Float3Standin{x:v.x,y:v.y,z:v.z}}

#[cfg(test)] mod tests{use super::*;#[test] fn t(){let a=Float4::splat(2 as f32);
 assert_eq!(a.reduce_add(),8 as f32);assert_eq!((a+a).reduce_add(),16 as f32);}}
