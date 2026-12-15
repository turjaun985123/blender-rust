//! Rust mirror of `source/blender/nodes/NOD_inverse_eval_run.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_inverse_eval_run.hh";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written-partial: modifier/object update and eval-log lookup reduced to stand-ins";

use std::collections::BTreeMap;
#[derive(Clone,Debug,PartialEq)] pub enum SocketValue{Float(f32),Int(i32),Bool(bool),Vector([f32;3]),None}
#[derive(Clone,Debug,PartialEq)] pub struct SocketToUpdate{
 pub context_hash:Option<u64>,pub node_id:i32,pub socket_index:i32,
 pub multi_input_link:Option<i32>,pub new_value:SocketValue}
pub fn convert_single_socket_value(old_type:&str,new_type:&str,old:&SocketValue)->Option<SocketValue>{
 if old_type==new_type{return Some(old.clone());}
 match(old,new_type){(SocketValue::Int(i),"Float")=>Some(SocketValue::Float(*i as f32)),
  (SocketValue::Float(f),"Int")=>Some(SocketValue::Int(*f as i32)),
  (SocketValue::Float(f),"Vector")=>Some(SocketValue::Vector([*f;3])),_=>None}}
pub fn get_logged_socket_value(log:&BTreeMap<(i32,i32),SocketValue>,node_id:i32,socket_index:i32)->Option<SocketValue>{
 log.get(&(node_id,socket_index)).cloned()}
pub fn backpropagate_socket_values(values:&mut BTreeMap<(i32,i32),SocketValue>,
 sockets:&[SocketToUpdate])->bool{
 let mut changed=false;
 for s in sockets{let key=(s.node_id,s.socket_index);
  if values.get(&key)!=Some(&s.new_value){values.insert(key,s.new_value.clone());changed=true;}}
 changed}
#[cfg(test)] mod tests{use super::*;#[test]fn backprop(){
 let mut values=BTreeMap::new();
 let update=SocketToUpdate{context_hash:None,node_id:1,socket_index:0,multi_input_link:None,new_value:SocketValue::Float(2.0)};
 assert!(backpropagate_socket_values(&mut values,&[update.clone()]));
 assert!(!backpropagate_socket_values(&mut values,&[update]));
 assert_eq!(convert_single_socket_value("Int","Float",&SocketValue::Int(3)),Some(SocketValue::Float(3.0)));}}
