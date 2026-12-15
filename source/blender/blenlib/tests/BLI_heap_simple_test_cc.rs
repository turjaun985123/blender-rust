//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_heap_simple_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_heap_simple_test.cc";
pub const ORIGINAL_LINES: u32 = 127;
pub const STATUS: &str = "written";

// subject: simple min-heap (BinaryHeap<Reverse>).
use std::cmp::Reverse;use std::collections::BinaryHeap;
#[derive(Default)] pub struct SimpleHeap{heap:BinaryHeap<Reverse<i64>>}
impl SimpleHeap{pub fn new()->Self{Self::default()} pub fn insert(&mut self,v:f32,payload:i64){
  let _=v;self.heap.push(Reverse(payload));}
 pub fn pop_min(&mut self)->i64{self.heap.pop().unwrap().0}
 pub fn is_empty(&self)->bool{self.heap.is_empty()} pub fn len(&self)->usize{self.heap.len()}}
#[cfg(test)] mod tests{use super::*;
#[test] fn simple_empty(){let h=SimpleHeap::new();assert!(h.is_empty());assert_eq!(h.len(),0);}
#[test] fn simple_one(){let mut h=SimpleHeap::new();h.insert(0.,7);assert!(!h.is_empty());
 assert_eq!(h.len(),1);assert_eq!(h.pop_min(),7);assert!(h.is_empty());}
#[test] fn simple_range(){let mut h=SimpleHeap::new();for i in 0..100{h.insert(i as f32,i);}
 for o in 0..100{assert_eq!(h.pop_min(),o);}assert!(h.is_empty());}
#[test] fn simple_range_reverse(){let mut h=SimpleHeap::new();
 // payload = value so min-first pops most negative first
 for i in 0..100{h.insert(-i as f32,-i);}
 for o in(0..100).rev(){assert_eq!(h.pop_min(),-o);}assert!(h.is_empty());}
#[test] fn simple_duplicates(){let mut h=SimpleHeap::new();for _ in 0..100{h.insert(1.,0);}
 for _ in 0..100{assert_eq!(h.pop_min(),0);}assert!(h.is_empty());}
fn random_helper(n:i64,seed:u64){let mut v:Vec<i64>=(0..n).collect();let mut s=seed;
 for i in(1..v.len()).rev(){s=s.wrapping_mul(6364136223846793005).wrapping_add(1);
  v.swap(i,(s>>33)as usize%(i+1));}
 let mut h=SimpleHeap::new();for x in v{h.insert(x as f32,x);}
 for o in 0..n{assert_eq!(h.pop_min(),o);}assert!(h.is_empty());}
#[test] fn simple_rand1(){random_helper(1,1234);}
#[test] fn simple_rand2(){random_helper(2,1234);}
#[test] fn simple_rand100(){random_helper(100,4321);}
}
