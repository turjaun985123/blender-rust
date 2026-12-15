//! Rust conversion of upstream Blender file `intern/cycles/util/types_float2.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_float2.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 71;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Float2{pub x:f32,pub y:f32}
pub fn make_float2(x:f32,y:f32)->Float2{Float2{x,y}}
pub fn zero_float2()->Float2{Float2::default()}
pub fn one_float2()->Float2{Float2{x:1 as f32,y:1 as f32}}
impl Float2{
 pub fn splat(s:f32)->Self{Self{x:s,y:s}}
 pub fn to_array(self)->[f32;2]{[self.x,self.y]}
 pub fn from_array(a:[f32;2])->Self{Self{x:a[0],y:a[1]}}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y}
 pub fn len(self)->f32{self.dot(self).sqrt()} pub fn len_squared(self)->f32{self.dot(self)}
 pub fn normalize(self)->Self{let l=self.len();if l>0.0{self/l}else{self}}
 pub fn min(self,o:Self)->Self{Self{x:self.x.min(o.x),y:self.y.min(o.y)}}
 pub fn max(self,o:Self)->Self{Self{x:self.x.max(o.x),y:self.y.max(o.y)}}
 pub fn reduce_min(self)->f32{self.to_array().into_iter().fold(f32::INFINITY,f32::min)}
 pub fn reduce_max(self)->f32{self.to_array().into_iter().fold(f32::NEG_INFINITY,f32::max)}
 pub fn reduce_add(self)->f32{self.to_array().into_iter().sum()}
}
impl std::ops::Add for Float2{type Output=Self;fn add(self,o:Self)->Self{Self{self.x+o.x,self.y+o.y}}}
impl std::ops::Sub for Float2{type Output=Self;fn sub(self,o:Self)->Self{Self{self.x-o.x,self.y-o.y}}}
impl std::ops::Mul for Float2{type Output=Self;fn mul(self,o:Self)->Self{Self{self.x*o.x,self.y*o.y}}}
impl std::ops::Add<f32> for Float2{type Output=Self;fn add(self,s:f32)->Self{Self{self.x+s,self.y+s}}}
impl std::ops::Sub<f32> for Float2{type Output=Self;fn sub(self,s:f32)->Self{Self{self.x-s,self.y-s}}}
impl std::ops::Mul<f32> for Float2{type Output=Self;fn mul(self,s:f32)->Self{Self{self.x*s,self.y*s}}}
impl std::ops::Div<f32> for Float2{type Output=Self;fn div(self,s:f32)->Self{Self{self.x/s,self.y/s}}}
impl std::ops::Neg for Float2{type Output=Self;fn neg(self)->Self{Self{x:-self.x,y:-self.y}}}
impl std::ops::Index<usize> for Float2{type Output=f32;
 fn index(&self,i:usize)->&f32{match i{0=>&self.x,1=>&self.y,_=>panic!("index out of range")}}}

#[cfg(test)] mod tests{use super::*;#[test] fn t(){let a=Float2::splat(2 as f32);
 assert_eq!(a.reduce_add(),4 as f32);assert_eq!((a+a).reduce_add(),8 as f32);}}
