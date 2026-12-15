//! Rust conversion of upstream Blender file `intern/cycles/util/types_int2.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_int2.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 44;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Int2{pub x:i32,pub y:i32}
pub fn make_int2(x:i32,y:i32)->Int2{Int2{x,y}}
pub fn zero_int2()->Int2{Int2::default()}
pub fn one_int2()->Int2{Int2{x:1 as i32,y:1 as i32}}
impl Int2{
 pub fn splat(s:i32)->Self{Self{x:s,y:s}}
 pub fn to_array(self)->[i32;2]{[self.x,self.y]}
 pub fn from_array(a:[i32;2])->Self{Self{x:a[0],y:a[1]}}
 pub fn dot(self,o:Self)->i32{self.x*o.x+self.y*o.y}
 
 
 pub fn min(self,o:Self)->Self{Self{x:std::cmp::min(self.x,o.x),y:std::cmp::min(self.y,o.y)}}
 pub fn max(self,o:Self)->Self{Self{x:std::cmp::max(self.x,o.x),y:std::cmp::max(self.y,o.y)}}
 pub fn reduce_min(self)->i32{self.to_array().into_iter().min().unwrap()}
 pub fn reduce_max(self)->i32{self.to_array().into_iter().max().unwrap()}
 pub fn reduce_add(self)->i32{self.to_array().into_iter().sum()}
}
impl std::ops::Add for Int2{type Output=Self;fn add(self,o:Self)->Self{Self{self.x+o.x,self.y+o.y}}}
impl std::ops::Sub for Int2{type Output=Self;fn sub(self,o:Self)->Self{Self{self.x-o.x,self.y-o.y}}}
impl std::ops::Mul for Int2{type Output=Self;fn mul(self,o:Self)->Self{Self{self.x*o.x,self.y*o.y}}}
impl std::ops::Add<i32> for Int2{type Output=Self;fn add(self,s:i32)->Self{Self{self.x+s,self.y+s}}}
impl std::ops::Sub<i32> for Int2{type Output=Self;fn sub(self,s:i32)->Self{Self{self.x-s,self.y-s}}}
impl std::ops::Mul<i32> for Int2{type Output=Self;fn mul(self,s:i32)->Self{Self{self.x*s,self.y*s}}}
impl std::ops::Div<i32> for Int2{type Output=Self;fn div(self,s:i32)->Self{Self{self.x/s,self.y/s}}}
impl std::ops::Neg for Int2{type Output=Self;fn neg(self)->Self{Self{x:-self.x,y:-self.y}}}
impl std::ops::Index<usize> for Int2{type Output=i32;
 fn index(&self,i:usize)->&i32{match i{0=>&self.x,1=>&self.y,_=>panic!("index out of range")}}}

#[cfg(test)] mod tests{use super::*;#[test] fn t(){let a=Int2::splat(2 as i32);
 assert_eq!(a.reduce_add(),4 as i32);assert_eq!((a+a).reduce_add(),8 as i32);}}
