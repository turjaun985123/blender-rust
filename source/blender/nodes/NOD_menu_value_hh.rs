//! Rust mirror of `source/blender/nodes/NOD_menu_value.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_menu_value.hh";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,PartialOrd,Ord,Hash)] pub struct MenuValue{pub value:i32}
impl MenuValue{pub fn new(value:i32)->Self{Self{value}}
 pub fn from_enum<T:Into<i32>>(value:T)->Self{Self{value:value.into()}}
 pub fn hash(&self)->u64{use std::hash::{Hash,Hasher};
  let mut h=std::collections::hash_map::DefaultHasher::new();self.value.hash(&mut h);h.finish()}
 pub fn hash_unique(&self)->[u8;4]{self.value.to_le_bytes()}}
impl From<i32> for MenuValue{fn from(value:i32)->Self{Self::new(value)}}
#[cfg(test)] mod tests{use super::*;#[test]fn menu(){
 assert_eq!(MenuValue::default().value,0);assert_eq!(MenuValue::new(3),MenuValue::from(3));
 assert_ne!(MenuValue::new(1).hash(),MenuValue::new(2).hash());}}
