//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_socket_usage_inference.hh`.
//!
//! Socket usage inference modelled over a local graph stand-in; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_socket_usage_inference.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 132;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: compute-context traversal of group/closure internals modelled over a flat graph";

use std::collections::{HashMap,HashSet,VecDeque};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SocketUsage{pub is_used:bool,pub is_visible:bool}
impl Default for SocketUsage{
 fn default()->Self{Self{is_used:true,is_visible:true}}}
/// Flat graph: links from output socket to input sockets, socket ->
/// owning node, node -> its sockets. Sockets are "Node:Identifier".
#[derive(Clone,Debug,Default)]
pub struct UsageGraph{
 pub links:Vec<(String,String)>,
 pub socket_node:HashMap<String,String>,
 pub node_inputs:HashMap<String,Vec<String>>,
 pub node_outputs:HashMap<String,Vec<String>>,
 pub muted_nodes:HashSet<String>,
}
impl UsageGraph{
 pub fn add_node(&mut self,name:&str,inputs:&[&str],outputs:&[&str]){
  self.node_inputs.insert(name.to_string(),
   inputs.iter().map(|s|format!("{name}:{s}")).collect());
  self.node_outputs.insert(name.to_string(),
   outputs.iter().map(|s|format!("{name}:{s}")).collect());
  for s in inputs.iter().chain(outputs.iter()){
   self.socket_node.insert(format!("{name}:{s}"),name.to_string());}}
 pub fn link(&mut self,from:&str,to:&str){
  self.links.push((from.to_string(),to.to_string()));}
}
/// Infer usage for all sockets: a socket is used when it feeds,
/// directly or transitively, one of the `used_outputs` (top-level
/// node outputs marked as used). Muted nodes pass usage through
/// only when `ignore_top_level_node_muting` is false they block it.
pub fn infer_all_sockets_usage(graph:&UsageGraph,used_outputs:&[String],
 ignore_top_level_node_muting:bool)->HashMap<String,SocketUsage>{
 let mut used:HashSet<String>=HashSet::new();
 let mut queue:VecDeque<String>=used_outputs.iter().cloned().collect();
 while let Some(socket)=queue.pop_front(){
  if !used.insert(socket.clone()){continue;}
  // Inputs feeding this socket through links.
  for (from,to) in &graph.links{
   if *to==socket{queue.push_back(from.clone());}}
  // The owning node's inputs feed its outputs.
  if let Some(node)=graph.socket_node.get(&socket){
   let is_output=graph.node_outputs.get(node)
    .map(|o|o.contains(&socket)).unwrap_or(false);
   if is_output{
    if graph.muted_nodes.contains(node)&&!ignore_top_level_node_muting{
     continue;}
    if let Some(inputs)=graph.node_inputs.get(node){
     for input in inputs{queue.push_back(input.clone());}}}}}
 let mut result:HashMap<String,SocketUsage>=HashMap::new();
 for socket in graph.socket_node.keys(){
  let is_used=used.contains(socket);
  result.insert(socket.clone(),SocketUsage{is_used,is_visible:is_used});}
 result}
/// Usage params helpers: menu/bool input may-be checks against an
/// inferred value (None = unknown, so anything may be).
pub fn menu_input_may_be(inferred:Option<i32>,enum_value:i32)->bool{
 inferred.map(|v|v==enum_value).unwrap_or(true)}
pub fn bool_input_may_be(inferred:Option<bool>,bool_value:bool)->bool{
 inferred.map(|v|v==bool_value).unwrap_or(true)}
/// Infer group interface usage from which group outputs are used:
/// inputs feeding used outputs are used.
pub fn infer_group_interface_usage(graph:&UsageGraph,
 group_input_sockets:&[String],used_output_sockets:&[String])
 ->Vec<SocketUsage>{
 let usages=infer_all_sockets_usage(graph,used_output_sockets,false);
 group_input_sockets.iter()
  .map(|s|usages.get(s).copied().unwrap_or_default()).collect()}
#[cfg(test)]
mod tests{use super::*;
 fn graph()->UsageGraph{
  let mut g=UsageGraph::default();
  g.add_node("Value",&[],&["Value"]);
  g.add_node("Math",&["A","B"],&["Value"]);
  g.add_node("Unused",&[],&["Value"]);
  g.add_node("Out",&["Value"],&[]);
  g.link("Value:Value","Math:A");
  g.link("Math:Value","Out:Value");
  g}
 #[test]fn used_chain_marked(){
  let g=graph();
  let usages=infer_all_sockets_usage(&g,&["Out:Value".to_string()],false);
  assert!(usages["Value:Value"].is_used);
  assert!(usages["Math:A"].is_used);
  assert!(!usages["Unused:Value"].is_used);}
 #[test]fn may_be_checks(){
  assert!(menu_input_may_be(None,3));
  assert!(menu_input_may_be(Some(3),3));
  assert!(!menu_input_may_be(Some(2),3));
  assert!(bool_input_may_be(None,true));
  assert!(!bool_input_may_be(Some(false),true));}
 #[test]fn muted_node_blocks(){
  let mut g=graph();g.muted_nodes.insert("Math".to_string());
  let usages=infer_all_sockets_usage(&g,&["Out:Value".to_string()],false);
  assert!(!usages["Value:Value"].is_used);
  let usages=infer_all_sockets_usage(&g,&["Out:Value".to_string()],true);
  assert!(usages["Value:Value"].is_used);}
}
