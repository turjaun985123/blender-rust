//! Rust conversion of upstream Blender file `intern/cycles/util/types_uchar2.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_uchar2.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 39;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Uchar2{pub x:u8,pub y:u8}
pub fn make_uchar2(x:u8,y:u8)->Uchar2{Uchar2{x,y}}
pub fn zero_uchar2()->Uchar2{Uchar2::default()}
pub fn one_uchar2()->Uchar2{Uchar2{x:1 as u8,y:1 as u8}}
impl Uchar2{
 pub fn splat(s:u8)->Self{Self{x:s,y:s}}
 pub fn to_array(self)->[u8;2]{[self.x,self.y]}
 pub fn from_array(a:[u8;2])->Self{Self{x:a[0],y:a[1]}}
 pub fn dot(self,o:Self)->u8{self.x*o.x+self.y*o.y}
 
 
 pub fn min(self,o:Self)->Self{Self{x:std::cmp::min(self.x,o.x),y:std::cmp::min(self.y,o.y)}}
 pub fn max(self,o:Self)->Self{Self{x:std::cmp::max(self.x,o.x),y:std::cmp::max(self.y,o.y)}}
 pub fn reduce_min(self)->u8{self.to_array().into_iter().min().unwrap()}
 pub fn reduce_max(self)->u8{self.to_array().into_iter().max().unwrap()}
 pub fn reduce_add(self)->u8{self.to_array().into_iter().sum()}
}
impl std::ops::Add for Uchar2{type Output=Self;fn add(self,o:Self)->Self{Self{self.x+o.x,self.y+o.y}}}
impl std::ops::Sub for Uchar2{type Output=Self;fn sub(self,o:Self)->Self{Self{self.x-o.x,self.y-o.y}}}
impl std::ops::Mul for Uchar2{type Output=Self;fn mul(self,o:Self)->Self{Self{self.x*o.x,self.y*o.y}}}
impl std::ops::Add<u8> for Uchar2{type Output=Self;fn add(self,s:u8)->Self{Self{self.x+s,self.y+s}}}
impl std::ops::Sub<u8> for Uchar2{type Output=Self;fn sub(self,s:u8)->Self{Self{self.x-s,self.y-s}}}
impl std::ops::Mul<u8> for Uchar2{type Output=Self;fn mul(self,s:u8)->Self{Self{self.x*s,self.y*s}}}
impl std::ops::Div<u8> for Uchar2{type Output=Self;fn div(self,s:u8)->Self{Self{self.x/s,self.y/s}}}
impl std::ops::Neg for Uchar2{type Output=Self;fn neg(self)->Self{Self{x:self.x.wrapping_neg(),y:self.y.wrapping_neg()}}}
impl std::ops::Index<usize> for Uchar2{type Output=u8;
 fn index(&self,i:usize)->&u8{match i{0=>&self.x,1=>&self.y,_=>panic!("index out of range")}}}

#[cfg(test)] mod tests{use super::*;#[test] fn t(){let a=Uchar2::splat(2 as u8);
 assert_eq!(a.reduce_add(),4 as u8);assert_eq!((a+a).reduce_add(),8 as u8);}}
