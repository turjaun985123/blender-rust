//! Rust mirror of `source/blender/nodes/NOD_geometry_nodes_closure_signature.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_closure_signature.hh";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written-partial: extraction from closure nodes and builtin table reduced to stand-ins";

use std::collections::BTreeMap;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum StructureType{Single,Field,Grid,List,Bundle,Closure}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct ClosureSignatureItem{pub key:String,pub socket_type:String,pub structure_type:StructureType}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct ClosureSignature{pub inputs:Vec<ClosureSignatureItem>,pub outputs:Vec<ClosureSignatureItem>}
fn find(items:&[ClosureSignatureItem],key:&str)->Option<usize>{items.iter().position(|i|i.key==key)}
impl ClosureSignature{
 pub fn find_input_index(&self,key:&str)->Option<usize>{find(&self.inputs,key)}
 pub fn find_output_index(&self,key:&str)->Option<usize>{find(&self.outputs,key)}
 pub fn set_auto_structure_types(&mut self){
  for i in self.inputs.iter_mut().chain(self.outputs.iter_mut()){
   i.structure_type=match i.socket_type.as_str(){"Bundle"=>StructureType::Bundle,"Closure"=>StructureType::Closure,_=>StructureType::Single};}}
 pub fn from_sockets(inputs:&[(String,String)],outputs:&[(String,String)],allow_auto:bool)->Self{
  let conv=|v:&[(String,String)]|v.iter().map(|(k,t)|ClosureSignatureItem{key:k.clone(),socket_type:t.clone(),structure_type:StructureType::Single}).collect();
  let mut s=Self{inputs:conv(inputs),outputs:conv(outputs)};if allow_auto{s.set_auto_structure_types();}s}
 pub fn from_closure_output_node(i:&[(String,String)],o:&[(String,String)],a:bool)->Self{Self::from_sockets(i,o,a)}
 pub fn from_evaluate_closure_node(i:&[(String,String)],o:&[(String,String)],a:bool)->Self{Self::from_sockets(i,o,a)}
 pub fn from_closure_to_list_node(i:&[(String,String)],o:&[(String,String)])->Self{Self::from_sockets(i,o,false)}
 pub fn from_builtin(kind:&str)->std::sync::Arc<Self>{
  let item=|k:&str,t:&str|ClosureSignatureItem{key:k.into(),socket_type:t.into(),structure_type:StructureType::Single};
  std::sync::Arc::new(match kind{
   "ColorRamp"=>Self{inputs:vec![item("Factor","Float")],outputs:vec![item("Color","Color"),item("Alpha","Float")]},
   _=>Self{inputs:vec![item("Value","Float")],outputs:vec![item("Value","Float")]}})}}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct LinkedItem{pub signature:ClosureSignature,pub define_signature:bool,pub socket:String}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct LinkedClosureSignatures{pub items:Vec<LinkedItem>}
impl LinkedClosureSignatures{
 pub fn has_type_definition(&self)->bool{self.items.iter().any(|i|i.define_signature)}
 pub fn get_merged_signature(&self)->Option<ClosureSignature>{
  if self.items.is_empty(){return None;}
  let mut ins:BTreeMap<String,ClosureSignatureItem>=BTreeMap::new();
  let mut outs:BTreeMap<String,ClosureSignatureItem>=BTreeMap::new();
  for item in&self.items{
   for i in&item.signature.inputs{match ins.get(&i.key){Some(o) if o.socket_type!=i.socket_type=>return None,_=>{ins.insert(i.key.clone(),i.clone());}}}
   for i in&item.signature.outputs{match outs.get(&i.key){Some(o) if o.socket_type!=i.socket_type=>return None,_=>{outs.insert(i.key.clone(),i.clone());}}}}
  Some(ClosureSignature{inputs:ins.into_values().collect(),outputs:outs.into_values().collect()})}}
#[cfg(test)] mod tests{use super::*;#[test]fn sig(){
 let s=ClosureSignature::from_builtin("ColorRamp");
 assert_eq!(s.find_input_index("Factor"),Some(0));assert_eq!(s.find_output_index("Alpha"),Some(1));}}
