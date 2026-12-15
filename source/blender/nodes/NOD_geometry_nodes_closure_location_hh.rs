//! Rust mirror of `source/blender/nodes/NOD_geometry_nodes_closure_location.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_closure_location.hh";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

use std::sync::Mutex;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub struct ClosureEvalLocation{
 pub orig_node_tree_session_uid:u32,pub evaluate_closure_node_id:i32,pub compute_context_hash:u64}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct ClosureSourceLocation{
 pub tree:String,pub closure_output_node_id:i32,pub compute_context_hash:u64,pub has_compute_context:bool}
impl ClosureSourceLocation{pub fn hash_matches(&self,hash:u64)->bool{self.compute_context_hash==hash}}
#[derive(Debug,Default)] pub struct ClosureEvalLog{pub evaluations:Mutex<Vec<ClosureEvalLocation>>}
impl ClosureEvalLog{pub fn log(&self,loc:ClosureEvalLocation){self.evaluations.lock().unwrap().push(loc);}
 pub fn len(&self)->usize{self.evaluations.lock().unwrap().len()}
 pub fn is_empty(&self)->bool{self.len()==0}}
#[cfg(test)] mod tests{use super::*;#[test]fn log(){
 let l=ClosureEvalLog::default();
 l.log(ClosureEvalLocation{orig_node_tree_session_uid:1,evaluate_closure_node_id:2,compute_context_hash:3});
 assert_eq!(l.len(),1);}}
