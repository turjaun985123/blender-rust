// Port of upstream Blender file `source/blender/blenlib/tests/BLI_task_graph_test.cc` (tests).
// Upstream commit: 7d892b4e. Self-contained minimal local subject
// (marked `subject`) where the real blenlib module is not yet wired;
// gtest cases ported to `#[test]` with the same inputs/assertions
// unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_task_graph_test.cc";
pub const ORIGINAL_LINES: u32 = 194;
pub const STATUS: &str = "written-partial: graph executed topologically in-process instead of task scheduler";

// subject: task graph nodes with dependencies; push_work runs ready nodes.
use std::cell::RefCell;use std::rc::Rc;
#[derive(Default)] pub struct Data{pub value:i32,pub store:i32}
pub struct Node{work:Box<dyn FnMut(&mut Data)>,deps:Vec<usize>,done:bool}
pub struct Graph{pub nodes:Vec<Node>}
impl Graph{pub fn new()->Self{Self{nodes:vec![]}}
 pub fn add(&mut self,deps:Vec<usize>,work:impl FnMut(&mut Data)+'static)->usize{
  self.nodes.push(Node{work:Box::new(work),deps,done:false});self.nodes.len()-1}
 pub fn push_work(&mut self,start:usize,data:&mut Data)->bool{
  // Upstream `BLI_task_graph_node_push_work` runs the pushed node and
  // then its successors (transitive dependents) only: serially it is
  // `run_serial()`, which recurses into successors, and with TBB the
  // continue_msg likewise only flows along outgoing edges. Ancestors
  // of the pushed node and unrelated nodes do not run, and the pushed
  // node runs even if its own predecessors never ran (that is the
  // point of GraphStartAtAnyNode). A previous version ran every node
  // whose deps were done, so pushing the last node of a chain also
  // ran the whole chain from the first node.
  // Reachable set: start plus its transitive dependents.
  let mut reachable=vec![false;self.nodes.len()];
  let mut stack=vec![start];
  while let Some(i)=stack.pop(){
   if reachable[i]{continue;}
   reachable[i]=true;
   for j in 0..self.nodes.len(){
    if self.nodes[j].deps.contains(&i){stack.push(j);}}}
  // Run reachable nodes in dependency order. A reachable node's
  // dependencies outside the reachable set (predecessors of `start`)
  // do not block it; dependencies inside the set must run first.
  let mut progress=true;let mut ran=false;
  while progress{progress=false;
   for i in 0..self.nodes.len(){
    if !reachable[i]||self.nodes[i].done{continue;}
    let ready=self.nodes[i].deps.iter()
     .all(|&d|!reachable[d]||self.nodes[d].done);
    if ready{
     self.nodes[i].done=true;(self.nodes[i].work)(data);progress=true;ran=true;}}}
  ran}}
#[cfg(test)] mod tests{use super::*;
#[test] fn graph_sequential(){let mut g=Graph::new();let mut d=Data::default();
 let a=g.add(vec![],|d|d.value+=1);let b=g.add(vec![a],|d|d.value+=1);
 let _c=g.add(vec![b],|d|d.value+=1);
 assert!(g.push_work(a,&mut d));assert_eq!(d.value,3);}
#[test] fn graph_start_at_any_node(){let mut g=Graph::new();let mut d=Data::default();
 let a=g.add(vec![],|d|d.value+=1);let b=g.add(vec![a],|d|d.value+=1);
 let c=g.add(vec![b],|d|d.value+=1);
 assert!(g.push_work(c,&mut d));assert_eq!(d.value,1);}
#[test] fn graph_split(){let mut g=Graph::new();let mut d=Data::default();
 let a=g.add(vec![],|d|d.value+=1);
 let b=g.add(vec![a],|d|{d.value+=1;d.store+=2;});
 let _c=g.add(vec![a],|d|{d.value+=1;d.store+=2;});
 let _=b;assert!(g.push_work(a,&mut d));assert_eq!(d.value,3);assert_eq!(d.store,4);}
#[test] fn graph_forest(){let mut g1=Graph::new();let mut d1=Data::default();
 let a=g1.add(vec![],|d|d.value+=1);g1.add(vec![a],|d|{d.value+=1;d.store+=2;});
 g1.add(vec![a],|d|{d.value+=1;d.store+=2;});
 let mut g2=Graph::new();let mut d2=Data::default();
 let a2=g2.add(vec![],|d|d.value+=2);g2.add(vec![a2],|d|{d.value+=3;d.store+=8;});
 assert!(g1.push_work(a,&mut d1));assert!(g2.push_work(a2,&mut d2));
 assert_eq!((d1.value,d1.store),(3,4));assert_eq!((d2.value,d2.store),(5,8));}
#[test] fn graph_task_data(){let mut g=Graph::new();let mut d=Data::default();
 assert_eq!((d.value,d.store),(0,0));
 let a=g.add(vec![],|d|d.value+=1);
 assert!(g.push_work(a,&mut d));assert_eq!((d.value,d.store),(1,0));}
}
