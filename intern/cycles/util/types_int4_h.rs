//! Rust conversion of upstream Blender file `intern/cycles/util/types_int4.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_int4.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 91;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Int4{pub x:i32,pub y:i32,pub z:i32,pub w:i32}
pub fn make_int4(x:i32,y:i32,z:i32,w:i32)->Int4{Int4{x,y,z,w}}
pub fn zero_int4()->Int4{Int4::default()}
pub fn one_int4()->Int4{Int4{x:1 as i32,y:1 as i32,z:1 as i32,w:1 as i32}}
impl Int4{
 pub fn splat(s:i32)->Self{Self{x:s,y:s,z:s,w:s}}
 pub fn to_array(self)->[i32;4]{[self.x,self.y,self.z,self.w]}
 pub fn from_array(a:[i32;4])->Self{Self{x:a[0],y:a[1],z:a[2],w:a[3]}}
 pub fn dot(self,o:Self)->i32{self.x*o.x+self.y*o.y+self.z*o.z+self.w*o.w}
 
 
 pub fn min(self,o:Self)->Self{Self{x:std::cmp::min(self.x,o.x),y:std::cmp::min(self.y,o.y),z:std::cmp::min(self.z,o.z),w:std::cmp::min(self.w,o.w)}}
 pub fn max(self,o:Self)->Self{Self{x:std::cmp::max(self.x,o.x),y:std::cmp::max(self.y,o.y),z:std::cmp::max(self.z,o.z),w:std::cmp::max(self.w,o.w)}}
 pub fn reduce_min(self)->i32{self.to_array().into_iter().min().unwrap()}
 pub fn reduce_max(self)->i32{self.to_array().into_iter().max().unwrap()}
 pub fn reduce_add(self)->i32{self.to_array().into_iter().sum()}
}
impl std::ops::Add for Int4{type Output=Self;fn add(self,o:Self)->Self{Self{self.x+o.x,self.y+o.y,self.z+o.z,self.w+o.w}}}
impl std::ops::Sub for Int4{type Output=Self;fn sub(self,o:Self)->Self{Self{self.x-o.x,self.y-o.y,self.z-o.z,self.w-o.w}}}
impl std::ops::Mul for Int4{type Output=Self;fn mul(self,o:Self)->Self{Self{self.x*o.x,self.y*o.y,self.z*o.z,self.w*o.w}}}
impl std::ops::Add<i32> for Int4{type Output=Self;fn add(self,s:i32)->Self{Self{self.x+s,self.y+s,self.z+s,self.w+s}}}
impl std::ops::Sub<i32> for Int4{type Output=Self;fn sub(self,s:i32)->Self{Self{self.x-s,self.y-s,self.z-s,self.w-s}}}
impl std::ops::Mul<i32> for Int4{type Output=Self;fn mul(self,s:i32)->Self{Self{self.x*s,self.y*s,self.z*s,self.w*s}}}
impl std::ops::Div<i32> for Int4{type Output=Self;fn div(self,s:i32)->Self{Self{self.x/s,self.y/s,self.z/s,self.w/s}}}
impl std::ops::Neg for Int4{type Output=Self;fn neg(self)->Self{Self{x:-self.x,y:-self.y,z:-self.z,w:-self.w}}}
impl std::ops::Index<usize> for Int4{type Output=i32;
 fn index(&self,i:usize)->&i32{match i{0=>&self.x,1=>&self.y,2=>&self.z,3=>&self.w,_=>panic!("index out of range")}}}

#[cfg(test)] mod tests{use super::*;#[test] fn t(){let a=Int4::splat(2 as i32);
 assert_eq!(a.reduce_add(),8 as i32);assert_eq!((a+a).reduce_add(),16 as i32);}}
