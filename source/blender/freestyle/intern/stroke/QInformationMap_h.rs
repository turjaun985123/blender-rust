//! Rust port of `source/blender/freestyle/intern/stroke/QInformationMap.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/QInformationMap.h";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";
use std::collections::HashMap;
#[derive(Default,Debug)] pub struct QInformationMap{map:HashMap<(u32,u32),u32>}
impl QInformationMap{pub fn insert(&mut self,shape:u32,edge:u32,qi:u32){self.map.insert((shape,edge),qi);}
 pub fn get(&self,shape:u32,edge:u32)->Option<u32>{self.map.get(&(shape,edge)).copied()}
 pub fn len(&self)->usize{self.map.len()} pub fn is_empty(&self)->bool{self.map.is_empty()} pub fn clear(&mut self){self.map.clear();}}
#[cfg(test)] mod tests{use super::*;#[test] fn q(){let mut m=QInformationMap::default();m.insert(1,2,3);assert_eq!(m.get(1,2),Some(3));}}
