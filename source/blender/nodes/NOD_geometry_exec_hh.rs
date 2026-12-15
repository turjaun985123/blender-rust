//! Rust mirror of `source/blender/nodes/NOD_geometry_exec.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_exec.hh";
pub const ORIGINAL_LINES: u32 = 370;
pub const STATUS: &str = "written-partial: lazy-function params, field/geometry types and access checks reduced to stand-ins";

use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone,Debug,PartialEq)] pub enum SocketValue{Float(f32),Int(i32),Bool(bool),Vector([f32;3]),String(String),Menu(i32),Geometry(GeometrySet),List(Vec<SocketValue>),None}
impl SocketValue{pub fn as_float(&self)->f32{match self{Self::Float(v)=>*v,Self::Int(v)=>*v as f32,Self::Bool(v)=>if *v{1.0}else{0.0},_=>0.0}}
 pub fn as_menu(&self)->i32{match self{Self::Menu(v)|Self::Int(v)=>*v,_=>0}}}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct GeometrySet{pub components:BTreeSet<String>,pub attributes:BTreeSet<String>}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct ReferenceSet{pub names:BTreeSet<String>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum AttributeFilterResult{Keep,Remove}
#[derive(Clone,Debug)] pub struct NodeAttributeFilter{set:ReferenceSet}
impl NodeAttributeFilter{pub fn new(set:ReferenceSet)->Self{Self{set}}
 pub fn filter(&self,name:&str)->AttributeFilterResult{
  if self.set.names.is_empty()||self.set.names.contains(name){AttributeFilterResult::Keep}else{AttributeFilterResult::Remove}}}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct SocketInfo{pub identifier:String,pub available:bool}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct NodeInfo{pub idname:String,pub inputs:Vec<SocketInfo>,pub outputs:Vec<SocketInfo>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ValueUsage{Used,Unused}
#[derive(Clone,Debug,Default)] pub struct GeoNodeExecParams{
 pub node:NodeInfo,pub inputs:BTreeMap<String,SocketValue>,pub outputs:BTreeMap<String,SocketValue>,
 pub output_usage:BTreeMap<String,ValueUsage>,pub unused_inputs:BTreeSet<String>,
 pub anonymous_required:BTreeMap<String,bool>,pub reference_sets:BTreeMap<String,ReferenceSet>,
 pub self_object:Option<String>,pub depsgraph:Option<String>,pub warnings:Vec<(String,String)>,
 pub used_named_attributes:Vec<(String,String)>,pub accessed_inputs:BTreeSet<String>,pub accessed_outputs:BTreeSet<String>}
impl Default for NodeInfo{fn default()->Self{Self{idname:String::new(),inputs:vec![],outputs:vec![]}}}
impl GeoNodeExecParams{
 pub fn new(node:NodeInfo)->Self{Self{node,..Default::default()}}
 fn input_index(&self,id:&str)->Option<usize>{self.node.inputs.iter().filter(|s|s.available).position(|s|s.identifier==id)}
 fn output_index(&self,id:&str)->Option<usize>{self.node.outputs.iter().filter(|s|s.available).position(|s|s.identifier==id)}
 pub fn extract_input(&mut self,id:&str)->SocketValue{self.accessed_inputs.insert(id.into());
  self.inputs.remove(id).unwrap_or(SocketValue::None)}
 pub fn get_input(&self,id:&str)->SocketValue{self.inputs.get(id).cloned().unwrap_or(SocketValue::None)}
 pub fn set_output(&mut self,id:&str,value:SocketValue){self.accessed_outputs.insert(id.into());self.outputs.insert(id.into(),value);}
 pub fn set_input_unused(&mut self,id:&str){self.unused_inputs.insert(id.into());}
 pub fn output_is_required(&self,id:&str)->bool{self.output_usage.get(id)!=Some(&ValueUsage::Unused)}
 pub fn node(&self)->&NodeInfo{&self.node}
 pub fn self_object(&self)->Option<&str>{self.self_object.as_deref()}
 pub fn depsgraph(&self)->Option<&str>{self.depsgraph.as_deref()}
 pub fn error_message_add(&mut self,kind:&str,message:&str){self.warnings.push((kind.into(),message.into()));}
 pub fn set_default_remaining_outputs(&mut self){
  for s in self.node.outputs.clone(){if s.available&&!self.outputs.contains_key(&s.identifier){
   self.outputs.insert(s.identifier,SocketValue::None);}}}
 pub fn used_named_attribute(&mut self,name:&str,usage:&str){self.used_named_attributes.push((name.into(),usage.into()));}
 pub fn anonymous_attribute_output_is_required(&self,id:&str)->bool{self.anonymous_required.get(id).copied().unwrap_or(false)}
 pub fn get_output_anonymous_attribute_id_if_needed(&self,id:&str,force:bool)->Option<String>{
  if !self.anonymous_attribute_output_is_required(id)&&!force{return None;}
  self.output_index(id).map(|i|format!(".anon_{}_{}",self.node.idname,i))}
 pub fn get_attribute_filter(&self,id:&str)->NodeAttributeFilter{
  NodeAttributeFilter::new(self.reference_sets.get(id).cloned().unwrap_or_default())}
 pub fn check_input_access(&self,id:&str)->bool{self.input_index(id).is_some()}
 pub fn check_output_access(&self,id:&str)->bool{self.output_index(id).is_some()}
 pub fn ensure_absolute_path(&self,path:&str,base:Option<&str>)->Option<String>{
  if path.starts_with('/')||path.contains("://"){Some(path.into())}
  else{base.map(|b|format!("{}/{}",b.trim_end_matches('/'),path))}}
}
#[cfg(test)] mod tests{use super::*;#[test]fn exec_params(){
 let node=NodeInfo{idname:"N".into(),inputs:vec![SocketInfo{identifier:"a".into(),available:true}],
  outputs:vec![SocketInfo{identifier:"b".into(),available:true}]};
 let mut p=GeoNodeExecParams::new(node);p.inputs.insert("a".into(),SocketValue::Float(2.0));
 assert_eq!(p.extract_input("a").as_float(),2.0);assert!(p.output_is_required("b"));
 p.set_default_remaining_outputs();assert!(p.outputs.contains_key("b"));
 assert!(p.get_output_anonymous_attribute_id_if_needed("b",true).is_some());}}
