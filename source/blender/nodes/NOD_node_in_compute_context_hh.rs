//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_node_in_compute_context.hh`.
//!
//! Compute-context identity types modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_node_in_compute_context.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 202;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::HashMap;
/// A compute context: the chain of nodes identifying one evaluation
/// instance of a tree (inside a group or repeat zone).
#[derive(Clone,Debug,Default,PartialEq,Eq,Hash)]
pub struct ComputeContext{pub path:Vec<String>}
impl ComputeContext{
 pub fn root()->Self{Self{path:Vec::new()}}
 pub fn child(&self,node_name:&str)->Self{
  let mut path=self.path.clone();path.push(node_name.to_string());Self{path}}
 pub fn parent(&self)->Option<Self>{
  if self.path.is_empty(){None}
  else{Some(Self{path:self.path[..self.path.len()-1].to_vec()})}}
 pub fn depth(&self)->usize{self.path.len()}
 pub fn is_root(&self)->bool{self.path.is_empty()}
}
/// A node together with the context it is evaluated in.
#[derive(Clone,Debug,PartialEq,Eq,Hash)]
pub struct NodeInContext{pub context:ComputeContext,pub node_name:String}
impl NodeInContext{
 pub fn new(context:ComputeContext,node_name:&str)->Self{
  Self{context,node_name:node_name.to_string()}}
 pub fn child_context(&self)->ComputeContext{self.context.child(&self.node_name)}
}
/// A socket of a node in a context.
#[derive(Clone,Debug,PartialEq,Eq,Hash)]
pub struct SocketInContext{
 pub node:NodeInContext,pub socket_identifier:String,pub is_input:bool}
impl SocketInContext{
 pub fn new(node:NodeInContext,identifier:&str,is_input:bool)->Self{
  Self{node,socket_identifier:identifier.to_string(),is_input}}
}
/// A whole tree in a context (the root tree has the empty context).
#[derive(Clone,Debug,PartialEq,Eq,Hash)]
pub struct TreeInContext{pub context:ComputeContext,pub tree_name:String}
impl TreeInContext{
 pub fn root(tree_name:&str)->Self{
  Self{context:ComputeContext::root(),tree_name:tree_name.to_string()}}
 pub fn node(&self,node_name:&str)->NodeInContext{
  NodeInContext::new(self.context.clone(),node_name)}
}
/// Cache keyed by node-in-context, as used by inference passes.
#[derive(Clone,Debug,Default)]
pub struct ContextCache<T>{map:HashMap<NodeInContext,T>}
impl<T> ContextCache<T>{
 pub fn new()->Self{Self{map:HashMap::new()}}
 pub fn insert(&mut self,key:NodeInContext,value:T){self.map.insert(key,value);}
 pub fn get(&self,key:&NodeInContext)->Option<&T>{self.map.get(key)}
 pub fn len(&self)->usize{self.map.len()}
 pub fn is_empty(&self)->bool{self.map.is_empty()}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn context_nesting(){
  let root=TreeInContext::root("Tree");
  let group=root.node("Group");
  let inner=NodeInContext::new(group.child_context(),"Inner");
  assert_eq!(inner.context.depth(),1);
  assert_eq!(inner.context.parent(),Some(ComputeContext::root()));}
 #[test]fn same_node_different_context_differs(){
  let a=NodeInContext::new(ComputeContext::root(),"N");
  let b=NodeInContext::new(ComputeContext::root().child("G"),"N");
  assert_ne!(a,b);
  let mut cache=ContextCache::new();cache.insert(a.clone(),1);cache.insert(b,2);
  assert_eq!(cache.get(&a),Some(&1));assert_eq!(cache.len(),2);}
 #[test]fn socket_identity(){
  let s=SocketInContext::new(TreeInContext::root("T").node("N"),"Value",true);
  assert!(s.is_input);assert_eq!(s.socket_identifier,"Value");}
}
