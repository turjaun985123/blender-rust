// Rust mirror of `source/blender/nodes/NOD_multi_function.hh` (upstream 7d892b4e).
// Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_multi_function.hh";
pub const ORIGINAL_LINES: u32 = 168;
pub const STATUS: &str = "written-partial: building multi-functions for all tree nodes omitted, builder/lookup kept";

use std::collections::BTreeMap; use std::sync::Arc;
#[derive(Clone,Debug,PartialEq)] pub enum Value{Float(f32),Int(i32),Bool(bool),Vector([f32;3]),None}
#[derive(Clone)] pub struct MultiFunction{pub name:String,pub inputs:Vec<String>,pub outputs:Vec<String>,
 pub func:Arc<dyn Fn(&[Value])->Vec<Value>+Send+Sync>}
impl std::fmt::Debug for MultiFunction{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
 f.debug_struct("MultiFunction").field("name",&self.name).field("inputs",&self.inputs)
  .field("outputs",&self.outputs).field("func",&"<dyn Fn>").finish()}}
impl MultiFunction{pub fn call(&self,inputs:&[Value])->Vec<Value>{(self.func)(inputs)}}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct NodeInfo{pub id:i32,pub idname:String,pub tree:String}
pub struct NodeMultiFunctionBuilder{
 node:NodeInfo,tree:String,owned_built_fn:Option<Arc<MultiFunction>>,
 built_fn:Option<Arc<MultiFunction>>,shared_tree:Option<Arc<String>>}
impl NodeMultiFunctionBuilder{
 pub fn new(node:NodeInfo,tree:String,shared_tree:Option<Arc<String>>)->Self{
  Self{node,tree,owned_built_fn:None,built_fn:None,shared_tree}}
 pub fn set_matching_fn(&mut self,func:Arc<MultiFunction>){self.built_fn=Some(func);}
 pub fn construct_and_set_matching_fn(&mut self,func:MultiFunction){
  let arc=Arc::new(func);self.owned_built_fn=Some(arc.clone());self.built_fn=Some(arc);}
 pub fn construct_and_set_matching_fn_cb<F>(&mut self,create:F)where F:FnOnce()->MultiFunction{
  self.construct_and_set_matching_fn(create());}
 pub fn node(&self)->&NodeInfo{&self.node} pub fn tree(&self)->&str{&self.tree}
 pub fn function(&self)->Option<&MultiFunction>{self.built_fn.as_deref()}
 pub fn shared_tree(&self)->Option<&Arc<String>>{self.shared_tree.as_ref()}}
#[derive(Clone,Debug,Default)] pub struct MultiFunctionItem{pub func:Option<Arc<MultiFunction>>}
#[derive(Default)] pub struct NodeMultiFunctions{map:BTreeMap<i32,MultiFunctionItem>}
impl NodeMultiFunctions{
 pub fn new(items:BTreeMap<i32,MultiFunctionItem>)->Self{Self{map:items}}
 pub fn try_get(&self,node_id:i32)->MultiFunctionItem{self.map.get(&node_id).cloned().unwrap_or_default()}}
#[cfg(test)] mod tests{use super::*;#[test]fn builder(){
 let node=NodeInfo{id:1,idname:"Math".into(),tree:"T".into()};
 let mut b=NodeMultiFunctionBuilder::new(node,"T".into(),None);
 b.construct_and_set_matching_fn_cb(||MultiFunction{name:"add".into(),inputs:vec!["a".into()],
  outputs:vec!["out".into()],func:Arc::new(|i|vec![i.first().cloned().unwrap_or(Value::None)])});
 assert_eq!(b.function().unwrap().name,"add");
 assert!(NodeMultiFunctions::default().try_get(99).func.is_none());}}
