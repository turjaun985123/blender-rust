//! Rust conversion of upstream Blender file `intern/cycles/util/types_uchar4.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_uchar4.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 45;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Uchar4{pub x:u8,pub y:u8,pub z:u8,pub w:u8}
pub fn make_uchar4(x:u8,y:u8,z:u8,w:u8)->Uchar4{Uchar4{x,y,z,w}}
pub fn zero_uchar4()->Uchar4{Uchar4::default()}
pub fn one_uchar4()->Uchar4{Uchar4{x:1 as u8,y:1 as u8,z:1 as u8,w:1 as u8}}
impl Uchar4{
 pub fn splat(s:u8)->Self{Self{x:s,y:s,z:s,w:s}}
 pub fn to_array(self)->[u8;4]{[self.x,self.y,self.z,self.w]}
 pub fn from_array(a:[u8;4])->Self{Self{x:a[0],y:a[1],z:a[2],w:a[3]}}
 pub fn dot(self,o:Self)->u8{self.x*o.x+self.y*o.y+self.z*o.z+self.w*o.w}
 
 
 pub fn min(self,o:Self)->Self{Self{x:std::cmp::min(self.x,o.x),y:std::cmp::min(self.y,o.y),z:std::cmp::min(self.z,o.z),w:std::cmp::min(self.w,o.w)}}
 pub fn max(self,o:Self)->Self{Self{x:std::cmp::max(self.x,o.x),y:std::cmp::max(self.y,o.y),z:std::cmp::max(self.z,o.z),w:std::cmp::max(self.w,o.w)}}
 pub fn reduce_min(self)->u8{self.to_array().into_iter().min().unwrap()}
 pub fn reduce_max(self)->u8{self.to_array().into_iter().max().unwrap()}
 pub fn reduce_add(self)->u8{self.to_array().into_iter().sum()}
}
impl std::ops::Add for Uchar4{type Output=Self;fn add(self,o:Self)->Self{Self{self.x+o.x,self.y+o.y,self.z+o.z,self.w+o.w}}}
impl std::ops::Sub for Uchar4{type Output=Self;fn sub(self,o:Self)->Self{Self{self.x-o.x,self.y-o.y,self.z-o.z,self.w-o.w}}}
impl std::ops::Mul for Uchar4{type Output=Self;fn mul(self,o:Self)->Self{Self{self.x*o.x,self.y*o.y,self.z*o.z,self.w*o.w}}}
impl std::ops::Add<u8> for Uchar4{type Output=Self;fn add(self,s:u8)->Self{Self{self.x+s,self.y+s,self.z+s,self.w+s}}}
impl std::ops::Sub<u8> for Uchar4{type Output=Self;fn sub(self,s:u8)->Self{Self{self.x-s,self.y-s,self.z-s,self.w-s}}}
impl std::ops::Mul<u8> for Uchar4{type Output=Self;fn mul(self,s:u8)->Self{Self{self.x*s,self.y*s,self.z*s,self.w*s}}}
impl std::ops::Div<u8> for Uchar4{type Output=Self;fn div(self,s:u8)->Self{Self{self.x/s,self.y/s,self.z/s,self.w/s}}}
impl std::ops::Neg for Uchar4{type Output=Self;fn neg(self)->Self{Self{x:self.x.wrapping_neg(),y:self.y.wrapping_neg(),z:self.z.wrapping_neg(),w:self.w.wrapping_neg()}}}
impl std::ops::Index<usize> for Uchar4{type Output=u8;
 fn index(&self,i:usize)->&u8{match i{0=>&self.x,1=>&self.y,2=>&self.z,3=>&self.w,_=>panic!("index out of range")}}}

pub fn uchar4_to_float4(v:Uchar4)->[f32;4]{[v.x as f32/255.0,v.y as f32/255.0,v.z as f32/255.0,v.w as f32/255.0]}

#[cfg(test)] mod tests{use super::*;#[test] fn t(){let a=Uchar4::splat(2 as u8);
 assert_eq!(a.reduce_add(),8 as u8);assert_eq!((a+a).reduce_add(),16 as u8);}}
