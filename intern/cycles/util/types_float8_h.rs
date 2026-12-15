//! Rust conversion of upstream Blender file `intern/cycles/util/types_float8.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_float8.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 134;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: AVX 8-lane register type; lane semantics modelled";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vfloat8{pub v0:f32,pub v1:f32,pub v2:f32,pub v3:f32,pub v4:f32,pub v5:f32,pub v6:f32,pub v7:f32}
pub fn make_vfloat8(v0:f32,v1:f32,v2:f32,v3:f32,v4:f32,v5:f32,v6:f32,v7:f32)->Vfloat8{Vfloat8{v0,v1,v2,v3,v4,v5,v6,v7}}
pub fn zero_vfloat8()->Vfloat8{Vfloat8::default()}
pub fn one_vfloat8()->Vfloat8{Vfloat8{v0:1 as f32,v1:1 as f32,v2:1 as f32,v3:1 as f32,v4:1 as f32,v5:1 as f32,v6:1 as f32,v7:1 as f32}}
impl Vfloat8{
 pub fn splat(s:f32)->Self{Self{v0:s,v1:s,v2:s,v3:s,v4:s,v5:s,v6:s,v7:s}}
 pub fn to_array(self)->[f32;8]{[self.v0,self.v1,self.v2,self.v3,self.v4,self.v5,self.v6,self.v7]}
 pub fn from_array(a:[f32;8])->Self{Self{v0:a[0],v1:a[1],v2:a[2],v3:a[3],v4:a[4],v5:a[5],v6:a[6],v7:a[7]}}
 pub fn dot(self,o:Self)->f32{self.v0*o.v0+self.v1*o.v1+self.v2*o.v2+self.v3*o.v3+self.v4*o.v4+self.v5*o.v5+self.v6*o.v6+self.v7*o.v7}
 pub fn len(self)->f32{self.dot(self).sqrt()} pub fn len_squared(self)->f32{self.dot(self)}
 pub fn normalize(self)->Self{let l=self.len();if l>0.0{self/l}else{self}}
 pub fn min(self,o:Self)->Self{Self{v0:self.v0.min(o.v0),v1:self.v1.min(o.v1),v2:self.v2.min(o.v2),v3:self.v3.min(o.v3),v4:self.v4.min(o.v4),v5:self.v5.min(o.v5),v6:self.v6.min(o.v6),v7:self.v7.min(o.v7)}}
 pub fn max(self,o:Self)->Self{Self{v0:self.v0.max(o.v0),v1:self.v1.max(o.v1),v2:self.v2.max(o.v2),v3:self.v3.max(o.v3),v4:self.v4.max(o.v4),v5:self.v5.max(o.v5),v6:self.v6.max(o.v6),v7:self.v7.max(o.v7)}}
 pub fn reduce_min(self)->f32{self.to_array().into_iter().fold(f32::INFINITY,f32::min)}
 pub fn reduce_max(self)->f32{self.to_array().into_iter().fold(f32::NEG_INFINITY,f32::max)}
 pub fn reduce_add(self)->f32{self.to_array().into_iter().sum()}
}
impl std::ops::Add for Vfloat8{type Output=Self;fn add(self,o:Self)->Self{Self{self.v0+o.v0,self.v1+o.v1,self.v2+o.v2,self.v3+o.v3,self.v4+o.v4,self.v5+o.v5,self.v6+o.v6,self.v7+o.v7}}}
impl std::ops::Sub for Vfloat8{type Output=Self;fn sub(self,o:Self)->Self{Self{self.v0-o.v0,self.v1-o.v1,self.v2-o.v2,self.v3-o.v3,self.v4-o.v4,self.v5-o.v5,self.v6-o.v6,self.v7-o.v7}}}
impl std::ops::Mul for Vfloat8{type Output=Self;fn mul(self,o:Self)->Self{Self{self.v0*o.v0,self.v1*o.v1,self.v2*o.v2,self.v3*o.v3,self.v4*o.v4,self.v5*o.v5,self.v6*o.v6,self.v7*o.v7}}}
impl std::ops::Add<f32> for Vfloat8{type Output=Self;fn add(self,s:f32)->Self{Self{self.v0+s,self.v1+s,self.v2+s,self.v3+s,self.v4+s,self.v5+s,self.v6+s,self.v7+s}}}
impl std::ops::Sub<f32> for Vfloat8{type Output=Self;fn sub(self,s:f32)->Self{Self{self.v0-s,self.v1-s,self.v2-s,self.v3-s,self.v4-s,self.v5-s,self.v6-s,self.v7-s}}}
impl std::ops::Mul<f32> for Vfloat8{type Output=Self;fn mul(self,s:f32)->Self{Self{self.v0*s,self.v1*s,self.v2*s,self.v3*s,self.v4*s,self.v5*s,self.v6*s,self.v7*s}}}
impl std::ops::Div<f32> for Vfloat8{type Output=Self;fn div(self,s:f32)->Self{Self{self.v0/s,self.v1/s,self.v2/s,self.v3/s,self.v4/s,self.v5/s,self.v6/s,self.v7/s}}}
impl std::ops::Neg for Vfloat8{type Output=Self;fn neg(self)->Self{Self{v0:-self.v0,v1:-self.v1,v2:-self.v2,v3:-self.v3,v4:-self.v4,v5:-self.v5,v6:-self.v6,v7:-self.v7}}}
impl std::ops::Index<usize> for Vfloat8{type Output=f32;
 fn index(&self,i:usize)->&f32{match i{0=>&self.v0,1=>&self.v1,2=>&self.v2,3=>&self.v3,4=>&self.v4,5=>&self.v5,6=>&self.v6,7=>&self.v7,_=>panic!("index out of range")}}}

#[cfg(test)] mod tests{use super::*;#[test] fn t(){let a=Vfloat8::splat(2 as f32);
 assert_eq!(a.reduce_add(),16 as f32);assert_eq!((a+a).reduce_add(),32 as f32);}}
