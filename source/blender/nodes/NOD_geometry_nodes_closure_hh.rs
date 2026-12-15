//! Rust mirror of `source/blender/nodes/NOD_geometry_nodes_closure.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_closure.hh";
pub const ORIGINAL_LINES: u32 = 155;
pub const STATUS: &str = "written-partial: lazy-function/resource-scope internals and from_multi_function omitted";

use std::collections::BTreeMap; use std::sync::{Arc,Mutex};
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct IndexRange{pub start:i32,pub size:i32}
impl IndexRange{pub fn new(start:i32,size:i32)->Self{Self{start,size}} pub fn end(&self)->i32{self.start+self.size}
 pub fn contains(&self,i:i32)->bool{i>=self.start&&i<self.end()}}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct ClosureFunctionIndices{
 pub input_main:IndexRange,pub input_output_usages:IndexRange,pub output_data_reference_sets:BTreeMap<i32,i32>,
 pub output_main:IndexRange,pub output_input_usages:IndexRange}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct ClosureSignature{pub inputs:Vec<String>,pub outputs:Vec<String>}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct ClosureSourceLocation{pub tree:String,pub closure_output_node_id:i32,pub compute_context_hash:u64}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct ClosureEvalLocation{pub orig_node_tree_session_uid:u32,pub evaluate_closure_node_id:i32,pub compute_context_hash:u64}
#[derive(Debug,Default)] pub struct ClosureEvalLog{pub evaluations:Mutex<Vec<ClosureEvalLocation>>}
#[derive(Clone,Debug,PartialEq)] pub enum SocketValue{Float(f32),Int(i32),Bool(bool),String(String),None}
pub type ClosurePtr=Arc<Closure>;
#[derive(Debug)] pub struct Closure{
 signature:Arc<ClosureSignature>,source_location:Option<ClosureSourceLocation>,
 eval_log:Option<Arc<ClosureEvalLog>>,function_name:String,indices:ClosureFunctionIndices,
 default_input_values:Vec<SocketValue>,captured_values:Vec<SocketValue>}
impl Closure{
 pub fn new(signature:Arc<ClosureSignature>,function_name:String,indices:ClosureFunctionIndices,
  defaults:Vec<SocketValue>,source:Option<ClosureSourceLocation>,log:Option<Arc<ClosureEvalLog>>,
  captured:Vec<SocketValue>)->ClosurePtr{Arc::new(Self{signature,source_location:source,eval_log:log,
   function_name,indices,default_input_values:defaults,captured_values:captured})}
 pub fn signature(&self)->&ClosureSignature{&self.signature}
 pub fn indices(&self)->&ClosureFunctionIndices{&self.indices}
 pub fn function_name(&self)->&str{&self.function_name}
 pub fn source_location(&self)->Option<&ClosureSourceLocation>{self.source_location.as_ref()}
 pub fn eval_log_ptr(&self)->Option<Arc<ClosureEvalLog>>{self.eval_log.clone()}
 pub fn default_input_value(&self,index:usize)->&SocketValue{&self.default_input_values[index]}
 pub fn default_input_values(&self)->&[SocketValue]{&self.default_input_values}
 pub fn captured_values(&self)->&[SocketValue]{&self.captured_values}
 pub fn log_evaluation(&self,location:ClosureEvalLocation){
  if let Some(log)=&self.eval_log{log.evaluations.lock().unwrap().push(location);}}}
#[cfg(test)] mod tests{use super::*;#[test]fn closure_log(){
 let log=Arc::new(ClosureEvalLog::default());
 let c=Closure::new(Arc::new(ClosureSignature::default()),"f".into(),ClosureFunctionIndices::default(),
  vec![SocketValue::Float(1.0)],None,Some(log.clone()),vec![]);
 c.log_evaluation(ClosureEvalLocation{orig_node_tree_session_uid:1,evaluate_closure_node_id:2,compute_context_hash:3});
 assert_eq!(log.evaluations.lock().unwrap().len(),1);
 assert_eq!(c.default_input_value(0),&SocketValue::Float(1.0));}}
