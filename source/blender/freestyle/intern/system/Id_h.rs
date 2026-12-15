//! Rust port of `source/blender/freestyle/intern/system/Id.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/Id.h";
pub const ORIGINAL_LINES: u32 = 123;
pub const STATUS: &str = "written";
use std::fmt;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash,PartialOrd,Ord)] pub struct Id{first:u32,second:u32}
impl Id{pub fn new(first:u32,second:u32)->Self{Self{first,second}} pub fn from_int(id:u32)->Self{Self{first:id,second:0}}
 pub fn first(&self)->u32{self.first} pub fn second(&self)->u32{self.second}
 pub fn set_first(&mut self,v:u32){self.first=v;} pub fn set_second(&mut self,v:u32){self.second=v;}}
impl fmt::Display for Id{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{write!(f,"{}:{}",self.first,self.second)}}
#[cfg(test)] mod tests{use super::*;#[test] fn id(){assert!(Id::new(1,2)<Id::new(1,3));assert_eq!(Id::from_int(5).second(),0);}}
