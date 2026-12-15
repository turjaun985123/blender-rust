//! Rust mirror of `source/blender/nodes/NOD_geometry_nodes_execute.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_execute.hh";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written-partial: actual geometry-nodes evaluation omitted, attribute-toggle and property logic kept";

use std::collections::{BTreeMap,BTreeSet};
pub const INPUT_USE_ATTRIBUTE_SUFFIX:&str="_use_attribute";
pub const INPUT_ATTRIBUTE_NAME_SUFFIX:&str="_attribute_name";
pub fn socket_type_has_attribute_toggle(socket_type:&str)->bool{
 matches!(socket_type,"Float"|"Int"|"Bool"|"Vector"|"Color"|"Rotation"|"Matrix")}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct InterfaceSocket{pub identifier:String,pub socket_type:String,pub structure_type:String}
pub fn input_has_attribute_toggle(sockets:&[InterfaceSocket],index:usize)->bool{
 sockets.get(index).map(|s|socket_type_has_attribute_toggle(&s.socket_type)&&s.structure_type=="Field").unwrap_or(false)}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct GeometrySet{pub components:BTreeSet<String>}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct ExecuteProperties{pub values:BTreeMap<String,String>}
impl ExecuteProperties{
 pub fn use_attribute(&self,identifier:&str)->bool{
  self.values.get(&format!("{identifier}{INPUT_USE_ATTRIBUTE_SUFFIX}")).map(|v|v=="true").unwrap_or(false)}
 pub fn attribute_name(&self,identifier:&str)->Option<&str>{
  self.values.get(&format!("{identifier}{INPUT_ATTRIBUTE_NAME_SUFFIX}")).map(String::as_str)}}
pub fn execute_geometry_nodes_on_geometry<F>(input:GeometrySet,eval:F)->GeometrySet
 where F:FnOnce(GeometrySet)->GeometrySet{eval(input)}
#[cfg(test)] mod tests{use super::*;#[test]fn toggles(){
 assert!(socket_type_has_attribute_toggle("Float"));assert!(!socket_type_has_attribute_toggle("Geometry"));
 let mut p=ExecuteProperties::default();p.values.insert("a_use_attribute".into(),"true".into());
 assert!(p.use_attribute("a"));}}
