//! Rust conversion of upstream Blender file `intern/cycles/util/types_int3.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_int3.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 158;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Int3{pub x:i32,pub y:i32,pub z:i32}
pub fn make_int3(x:i32,y:i32,z:i32)->Int3{Int3{x,y,z}}
pub fn zero_int3()->Int3{Int3::default()}
pub fn one_int3()->Int3{Int3{x:1 as i32,y:1 as i32,z:1 as i32}}
impl Int3{
 pub fn splat(s:i32)->Self{Self{x:s,y:s,z:s}}
 pub fn to_array(self)->[i32;3]{[self.x,self.y,self.z]}
 pub fn from_array(a:[i32;3])->Self{Self{x:a[0],y:a[1],z:a[2]}}
 pub fn dot(self,o:Self)->i32{self.x*o.x+self.y*o.y+self.z*o.z}
 
 
 pub fn min(self,o:Self)->Self{Self{x:std::cmp::min(self.x,o.x),y:std::cmp::min(self.y,o.y),z:std::cmp::min(self.z,o.z)}}
 pub fn max(self,o:Self)->Self{Self{x:std::cmp::max(self.x,o.x),y:std::cmp::max(self.y,o.y),z:std::cmp::max(self.z,o.z)}}
 pub fn reduce_min(self)->i32{self.to_array().into_iter().min().unwrap()}
 pub fn reduce_max(self)->i32{self.to_array().into_iter().max().unwrap()}
 pub fn reduce_add(self)->i32{self.to_array().into_iter().sum()}
}
impl std::ops::Add for Int3{type Output=Self;fn add(self,o:Self)->Self{Self{self.x+o.x,self.y+o.y,self.z+o.z}}}
impl std::ops::Sub for Int3{type Output=Self;fn sub(self,o:Self)->Self{Self{self.x-o.x,self.y-o.y,self.z-o.z}}}
impl std::ops::Mul for Int3{type Output=Self;fn mul(self,o:Self)->Self{Self{self.x*o.x,self.y*o.y,self.z*o.z}}}
impl std::ops::Add<i32> for Int3{type Output=Self;fn add(self,s:i32)->Self{Self{self.x+s,self.y+s,self.z+s}}}
impl std::ops::Sub<i32> for Int3{type Output=Self;fn sub(self,s:i32)->Self{Self{self.x-s,self.y-s,self.z-s}}}
impl std::ops::Mul<i32> for Int3{type Output=Self;fn mul(self,s:i32)->Self{Self{self.x*s,self.y*s,self.z*s}}}
impl std::ops::Div<i32> for Int3{type Output=Self;fn div(self,s:i32)->Self{Self{self.x/s,self.y/s,self.z/s}}}
impl std::ops::Neg for Int3{type Output=Self;fn neg(self)->Self{Self{x:-self.x,y:-self.y,z:-self.z}}}
impl std::ops::Index<usize> for Int3{type Output=i32;
 fn index(&self,i:usize)->&i32{match i{0=>&self.x,1=>&self.y,2=>&self.z,_=>panic!("index out of range")}}}

pub type PackedInt3=Int3;
pub fn load_int3(p:&[i32;3])->Int3{Int3::from_array(*p)}

#[cfg(test)] mod tests{use super::*;#[test] fn t(){let a=Int3::splat(2 as i32);
 assert_eq!(a.reduce_add(),6 as i32);assert_eq!((a+a).reduce_add(),12 as i32);}}
