//! Rust mirror of `source/blender/nodes/NOD_geometry_nodes_bundle_signature.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_bundle_signature.hh";
pub const ORIGINAL_LINES: u32 = 70;
pub const STATUS: &str = "written-partial: signature extraction from combine/separate nodes reduced to socket stand-ins";

use std::collections::BTreeMap;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum StructureType{Single,Field,Grid,List,Bundle,Closure}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct BundleSignatureItem{pub key:String,pub socket_type:String,pub structure_type:StructureType}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct BundleSignature{pub items:Vec<BundleSignatureItem>}
impl BundleSignature{
 pub fn add(&mut self,key:&str,socket_type:&str){self.add_typed(key,socket_type,StructureType::Single);}
 pub fn add_typed(&mut self,key:&str,socket_type:&str,st:StructureType){
  if let Some(i)=self.items.iter_mut().find(|i|i.key==key){i.socket_type=socket_type.into();i.structure_type=st;}
  else{self.items.push(BundleSignatureItem{key:key.into(),socket_type:socket_type.into(),structure_type:st});}}
 pub fn set_auto_structure_types(&mut self){for i in&mut self.items{
  i.structure_type=match i.socket_type.as_str(){"Bundle"=>StructureType::Bundle,"Closure"=>StructureType::Closure,_=>StructureType::Single};}}
 pub fn from_sockets(sockets:&[(String,String)],allow_auto:bool)->Self{
  let mut s=Self::default();for(k,t)in sockets{s.add(k,t);}if allow_auto{s.set_auto_structure_types();}s}
 pub fn from_combine_bundle_node(sockets:&[(String,String)],allow_auto:bool)->Self{Self::from_sockets(sockets,allow_auto)}
 pub fn from_separate_bundle_node(sockets:&[(String,String)],allow_auto:bool)->Self{Self::from_sockets(sockets,allow_auto)}}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct LinkedItem{pub signature:BundleSignature,pub is_signature_definition:bool,pub source_socket:String}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct LinkedBundleSignatures{pub items:Vec<LinkedItem>}
impl LinkedBundleSignatures{
 pub fn has_type_definition(&self)->bool{self.items.iter().any(|i|i.is_signature_definition)}
 pub fn get_merged_signature(&self)->Option<BundleSignature>{
  if self.items.is_empty(){return None;}
  let mut map:BTreeMap<String,BundleSignatureItem>=BTreeMap::new();
  for item in&self.items{for i in&item.signature.items{
   match map.get(&i.key){Some(old) if old.socket_type!=i.socket_type=>return None,
    _=>{map.insert(i.key.clone(),i.clone());}}}}
  Some(BundleSignature{items:map.into_values().collect()})}}
pub fn get_structure_type_for_bundle_signature(socket_type:&str,stored:StructureType,allow_auto:bool)->StructureType{
 if allow_auto{match socket_type{"Bundle"=>StructureType::Bundle,"Closure"=>StructureType::Closure,_=>StructureType::Single}}else{stored}}
#[cfg(test)] mod tests{use super::*;#[test]fn merge_sig(){
 let mut a=BundleSignature::default();a.add("x","Float");
 let l=LinkedBundleSignatures{items:vec![LinkedItem{signature:a,is_signature_definition:true,source_socket:"s".into()}]};
 assert!(l.has_type_definition());assert_eq!(l.get_merged_signature().unwrap().items.len(),1);}}
