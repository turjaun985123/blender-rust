//! Rust mirror of `source/blender/nodes/NOD_inverse_eval_params.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_inverse_eval_params.hh";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";

use std::collections::BTreeMap;
#[derive(Clone,Debug,PartialEq)] pub enum SocketValue{Float(f32),Int(i32),Bool(bool),Vector([f32;3]),None}
impl SocketValue{pub fn as_float(&self)->f32{match self{Self::Float(v)=>*v,Self::Int(v)=>*v as f32,_=>0.0}}}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct NodeInfo{pub idname:String,pub inputs:Vec<String>,pub outputs:Vec<String>}
#[derive(Clone,Debug)] pub struct InverseEvalParams{
 pub node:NodeInfo,socket_values:BTreeMap<String,SocketValue>,
 pub updated_socket_values:BTreeMap<String,SocketValue>}
impl InverseEvalParams{
 pub fn new(node:NodeInfo,values:BTreeMap<String,SocketValue>)->Self{
  Self{node,socket_values:values,updated_socket_values:BTreeMap::new()}}
 pub fn get_output(&self,identifier:&str)->SocketValue{
  if !self.node.outputs.iter().any(|o|o==identifier){return SocketValue::None;}
  self.socket_values.get(identifier).cloned().unwrap_or(SocketValue::None)}
 pub fn get_input(&self,identifier:&str)->SocketValue{
  if !self.node.inputs.iter().any(|o|o==identifier){return SocketValue::None;}
  self.socket_values.get(identifier).cloned().unwrap_or(SocketValue::None)}
 pub fn set_input(&mut self,identifier:&str,value:SocketValue){
  if self.node.inputs.iter().any(|o|o==identifier){
   self.updated_socket_values.insert(identifier.into(),value);}}}
#[cfg(test)] mod tests{use super::*;#[test]fn params(){
 let node=NodeInfo{idname:"Math".into(),inputs:vec!["Value".into()],outputs:vec!["Value".into()]};
 let mut values=BTreeMap::new();values.insert("Value".into(),SocketValue::Float(2.0));
 let mut p=InverseEvalParams::new(node,values);
 assert_eq!(p.get_input("Value").as_float(),2.0);
 p.set_input("Value",SocketValue::Float(5.0));p.set_input("Nope",SocketValue::Float(1.0));
 assert_eq!(p.updated_socket_values.len(),1);}}
