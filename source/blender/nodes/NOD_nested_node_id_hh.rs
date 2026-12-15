//! Rust mirror of `source/blender/nodes/NOD_nested_node_id.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_nested_node_id.hh";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct FoundNestedNodeID{
 pub id:i32,pub is_in_simulation:bool,pub is_in_loop:bool,pub is_in_closure:bool}
impl FoundNestedNodeID{pub fn new(id:i32)->Self{Self{id,..Default::default()}}
 pub fn is_top_level(&self)->bool{!self.is_in_simulation&&!self.is_in_loop&&!self.is_in_closure}}
#[cfg(test)] mod tests{use super::*;#[test]fn nested(){
 assert!(FoundNestedNodeID::new(1).is_top_level());
 assert!(!FoundNestedNodeID{id:1,is_in_loop:true,..Default::default()}.is_top_level());}}
