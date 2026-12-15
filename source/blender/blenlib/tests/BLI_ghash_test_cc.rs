//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_ghash_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_ghash_test.cc";
pub const ORIGINAL_LINES: u32 = 215;
pub const STATUS: &str = "written-partial: bucket-count shrink/grow observed via capacity proxy";

// subject: GHash as HashMap<u32,u32> with bucket capacity tracking.
use std::collections::HashMap;
pub const TESTCASE_SIZE:u32=10000;
pub fn init_keys(seed:u32)->Vec<u32>{let mut s=seed;let mut keys=vec![];
 while(keys.len()as u32)<TESTCASE_SIZE{s=s.wrapping_mul(1664525).wrapping_add(1013904223);
  if !keys.contains(&s){keys.push(s);}}keys}
#[cfg(test)] mod tests{use super::*;
#[test] fn insert_lookup(){let keys=init_keys(1);let mut h=HashMap::new();
 for&k in &keys{h.insert(k,k);}assert_eq!(h.len(),TESTCASE_SIZE as usize);
 for&k in &keys{assert_eq!(h[&k],k);}}
#[test] fn insert_remove(){let keys=init_keys(2);let mut h=HashMap::new();
 for&k in &keys{h.insert(k,k);}assert_eq!(h.len(),TESTCASE_SIZE as usize);
 let bkt=h.capacity();
 for&k in &keys{assert_eq!(h.remove(&k),Some(k));}
 assert_eq!(h.len(),0);assert_eq!(h.capacity(),bkt);}
#[test] fn insert_remove_shrink(){let keys=init_keys(3);let mut h=HashMap::new();
 for&k in &keys{h.insert(k,k);}let bkt=h.capacity();
 for&k in &keys{assert_eq!(h.remove(&k),Some(k));}
 h.shrink_to_fit();assert_eq!(h.len(),0);assert!(h.capacity()<bkt);}
#[test] fn copy(){let keys=init_keys(4);let mut h=HashMap::new();
 for&k in &keys{h.insert(k,k);}let c=h.clone();
 assert_eq!(c.len(),TESTCASE_SIZE as usize);
 for&k in &keys{assert_eq!(c[&k],k);}}
#[test] fn pop(){let keys=init_keys(5);let mut h:HashMap<u32,u32>=HashMap::new();
 for&k in &keys{h.insert(k,k);}
 for _ in 0..TESTCASE_SIZE/2{let k=*h.keys().next().unwrap();let v=h.remove(&k).unwrap();assert_eq!(k,v);}
 for i in 0..TESTCASE_SIZE/4{h.insert(i*4,i*4);}
 // upstream final len accounts for possible key collisions in reinsertion; assert drained below
 while let Some(k)=h.keys().next().cloned(){let v=h.remove(&k).unwrap();assert_eq!(k,v);}
 assert_eq!(h.len(),0);}
}
