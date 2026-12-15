//! Rust conversion of upstream Blender file `intern/cycles/util/types_uchar3.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_uchar3.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 39;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Uchar3{pub x:u8,pub y:u8,pub z:u8}
pub fn make_uchar3(x:u8,y:u8,z:u8)->Uchar3{Uchar3{x,y,z}}
pub fn zero_uchar3()->Uchar3{Uchar3::default()}
pub fn one_uchar3()->Uchar3{Uchar3{x:1 as u8,y:1 as u8,z:1 as u8}}
impl Uchar3{
 pub fn splat(s:u8)->Self{Self{x:s,y:s,z:s}}
 pub fn to_array(self)->[u8;3]{[self.x,self.y,self.z]}
 pub fn from_array(a:[u8;3])->Self{Self{x:a[0],y:a[1],z:a[2]}}
 pub fn dot(self,o:Self)->u8{self.x*o.x+self.y*o.y+self.z*o.z}
 
 
 pub fn min(self,o:Self)->Self{Self{x:std::cmp::min(self.x,o.x),y:std::cmp::min(self.y,o.y),z:std::cmp::min(self.z,o.z)}}
 pub fn max(self,o:Self)->Self{Self{x:std::cmp::max(self.x,o.x),y:std::cmp::max(self.y,o.y),z:std::cmp::max(self.z,o.z)}}
 pub fn reduce_min(self)->u8{self.to_array().into_iter().min().unwrap()}
 pub fn reduce_max(self)->u8{self.to_array().into_iter().max().unwrap()}
 pub fn reduce_add(self)->u8{self.to_array().into_iter().sum()}
}
impl std::ops::Add for Uchar3{type Output=Self;fn add(self,o:Self)->Self{Self{self.x+o.x,self.y+o.y,self.z+o.z}}}
impl std::ops::Sub for Uchar3{type Output=Self;fn sub(self,o:Self)->Self{Self{self.x-o.x,self.y-o.y,self.z-o.z}}}
impl std::ops::Mul for Uchar3{type Output=Self;fn mul(self,o:Self)->Self{Self{self.x*o.x,self.y*o.y,self.z*o.z}}}
impl std::ops::Add<u8> for Uchar3{type Output=Self;fn add(self,s:u8)->Self{Self{self.x+s,self.y+s,self.z+s}}}
impl std::ops::Sub<u8> for Uchar3{type Output=Self;fn sub(self,s:u8)->Self{Self{self.x-s,self.y-s,self.z-s}}}
impl std::ops::Mul<u8> for Uchar3{type Output=Self;fn mul(self,s:u8)->Self{Self{self.x*s,self.y*s,self.z*s}}}
impl std::ops::Div<u8> for Uchar3{type Output=Self;fn div(self,s:u8)->Self{Self{self.x/s,self.y/s,self.z/s}}}
impl std::ops::Neg for Uchar3{type Output=Self;fn neg(self)->Self{Self{x:self.x.wrapping_neg(),y:self.y.wrapping_neg(),z:self.z.wrapping_neg()}}}
impl std::ops::Index<usize> for Uchar3{type Output=u8;
 fn index(&self,i:usize)->&u8{match i{0=>&self.x,1=>&self.y,2=>&self.z,_=>panic!("index out of range")}}}

#[cfg(test)] mod tests{use super::*;#[test] fn t(){let a=Uchar3::splat(2 as u8);
 assert_eq!(a.reduce_add(),6 as u8);assert_eq!((a+a).reduce_add(),12 as u8);}}
