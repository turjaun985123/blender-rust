//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_trace_values.hh`.
//!
//! Value tracing for bundle/closure signatures modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_trace_values.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 55;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: compute-context cache traversal modelled over a flat link graph";

use std::collections::{HashMap,HashSet,VecDeque};
/// A bundle/closure signature: named typed items.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct Signature{pub items:Vec<(String,String)>}
impl Signature{
 pub fn new(items:&[(&str,&str)])->Self{Self{
  items:items.iter().map(|(n,t)|(n.to_string(),t.to_string())).collect()}}
}
/// Linked signatures gathered by tracing a socket through links.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct LinkedSignatures{pub signatures:Vec<Signature>}
impl LinkedSignatures{
 pub fn merged(&self)->Signature{
  let mut items:Vec<(String,String)>=Vec::new();
  for signature in &self.signatures{
   for item in &signature.items{
    if !items.contains(item){items.push(item.clone());}}}
  Signature{items}}
}
/// Flat tracing graph: socket -> linked sockets, socket -> signature
/// when the socket is a bundle/closure source or target.
#[derive(Clone,Debug,Default)]
pub struct TraceGraph{
 pub links:HashMap<String,Vec<String>>,
 pub signatures:HashMap<String,Signature>,
}
impl TraceGraph{
 pub fn link(&mut self,from:&str,to:&str){
  self.links.entry(from.to_string()).or_default().push(to.to_string());
  self.links.entry(to.to_string()).or_default().push(from.to_string());}
 fn gather(&self,start:&str)->LinkedSignatures{
  let mut result=LinkedSignatures::default();
  let mut queue:VecDeque<String>=VecDeque::from([start.to_string()]);
  let mut seen:HashSet<String>=HashSet::new();
  while let Some(socket)=queue.pop_front(){
   if !seen.insert(socket.clone()){continue;}
   if let Some(signature)=self.signatures.get(&socket){
    result.signatures.push(signature.clone());}
   if let Some(linked)=self.links.get(&socket){
    for next in linked{queue.push_back(next.clone());}}}
  result}
}
/// Signatures of bundle targets linked from an origin socket.
pub fn gather_linked_target_bundle_signatures(
 graph:&TraceGraph,socket:&str)->LinkedSignatures{graph.gather(socket)}
/// Signatures of bundle origins linked to a target socket.
pub fn gather_linked_origin_bundle_signatures(
 graph:&TraceGraph,socket:&str)->LinkedSignatures{graph.gather(socket)}
/// Signatures of closure targets linked from an origin socket.
pub fn gather_linked_target_closure_signatures(
 graph:&TraceGraph,socket:&str)->LinkedSignatures{graph.gather(socket)}
/// Signatures of closure origins linked to a target socket.
pub fn gather_linked_origin_closure_signatures(
 graph:&TraceGraph,socket:&str)->LinkedSignatures{graph.gather(socket)}
/// Compute context for closure evaluation: the closure socket's
/// context extended by the source location when present.
pub fn compute_context_for_closure_evaluation(
 closure_socket_context:&[String],source_location:Option<&str>)
 ->Vec<String>{
 let mut context=closure_socket_context.to_vec();
 if let Some(location)=source_location{
  context.push(location.to_string());}
 context}
/// Find the index menu-switch node feeding a socket, if any.
pub fn find_origin_index_menu_switch(graph:&TraceGraph,socket:&str,
 node_idnames:&HashMap<String,String>)->Option<String>{
 let mut queue:VecDeque<String>=VecDeque::from([socket.to_string()]);
 let mut seen:HashSet<String>=HashSet::new();
 while let Some(current)=queue.pop_front(){
  if !seen.insert(current.clone()){continue;}
  let node=current.split(':').next().unwrap_or("");
  if node_idnames.get(node).map(|i|i.as_str())
   ==Some("GeometryNodeIndexSwitch"){
   return Some(node.to_string());}
  if let Some(linked)=graph.links.get(&current){
   for next in linked{queue.push_back(next.clone());}}}
 None}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn gathers_linked_signatures(){
  let mut g=TraceGraph::default();
  g.link("Combine:Bundle","Separate:Bundle");
  g.signatures.insert("Combine:Bundle".into(),
   Signature::new(&[("Value","NodeSocketFloat")]));
  let linked=gather_linked_origin_bundle_signatures(&g,"Separate:Bundle");
  assert_eq!(linked.merged().items.len(),1);}
 #[test]fn closure_context_extended(){
  let ctx=compute_context_for_closure_evaluation(
   &["Group".to_string()],Some("Closure"));
  assert_eq!(ctx,vec!["Group".to_string(),"Closure".to_string()]);
  assert_eq!(compute_context_for_closure_evaluation(&ctx,None),ctx);}
 #[test]fn finds_index_switch(){
  let mut g=TraceGraph::default();
  g.link("Switch:Output","Math:A");
  let mut idnames=HashMap::new();
  idnames.insert("Switch".to_string(),"GeometryNodeIndexSwitch".to_string());
  assert_eq!(find_origin_index_menu_switch(&g,"Math:A",&idnames),
             Some("Switch".to_string()));}
}
