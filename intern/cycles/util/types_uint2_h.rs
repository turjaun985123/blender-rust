//! Rust conversion of upstream Blender file `intern/cycles/util/types_uint2.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_uint2.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 37;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Uint2{pub x:u32,pub y:u32}
pub fn make_uint2(x:u32,y:u32)->Uint2{Uint2{x,y}}
pub fn zero_uint2()->Uint2{Uint2::default()}
pub fn one_uint2()->Uint2{Uint2{x:1 as u32,y:1 as u32}}
impl Uint2{
 pub fn splat(s:u32)->Self{Self{x:s,y:s}}
 pub fn to_array(self)->[u32;2]{[self.x,self.y]}
 pub fn from_array(a:[u32;2])->Self{Self{x:a[0],y:a[1]}}
 pub fn dot(self,o:Self)->u32{self.x*o.x+self.y*o.y}
 
 
 pub fn min(self,o:Self)->Self{Self{x:std::cmp::min(self.x,o.x),y:std::cmp::min(self.y,o.y)}}
 pub fn max(self,o:Self)->Self{Self{x:std::cmp::max(self.x,o.x),y:std::cmp::max(self.y,o.y)}}
 pub fn reduce_min(self)->u32{self.to_array().into_iter().min().unwrap()}
 pub fn reduce_max(self)->u32{self.to_array().into_iter().max().unwrap()}
 pub fn reduce_add(self)->u32{self.to_array().into_iter().sum()}
}
impl std::ops::Add for Uint2{type Output=Self;fn add(self,o:Self)->Self{Self{self.x+o.x,self.y+o.y}}}
impl std::ops::Sub for Uint2{type Output=Self;fn sub(self,o:Self)->Self{Self{self.x-o.x,self.y-o.y}}}
impl std::ops::Mul for Uint2{type Output=Self;fn mul(self,o:Self)->Self{Self{self.x*o.x,self.y*o.y}}}
impl std::ops::Add<u32> for Uint2{type Output=Self;fn add(self,s:u32)->Self{Self{self.x+s,self.y+s}}}
impl std::ops::Sub<u32> for Uint2{type Output=Self;fn sub(self,s:u32)->Self{Self{self.x-s,self.y-s}}}
impl std::ops::Mul<u32> for Uint2{type Output=Self;fn mul(self,s:u32)->Self{Self{self.x*s,self.y*s}}}
impl std::ops::Div<u32> for Uint2{type Output=Self;fn div(self,s:u32)->Self{Self{self.x/s,self.y/s}}}
impl std::ops::Neg for Uint2{type Output=Self;fn neg(self)->Self{Self{x:self.x.wrapping_neg(),y:self.y.wrapping_neg()}}}
impl std::ops::Index<usize> for Uint2{type Output=u32;
 fn index(&self,i:usize)->&u32{match i{0=>&self.x,1=>&self.y,_=>panic!("index out of range")}}}

#[cfg(test)] mod tests{use super::*;#[test] fn t(){let a=Uint2::splat(2 as u32);
 assert_eq!(a.reduce_add(),4 as u32);assert_eq!((a+a).reduce_add(),8 as u32);}}
