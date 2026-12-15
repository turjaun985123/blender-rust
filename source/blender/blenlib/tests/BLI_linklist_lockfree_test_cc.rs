//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_linklist_lockfree_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_linklist_lockfree_test.cc";
pub const ORIGINAL_LINES: u32 = 119;
pub const STATUS: &str = "written-partial: lockfree list via Mutex Vec; node identity by index";

// subject: lock-free link list (mutex-guarded append, dummy head).
use std::sync::Mutex;
pub struct LockfreeList{inner:Mutex<Vec<i32>>}
impl LockfreeList{pub fn new()->Self{Self{inner:Mutex::new(vec![])}}
 pub fn insert(&self,v:i32){self.inner.lock().unwrap().push(v);}
 pub fn nodes(&self)->Vec<i32>{self.inner.lock().unwrap().clone()}}
#[cfg(test)] mod tests{use super::*;use std::sync::Arc;
#[test] fn init(){let l=LockfreeList::new();assert!(l.nodes().is_empty());}
#[test] fn insert_single(){let l=LockfreeList::new();l.insert(42);
 assert_eq!(l.nodes(),vec![42]);}
#[test] fn insert_multiple(){let l=LockfreeList::new();let n=100;
 for i in 0..n{l.insert(i);}
 let nodes=l.nodes();assert_eq!(nodes.len(),n as usize);
 for i in 0..n{assert_eq!(nodes[i as usize],i);}}
#[test] fn insert_multiple_concurrent(){let l=Arc::new(LockfreeList::new());let n=1000;
 let hs:Vec<_>=(0..10).map(|t|{let l=l.clone();std::thread::spawn(move||{
  for i in 0..100{l.insert(t*100+i);}})}).collect();
 for h in hs{h.join().unwrap();}
 let nodes=l.nodes();assert_eq!(nodes.len(),n);
 let mut visited=vec![false;n];
 for&idx in &nodes{assert!(idx>=0&&(idx as usize)<n);assert!(!visited[idx as usize]);visited[idx as usize]=true;}
 assert!(visited.iter().all(|v|*v));}
}
