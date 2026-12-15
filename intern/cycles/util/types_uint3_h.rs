//! Rust conversion of upstream Blender file `intern/cycles/util/types_uint3.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_uint3.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 91;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Uint3{pub x:u32,pub y:u32,pub z:u32}
pub fn make_uint3(x:u32,y:u32,z:u32)->Uint3{Uint3{x,y,z}}
pub fn zero_uint3()->Uint3{Uint3::default()}
pub fn one_uint3()->Uint3{Uint3{x:1 as u32,y:1 as u32,z:1 as u32}}
impl Uint3{
 pub fn splat(s:u32)->Self{Self{x:s,y:s,z:s}}
 pub fn to_array(self)->[u32;3]{[self.x,self.y,self.z]}
 pub fn from_array(a:[u32;3])->Self{Self{x:a[0],y:a[1],z:a[2]}}
 pub fn dot(self,o:Self)->u32{self.x*o.x+self.y*o.y+self.z*o.z}
 
 
 pub fn min(self,o:Self)->Self{Self{x:std::cmp::min(self.x,o.x),y:std::cmp::min(self.y,o.y),z:std::cmp::min(self.z,o.z)}}
 pub fn max(self,o:Self)->Self{Self{x:std::cmp::max(self.x,o.x),y:std::cmp::max(self.y,o.y),z:std::cmp::max(self.z,o.z)}}
 pub fn reduce_min(self)->u32{self.to_array().into_iter().min().unwrap()}
 pub fn reduce_max(self)->u32{self.to_array().into_iter().max().unwrap()}
 pub fn reduce_add(self)->u32{self.to_array().into_iter().sum()}
}
impl std::ops::Add for Uint3{type Output=Self;fn add(self,o:Self)->Self{Self{self.x+o.x,self.y+o.y,self.z+o.z}}}
impl std::ops::Sub for Uint3{type Output=Self;fn sub(self,o:Self)->Self{Self{self.x-o.x,self.y-o.y,self.z-o.z}}}
impl std::ops::Mul for Uint3{type Output=Self;fn mul(self,o:Self)->Self{Self{self.x*o.x,self.y*o.y,self.z*o.z}}}
impl std::ops::Add<u32> for Uint3{type Output=Self;fn add(self,s:u32)->Self{Self{self.x+s,self.y+s,self.z+s}}}
impl std::ops::Sub<u32> for Uint3{type Output=Self;fn sub(self,s:u32)->Self{Self{self.x-s,self.y-s,self.z-s}}}
impl std::ops::Mul<u32> for Uint3{type Output=Self;fn mul(self,s:u32)->Self{Self{self.x*s,self.y*s,self.z*s}}}
impl std::ops::Div<u32> for Uint3{type Output=Self;fn div(self,s:u32)->Self{Self{self.x/s,self.y/s,self.z/s}}}
impl std::ops::Neg for Uint3{type Output=Self;fn neg(self)->Self{Self{x:self.x.wrapping_neg(),y:self.y.wrapping_neg(),z:self.z.wrapping_neg()}}}
impl std::ops::Index<usize> for Uint3{type Output=u32;
 fn index(&self,i:usize)->&u32{match i{0=>&self.x,1=>&self.y,2=>&self.z,_=>panic!("index out of range")}}}

pub type PackedUint3=Uint3;

#[cfg(test)] mod tests{use super::*;#[test] fn t(){let a=Uint3::splat(2 as u32);
 assert_eq!(a.reduce_add(),6 as u32);assert_eq!((a+a).reduce_add(),12 as u32);}}
