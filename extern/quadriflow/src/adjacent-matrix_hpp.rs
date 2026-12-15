//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/adjacent-matrix.hpp";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq)] pub struct Link{pub id:i32,pub weight:f64}
impl Link{pub fn new(id:i32)->Self{Self{id,weight:1.0}}pub fn with_weight(id:i32,w:f64)->Self{Self{id,weight:w}}}
impl PartialOrd for Link{fn partial_cmp(&self,o:&Self)->Option<std::cmp::Ordering>{Some(self.id.cmp(&o.id))}}
#[derive(Clone,Copy,Debug,Default)] pub struct TaggedLink{pub id:i32,pub flag:u8}
impl TaggedLink{pub fn new(id:i32)->Self{Self{id,flag:0}}pub fn used(&self)->bool{self.flag&1!=0}pub fn mark_used(&mut self){self.flag|=1}}
impl From<Link> for TaggedLink{fn from(l:Link)->Self{Self{id:l.id,flag:0}}}
pub type AdjacentMatrix=Vec<Vec<Link>>;
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let mut t=TaggedLink::from(Link::new(3));assert!(!t.used());t.mark_used();assert!(t.used());assert!(Link::new(1)<Link::new(2));}}
