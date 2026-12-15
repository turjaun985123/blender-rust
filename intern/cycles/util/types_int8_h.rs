//! Rust conversion of upstream Blender file `intern/cycles/util/types_int8.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_int8.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 94;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: AVX 8-lane register type; lane semantics modelled";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vint8{pub v0:i32,pub v1:i32,pub v2:i32,pub v3:i32,pub v4:i32,pub v5:i32,pub v6:i32,pub v7:i32}
pub fn make_vint8(v0:i32,v1:i32,v2:i32,v3:i32,v4:i32,v5:i32,v6:i32,v7:i32)->Vint8{Vint8{v0,v1,v2,v3,v4,v5,v6,v7}}
pub fn zero_vint8()->Vint8{Vint8::default()}
pub fn one_vint8()->Vint8{Vint8{v0:1 as i32,v1:1 as i32,v2:1 as i32,v3:1 as i32,v4:1 as i32,v5:1 as i32,v6:1 as i32,v7:1 as i32}}
impl Vint8{
 pub fn splat(s:i32)->Self{Self{v0:s,v1:s,v2:s,v3:s,v4:s,v5:s,v6:s,v7:s}}
 pub fn to_array(self)->[i32;8]{[self.v0,self.v1,self.v2,self.v3,self.v4,self.v5,self.v6,self.v7]}
 pub fn from_array(a:[i32;8])->Self{Self{v0:a[0],v1:a[1],v2:a[2],v3:a[3],v4:a[4],v5:a[5],v6:a[6],v7:a[7]}}
 pub fn dot(self,o:Self)->i32{self.v0*o.v0+self.v1*o.v1+self.v2*o.v2+self.v3*o.v3+self.v4*o.v4+self.v5*o.v5+self.v6*o.v6+self.v7*o.v7}
 
 
 pub fn min(self,o:Self)->Self{Self{v0:std::cmp::min(self.v0,o.v0),v1:std::cmp::min(self.v1,o.v1),v2:std::cmp::min(self.v2,o.v2),v3:std::cmp::min(self.v3,o.v3),v4:std::cmp::min(self.v4,o.v4),v5:std::cmp::min(self.v5,o.v5),v6:std::cmp::min(self.v6,o.v6),v7:std::cmp::min(self.v7,o.v7)}}
 pub fn max(self,o:Self)->Self{Self{v0:std::cmp::max(self.v0,o.v0),v1:std::cmp::max(self.v1,o.v1),v2:std::cmp::max(self.v2,o.v2),v3:std::cmp::max(self.v3,o.v3),v4:std::cmp::max(self.v4,o.v4),v5:std::cmp::max(self.v5,o.v5),v6:std::cmp::max(self.v6,o.v6),v7:std::cmp::max(self.v7,o.v7)}}
 pub fn reduce_min(self)->i32{self.to_array().into_iter().min().unwrap()}
 pub fn reduce_max(self)->i32{self.to_array().into_iter().max().unwrap()}
 pub fn reduce_add(self)->i32{self.to_array().into_iter().sum()}
}
impl std::ops::Add for Vint8{type Output=Self;fn add(self,o:Self)->Self{Self{self.v0+o.v0,self.v1+o.v1,self.v2+o.v2,self.v3+o.v3,self.v4+o.v4,self.v5+o.v5,self.v6+o.v6,self.v7+o.v7}}}
impl std::ops::Sub for Vint8{type Output=Self;fn sub(self,o:Self)->Self{Self{self.v0-o.v0,self.v1-o.v1,self.v2-o.v2,self.v3-o.v3,self.v4-o.v4,self.v5-o.v5,self.v6-o.v6,self.v7-o.v7}}}
impl std::ops::Mul for Vint8{type Output=Self;fn mul(self,o:Self)->Self{Self{self.v0*o.v0,self.v1*o.v1,self.v2*o.v2,self.v3*o.v3,self.v4*o.v4,self.v5*o.v5,self.v6*o.v6,self.v7*o.v7}}}
impl std::ops::Add<i32> for Vint8{type Output=Self;fn add(self,s:i32)->Self{Self{self.v0+s,self.v1+s,self.v2+s,self.v3+s,self.v4+s,self.v5+s,self.v6+s,self.v7+s}}}
impl std::ops::Sub<i32> for Vint8{type Output=Self;fn sub(self,s:i32)->Self{Self{self.v0-s,self.v1-s,self.v2-s,self.v3-s,self.v4-s,self.v5-s,self.v6-s,self.v7-s}}}
impl std::ops::Mul<i32> for Vint8{type Output=Self;fn mul(self,s:i32)->Self{Self{self.v0*s,self.v1*s,self.v2*s,self.v3*s,self.v4*s,self.v5*s,self.v6*s,self.v7*s}}}
impl std::ops::Div<i32> for Vint8{type Output=Self;fn div(self,s:i32)->Self{Self{self.v0/s,self.v1/s,self.v2/s,self.v3/s,self.v4/s,self.v5/s,self.v6/s,self.v7/s}}}
impl std::ops::Neg for Vint8{type Output=Self;fn neg(self)->Self{Self{v0:-self.v0,v1:-self.v1,v2:-self.v2,v3:-self.v3,v4:-self.v4,v5:-self.v5,v6:-self.v6,v7:-self.v7}}}
impl std::ops::Index<usize> for Vint8{type Output=i32;
 fn index(&self,i:usize)->&i32{match i{0=>&self.v0,1=>&self.v1,2=>&self.v2,3=>&self.v3,4=>&self.v4,5=>&self.v5,6=>&self.v6,7=>&self.v7,_=>panic!("index out of range")}}}

#[cfg(test)] mod tests{use super::*;#[test] fn t(){let a=Vint8::splat(2 as i32);
 assert_eq!(a.reduce_add(),16 as i32);assert_eq!((a+a).reduce_add(),32 as i32);}}
