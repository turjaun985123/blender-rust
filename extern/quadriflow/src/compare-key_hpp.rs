//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/compare-key.hpp";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written";

macro_rules! key{($n:ident,$t:ty)=>{#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Hash,Debug)] pub struct $n{pub key:$t} impl $n{pub fn new(key:$t)->Self{Self{key}}}};}
key!(Key2i,(i32,i32)); key!(Key3i,(i32,(i32,i32))); key!(Key3f,(i32,(i32,i32)));
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Hash,Debug)] pub struct KeySorted2i{pub key:(i32,i32)}
impl KeySorted2i{pub fn new(a:i32,b:i32)->Self{Self{key:if a<=b{(a,b)}else{(b,a)}}}}
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Hash,Debug)] pub struct KeySorted3i{pub key:(i32,(i32,i32))}
impl KeySorted3i{pub fn new(a:i32,b:i32,c:i32)->Self{let mut v=[a,b,c];v.sort();Self{key:(v[0],(v[1],v[2]))}}}
impl PartialEq<Key3i> for KeySorted3i{fn eq(&self,o:&Key3i)->bool{self.key==o.key}}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){assert_eq!(KeySorted2i::new(2,1).key,(1,2));assert_eq!(KeySorted3i::new(3,1,2).key,(1,(2,3)));assert!(Key2i::new((1,2))<Key2i::new((1,3)));}}
