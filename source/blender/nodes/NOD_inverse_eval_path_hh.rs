//! Rust mirror of `source/blender/nodes/NOD_inverse_eval_path.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_inverse_eval_path.hh";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written-partial: tree/link traversal reduced to graph stand-in";

use std::collections::{BTreeMap,BTreeSet,VecDeque};
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct LocalInverseEvalTargets{
 pub input_sockets:Vec<(i32,i32)>,pub group_inputs:Vec<String>,pub value_nodes:Vec<i32>}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct InverseGraph{
 pub predecessors:BTreeMap<(i32,i32),Vec<(i32,i32)>>,
 pub group_input_for:BTreeMap<(i32,i32),String>,pub value_node_for:BTreeMap<(i32,i32),i32>}
pub fn find_local_inverse_eval_targets(graph:&InverseGraph,initial:(i32,i32))->LocalInverseEvalTargets{
 let mut targets=LocalInverseEvalTargets::default();
 let mut seen=BTreeSet::new();let mut queue=VecDeque::from([initial]);
 while let Some(cur)=queue.pop_front(){if !seen.insert(cur){continue;}
  targets.input_sockets.push(cur);
  if let Some(g)=graph.group_input_for.get(&cur){if !targets.group_inputs.contains(g){targets.group_inputs.push(g.clone());}}
  if let Some(v)=graph.value_node_for.get(&cur){if !targets.value_nodes.contains(v){targets.value_nodes.push(*v);}}
  if let Some(preds)=graph.predecessors.get(&cur){for p in preds{queue.push_back(*p);}}}
 targets}
pub fn foreach_element_on_inverse_eval_path(graph:&InverseGraph,initial:(i32,i32),context:u64,
 mut foreach_context:impl FnMut(u64),mut foreach_socket:impl FnMut(u64,i32,i32)){
 foreach_context(context);
 for(node,socket)in find_local_inverse_eval_targets(graph,initial).input_sockets{
  foreach_socket(context,node,socket);}}
#[cfg(test)] mod tests{use super::*;#[test]fn path(){
 let mut g=InverseGraph::default();g.predecessors.insert((2,0),vec![(1,0)]);
 g.group_input_for.insert((1,0),"A".into());
 let t=find_local_inverse_eval_targets(&g,(2,0));
 assert_eq!(t.input_sockets.len(),2);assert_eq!(t.group_inputs,vec!["A"]);}}
