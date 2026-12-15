//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_value_elem_eval.hh`.
//!
//! Value-element evaluation parameters modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_value_elem_eval.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 81;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::HashMap;
/// Which components of a value are affected (element stand-in).
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Elem{pub affected:[bool;4]}
impl Elem{
 pub fn none()->Self{Self{affected:[false;4]}}
 pub fn all()->Self{Self{affected:[true;4]}}
 pub fn is_affected(&self)->bool{self.affected.iter().any(|a|*a)}
 pub fn merge(&mut self,other:Elem){
  for i in 0..4{self.affected[i]|=other.affected[i];}}
}
/// Parameters for forward element evaluation of one node.
#[derive(Clone,Debug,Default)]
pub struct ElemEvalParams{
 pub node_name:String,
 elem_by_socket:HashMap<String,Elem>,
 output_elems:Vec<(String,Elem)>,
}
impl ElemEvalParams{
 pub fn new(node_name:&str,elem_by_socket:HashMap<String,Elem>)->Self{
  Self{node_name:node_name.to_string(),elem_by_socket,output_elems:Vec::new()}}
 /// Element of an input socket by identifier (none when unknown).
 pub fn get_input_elem(&self,identifier:&str)->Elem{
  self.elem_by_socket.get(identifier).copied().unwrap_or_default()}
 pub fn set_output_elem(&mut self,identifier:&str,elem:Elem){
  self.output_elems.push((identifier.to_string(),elem));}
 pub fn output_elems(&self)->&[(String,Elem)]{&self.output_elems}
}
/// Parameters for inverse element evaluation of one node.
#[derive(Clone,Debug,Default)]
pub struct InverseElemEvalParams{
 pub node_name:String,
 elem_by_socket:HashMap<String,Elem>,
 input_elems:Vec<(String,Elem)>,
}
impl InverseElemEvalParams{
 pub fn new(node_name:&str,elem_by_socket:HashMap<String,Elem>)->Self{
  Self{node_name:node_name.to_string(),elem_by_socket,input_elems:Vec::new()}}
 /// Element of an output socket by identifier (none when unknown).
 pub fn get_output_elem(&self,identifier:&str)->Elem{
  self.elem_by_socket.get(identifier).copied().unwrap_or_default()}
 pub fn set_input_elem(&mut self,identifier:&str,elem:Elem){
  self.input_elems.push((identifier.to_string(),elem));}
 pub fn input_elems(&self)->&[(String,Elem)]{&self.input_elems}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn forward_params(){
  let mut map=HashMap::new();map.insert("A".to_string(),Elem::all());
  let mut params=ElemEvalParams::new("Math",map);
  assert!(params.get_input_elem("A").is_affected());
  assert!(!params.get_input_elem("B").is_affected());
  params.set_output_elem("Value",params.get_input_elem("A"));
  assert_eq!(params.output_elems().len(),1);}
 #[test]fn inverse_params(){
  let mut map=HashMap::new();map.insert("Value".to_string(),Elem::all());
  let mut params=InverseElemEvalParams::new("Math",map);
  let elem=params.get_output_elem("Value");
  params.set_input_elem("A",elem);
  assert_eq!(params.input_elems()[0].0,"A");}
 #[test]fn elem_merge(){
  let mut a=Elem::none();a.merge(Elem{affected:[true,false,false,false]});
  assert!(a.is_affected());}
}
