//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_partial_eval.hh`.
//!
//! Partial-evaluation traversal modelled over a local graph stand-in; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_partial_eval.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 99;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::{HashMap,HashSet,VecDeque};
/// Minimal node graph stand-in: sockets are "Node:Identifier".
#[derive(Clone,Debug,Default)]
pub struct Graph{
 pub node_inputs:HashMap<String,Vec<String>>,
 pub node_outputs:HashMap<String,Vec<String>>,
 pub links:Vec<(String,String)>,
 pub socket_node:HashMap<String,String>,
 pub value_nodes:HashSet<String>,
}
impl Graph{
 pub fn add_node(&mut self,name:&str,inputs:&[&str],outputs:&[&str]){
  self.node_inputs.insert(name.to_string(),
   inputs.iter().map(|s|format!("{name}:{s}")).collect());
  self.node_outputs.insert(name.to_string(),
   outputs.iter().map(|s|format!("{name}:{s}")).collect());
  for s in inputs.iter().chain(outputs.iter()){
   self.socket_node.insert(format!("{name}:{s}"),name.to_string());}}
 pub fn link(&mut self,from:&str,to:&str){
  self.links.push((from.to_string(),to.to_string()));}
 fn downstream(&self,socket:&str)->Vec<String>{
  self.links.iter().filter(|(f,_)|f==socket).map(|(_,t)|t.clone()).collect()}
 fn upstream(&self,socket:&str)->Vec<String>{
  self.links.iter().filter(|(_,t)|t==socket).map(|(f,_)|f.clone()).collect()}
}
/// Whether a node is a supported value node for partial evaluation.
pub fn is_supported_value_node(graph:&Graph,node:&str)->bool{
 graph.value_nodes.contains(node)}
/// Evaluate downstream from initial sockets; returns evaluated nodes
/// in evaluation order.
pub fn eval_downstream<F,G>(graph:&Graph,initial:&[String],
 mut evaluate_node:F,mut propagate:G)->Vec<String>
where F:FnMut(&str)->Vec<String>,G:FnMut(&str,&str)->bool{
 let mut queue:VecDeque<String>=initial.iter().cloned().collect();
 let mut evaluated:Vec<String>=Vec::new();
 let mut seen:HashSet<String>=HashSet::new();
 while let Some(socket)=queue.pop_front(){
  for target in graph.downstream(&socket){
   if !propagate(&socket,&target){continue;}
   let Some(node)=graph.socket_node.get(&target) else{continue};
   if !seen.insert(node.clone()){continue;}
   evaluated.push(node.clone());
   for out in evaluate_node(node){queue.push_back(out);}}}
 evaluated}
/// Targets found by upstream evaluation.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct UpstreamEvalTargets{
 pub sockets:HashSet<String>,
 pub value_nodes:HashSet<String>,
 pub group_inputs:HashSet<String>,
}
/// Walk upstream from initial sockets collecting value nodes and
/// group inputs that feed them.
pub fn eval_upstream<F>(graph:&Graph,initial:&[String],
 group_input_nodes:&HashSet<String>,mut get_inputs:F)->UpstreamEvalTargets
where F:FnMut(&str)->Vec<String>{
 let mut targets=UpstreamEvalTargets::default();
 let mut queue:VecDeque<String>=initial.iter().cloned().collect();
 let mut seen:HashSet<String>=HashSet::new();
 while let Some(socket)=queue.pop_front(){
  if !seen.insert(socket.clone()){continue;}
  targets.sockets.insert(socket.clone());
  for source in graph.upstream(&socket){
   let Some(node)=graph.socket_node.get(&source) else{continue};
   if is_supported_value_node(graph,node){
    targets.value_nodes.insert(node.clone());continue;}
   if group_input_nodes.contains(node){
    targets.group_inputs.insert(source.clone());continue;}
   for input in get_inputs(node){queue.push_back(input);}}}
 targets}
#[cfg(test)]
mod tests{use super::*;
 fn graph()->Graph{
  let mut g=Graph::default();
  g.add_node("Value",&[],&["Value"]);
  g.add_node("Math",&["A","B"],&["Value"]);
  g.add_node("Out",&["Value"],&[]);
  g.link("Value:Value","Math:A");g.link("Math:Value","Out:Value");
  g.value_nodes.insert("Value".to_string());g}
 #[test]fn downstream_evaluates_in_order(){
  let g=graph();
  let order=eval_downstream(&g,&["Value:Value".to_string()],
   |node|g.node_outputs.get(node).cloned().unwrap_or_default(),|_,_|true);
  assert_eq!(order,vec!["Math".to_string(),"Out".to_string()]);}
 #[test]fn upstream_finds_value_node(){
  let g=graph();
  let targets=eval_upstream(&g,&["Out:Value".to_string()],&HashSet::new(),
   |node|g.node_inputs.get(node).cloned().unwrap_or_default());
  assert!(targets.value_nodes.contains("Value"));}
 #[test]fn propagate_gate_blocks(){
  let g=graph();
  let order=eval_downstream(&g,&["Value:Value".to_string()],|_|Vec::new(),|_,_|false);
  assert!(order.is_empty());}
}
