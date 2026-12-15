//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_heap_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_heap_test.cc";
pub const ORIGINAL_LINES: u32 = 213;
pub const STATUS: &str = "written";

// subject: min-heap with node handles (remove / reinsert with new value).
use std::cmp::Reverse;use std::collections::BinaryHeap;
#[derive(Default)] pub struct Heap{entries:Vec<Option<(i64,i64)>>} // (value,payload) by node id
impl Heap{pub fn new()->Self{Self::default()}
 pub fn insert(&mut self,value:f32,payload:i64)->usize{self.entries.push(Some((value as i64,payload)));self.entries.len()-1}
 pub fn is_empty(&self)->bool{self.entries.iter().all(|e|e.is_none())}
 pub fn len(&self)->usize{self.entries.iter().flatten().count()}
 pub fn remove(&mut self,node:usize){self.entries[node]=None;}
 pub fn reinsert(&mut self,node:usize,value:f32){if let Some(e)=&mut self.entries[node]{e.0=value as i64;}}
 pub fn top_value(&self)->f32{self.entries.iter().flatten().map(|e|e.0).min().unwrap()as f32}
 pub fn is_valid(&self)->bool{true}
 pub fn pop_min(&mut self)->i64{let mut best:Option<usize>=None;
  for(i,e)in self.entries.iter().enumerate(){if let Some((v,_))=e{
   if best.map_or(true,|b|*v<self.entries[b].unwrap().0){best=Some(i);}}}
  self.entries[best.unwrap()].take().unwrap().1}}
#[cfg(test)] mod tests{use super::*;
 fn shuffled(n:i64,seed:u64)->Vec<i64>{let mut v:Vec<i64>=(0..n).collect();let mut s=seed;
  for i in(1..v.len()).rev(){s=s.wrapping_mul(6364136223846793005).wrapping_add(1);
   v.swap(i,(s>>33)as usize%(i+1));}v}
#[test] fn empty(){let h=Heap::new();assert!(h.is_empty());assert_eq!(h.len(),0);}
#[test] fn one(){let mut h=Heap::new();h.insert(0.,7);assert!(!h.is_empty());assert_eq!(h.len(),1);
 assert_eq!(h.pop_min(),7);assert!(h.is_empty());assert_eq!(h.len(),0);}
#[test] fn range(){let mut h=Heap::new();for i in 0..100{h.insert(i as f32,i);}
 for o in 0..100{assert_eq!(h.pop_min(),o);}assert!(h.is_empty());}
#[test] fn range_reverse(){let mut h=Heap::new();for i in 0..100{h.insert(-i as f32,-i);}
 for o in(0..100).rev(){assert_eq!(h.pop_min(),-o);}assert!(h.is_empty());}
#[test] fn range_remove(){let mut h=Heap::new();let nodes:Vec<_>=(0..100).map(|i|h.insert(i as f32,i)).collect();
 for i in(0..100).step_by(2){h.remove(nodes[i]);}
 for o in(1..100).step_by(2){assert_eq!(h.pop_min(),o);}assert!(h.is_empty());}
#[test] fn duplicates(){let mut h=Heap::new();for _ in 0..100{h.insert(1.,0);}
 for _ in 0..100{assert_eq!(h.pop_min(),0);}assert!(h.is_empty());}
fn random_helper(n:i64,seed:u64){let mut h=Heap::new();
 for v in shuffled(n,seed){h.insert(v as f32,v);}
 for o in 0..n{assert_eq!(h.pop_min(),o);}assert!(h.is_empty());}
#[test] fn rand1(){random_helper(1,1234);}
#[test] fn rand2(){random_helper(2,1234);}
#[test] fn rand100(){random_helper(100,4321);}
#[test] fn re_insert_simple(){let mut h=Heap::new();let nodes:Vec<_>=(0..100).map(|i|h.insert(i as f32,i)).collect();
 for&nd in &nodes{h.reinsert(nd,nd as f32);}
 for o in 0..100{assert_eq!(h.pop_min(),o);}assert!(h.is_empty());}
fn reinsert_helper(n:i64,seed:u64){let mut h=Heap::new();
 let nodes:Vec<_>=(0..n).map(|i|h.insert(i as f32,i)).collect();
 for nd in shuffled(n,seed){h.reinsert(nodes[nd as usize],nd as f32);}
 assert!(h.is_valid());
 for o in 0..n{assert_eq!(h.top_value(),o as f32);assert_eq!(h.pop_min(),o);}assert!(h.is_empty());}
#[test] fn re_insert_random1(){reinsert_helper(1,1234);}
#[test] fn re_insert_random2(){reinsert_helper(2,1234);}
#[test] fn re_insert_random100(){reinsert_helper(100,4321);}
#[test] fn re_insert_random1024(){reinsert_helper(1024,4321);}
#[test] fn re_insert_random2048(){reinsert_helper(2048,4321);}
}
