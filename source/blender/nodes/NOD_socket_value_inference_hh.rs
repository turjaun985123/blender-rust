//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_socket_value_inference.hh`.
//!
//! Socket value inference modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_socket_value_inference.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 133;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: compute-context/group traversal modelled over a flat value map";

use std::collections::HashMap;
/// A primitive value that can be inferred for a socket.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum PrimitiveValue{Bool(bool),Int(i32),Float(f32),Menu(i32)}
/// Inferred value: unknown, or a known primitive.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum InferenceValue{Unknown,Primitive(PrimitiveValue)}
impl InferenceValue{
 pub fn unknown()->Self{Self::Unknown}
 pub fn from_primitive(value:PrimitiveValue)->Self{Self::Primitive(value)}
 pub fn is_unknown(&self)->bool{matches!(self,Self::Unknown)}
 pub fn is_primitive_value(&self)->bool{!self.is_unknown()}
 pub fn get_if_primitive(&self)->Option<PrimitiveValue>{
  match self{Self::Primitive(v)=>Some(*v),Self::Unknown=>None}}
 pub fn as_bool(&self)->Option<bool>{
  match self.get_if_primitive(){Some(PrimitiveValue::Bool(b))=>Some(b),_=>None}}
 pub fn as_int(&self)->Option<i32>{
  match self.get_if_primitive(){
   Some(PrimitiveValue::Int(v))|Some(PrimitiveValue::Menu(v))=>Some(v),_=>None}}
 pub fn as_float(&self)->Option<f32>{
  match self.get_if_primitive(){Some(PrimitiveValue::Float(v))=>Some(v),_=>None}}
}
/// Contexts in which input inference values are gathered.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ValueInferenceContext{GeometryNodesModifier,
 GeometryNodesOperator,CompositorStripModifier,CompositorStripEffect,
 CompositorSceneEffect}
/// Inferencer over a flat map of socket -> known value, with link
/// following from inputs to their source outputs.
#[derive(Clone,Debug,Default)]
pub struct SocketValueInferencer{
 pub known:HashMap<String,PrimitiveValue>,
 pub links:HashMap<String,String>, // input socket -> output socket
}
impl SocketValueInferencer{
 pub fn new()->Self{Self::default()}
 pub fn set_known(&mut self,socket:&str,value:PrimitiveValue){
  self.known.insert(socket.to_string(),value);}
 pub fn link(&mut self,input_socket:&str,output_socket:&str){
  self.links.insert(input_socket.to_string(),output_socket.to_string());}
 pub fn get_socket_value(&self,socket:&str)->InferenceValue{
  let mut current=socket.to_string();
  for _ in 0..1024{
   if let Some(value)=self.known.get(&current){
    return InferenceValue::from_primitive(*value);}
   match self.links.get(&current){
    Some(source)=>current=source.clone(),
    None=>return InferenceValue::unknown()}}
  InferenceValue::unknown()}
}
/// Switch node: whether the socket is the selected branch.
pub fn is_socket_selected_switch(socket_identifier:&str,
 condition:InferenceValue)->bool{
 match condition.as_bool(){
  Some(true)=>socket_identifier=="True",
  Some(false)=>socket_identifier=="False",
  None=>true}}
/// Index switch: socket "Index_<n>" selected when index matches.
pub fn is_socket_selected_index_switch(socket_identifier:&str,
 index:InferenceValue)->bool{
 match index.as_int(){
  Some(i)=>socket_identifier==format!("Index_{i}"),
  None=>true}}
/// Gather inference values for group inputs from property values.
pub fn get_input_inference_values(
 properties:&[(String,Option<PrimitiveValue>)])->Vec<InferenceValue>{
 properties.iter().map(|(_,v)|match v{
  Some(value)=>InferenceValue::from_primitive(*value),
  None=>InferenceValue::unknown()}).collect()}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn follows_links_to_value(){
  let mut inf=SocketValueInferencer::new();
  inf.set_known("Value:Value",PrimitiveValue::Float(0.5));
  inf.link("Math:A","Value:Value");
  assert_eq!(inf.get_socket_value("Math:A").as_float(),Some(0.5));
  assert!(inf.get_socket_value("Math:B").is_unknown());}
 #[test]fn switch_selection(){
  let cond=InferenceValue::from_primitive(PrimitiveValue::Bool(true));
  assert!(is_socket_selected_switch("True",cond));
  assert!(!is_socket_selected_switch("False",cond));
  assert!(is_socket_selected_switch("False",InferenceValue::unknown()));}
 #[test]fn index_switch_selection(){
  let index=InferenceValue::from_primitive(PrimitiveValue::Int(2));
  assert!(is_socket_selected_index_switch("Index_2",index));
  assert!(!is_socket_selected_index_switch("Index_1",index));}
 #[test]fn input_values(){
  let values=get_input_inference_values(&[
   ("a".into(),Some(PrimitiveValue::Int(1))),("b".into(),None)]);
  assert_eq!(values[0].as_int(),Some(1));assert!(values[1].is_unknown());}
}
