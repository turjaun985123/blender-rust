//! Rust conversion of upstream Blender file `intern/cycles/util/types_ushort4.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_ushort4.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 19;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Ushort4{pub x:u16,pub y:u16,pub z:u16,pub w:u16}
pub fn make_ushort4(x:u16,y:u16,z:u16,w:u16)->Ushort4{Ushort4{x,y,z,w}}
pub fn zero_ushort4()->Ushort4{Ushort4::default()}
pub fn one_ushort4()->Ushort4{Ushort4{x:1 as u16,y:1 as u16,z:1 as u16,w:1 as u16}}
impl Ushort4{
 pub fn splat(s:u16)->Self{Self{x:s,y:s,z:s,w:s}}
 pub fn to_array(self)->[u16;4]{[self.x,self.y,self.z,self.w]}
 pub fn from_array(a:[u16;4])->Self{Self{x:a[0],y:a[1],z:a[2],w:a[3]}}
 pub fn dot(self,o:Self)->u16{self.x*o.x+self.y*o.y+self.z*o.z+self.w*o.w}
 
 
 pub fn min(self,o:Self)->Self{Self{x:std::cmp::min(self.x,o.x),y:std::cmp::min(self.y,o.y),z:std::cmp::min(self.z,o.z),w:std::cmp::min(self.w,o.w)}}
 pub fn max(self,o:Self)->Self{Self{x:std::cmp::max(self.x,o.x),y:std::cmp::max(self.y,o.y),z:std::cmp::max(self.z,o.z),w:std::cmp::max(self.w,o.w)}}
 pub fn reduce_min(self)->u16{self.to_array().into_iter().min().unwrap()}
 pub fn reduce_max(self)->u16{self.to_array().into_iter().max().unwrap()}
 pub fn reduce_add(self)->u16{self.to_array().into_iter().sum()}
}
impl std::ops::Add for Ushort4{type Output=Self;fn add(self,o:Self)->Self{Self{self.x+o.x,self.y+o.y,self.z+o.z,self.w+o.w}}}
impl std::ops::Sub for Ushort4{type Output=Self;fn sub(self,o:Self)->Self{Self{self.x-o.x,self.y-o.y,self.z-o.z,self.w-o.w}}}
impl std::ops::Mul for Ushort4{type Output=Self;fn mul(self,o:Self)->Self{Self{self.x*o.x,self.y*o.y,self.z*o.z,self.w*o.w}}}
impl std::ops::Add<u16> for Ushort4{type Output=Self;fn add(self,s:u16)->Self{Self{self.x+s,self.y+s,self.z+s,self.w+s}}}
impl std::ops::Sub<u16> for Ushort4{type Output=Self;fn sub(self,s:u16)->Self{Self{self.x-s,self.y-s,self.z-s,self.w-s}}}
impl std::ops::Mul<u16> for Ushort4{type Output=Self;fn mul(self,s:u16)->Self{Self{self.x*s,self.y*s,self.z*s,self.w*s}}}
impl std::ops::Div<u16> for Ushort4{type Output=Self;fn div(self,s:u16)->Self{Self{self.x/s,self.y/s,self.z/s,self.w/s}}}
impl std::ops::Neg for Ushort4{type Output=Self;fn neg(self)->Self{Self{x:self.x.wrapping_neg(),y:self.y.wrapping_neg(),z:self.z.wrapping_neg(),w:self.w.wrapping_neg()}}}
impl std::ops::Index<usize> for Ushort4{type Output=u16;
 fn index(&self,i:usize)->&u16{match i{0=>&self.x,1=>&self.y,2=>&self.z,3=>&self.w,_=>panic!("index out of range")}}}

#[cfg(test)] mod tests{use super::*;#[test] fn t(){let a=Ushort4::splat(2 as u16);
 assert_eq!(a.reduce_add(),8 as u16);assert_eq!((a+a).reduce_add(),16 as u16);}}
