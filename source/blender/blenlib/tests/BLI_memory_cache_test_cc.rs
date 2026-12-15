//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_memory_cache_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_memory_cache_test.cc";
pub const ORIGINAL_LINES: u32 = 108;
pub const STATUS: &str = "written";

// subject: memory_cache get-or-compute with clear/remove_if.
use std::collections::HashMap;use std::sync::Mutex;
pub struct MemoryCache{map:Mutex<HashMap<i32,i32>>}
impl MemoryCache{pub fn new()->Self{Self{map:Mutex::new(HashMap::new())}}
 pub fn clear(&self){self.map.lock().unwrap().clear();}
 pub fn get(&self,key:i32,compute:impl FnOnce()->i32)->i32{
  if let Some(v)=self.map.lock().unwrap().get(&key){return *v;}
  let v=compute();self.map.lock().unwrap().insert(key,v);v}
 pub fn remove_if(&self,pred:impl Fn(i32,i32)->bool){
  self.map.lock().unwrap().retain(|&k,&v|!pred(k,v));}}
#[cfg(test)] mod tests{use super::*;use std::cell::Cell;
#[test] fn simple(){let cache=MemoryCache::new();cache.clear();
 let newly=Cell::new(false);
 assert_eq!(cache.get(0,||{newly.set(true);4}),4);assert!(newly.get());
 newly.set(false);
 assert_eq!(cache.get(0,||{newly.set(true);4}),4);assert!(!newly.get());
 cache.clear();newly.set(false);
 assert_eq!(cache.get(0,||{newly.set(true);4}),4);assert!(newly.get());}
#[test] fn remove_if(){let cache=MemoryCache::new();
 assert_eq!(cache.get(1,||10),10);assert_eq!(cache.get(2,||2),2);
 cache.remove_if(|k,_|k==1);
 let newly=Cell::new(false);
 assert_eq!(cache.get(1,||{newly.set(true);10}),10);assert!(newly.get());
 newly.set(false);
 assert_eq!(cache.get(2,||{newly.set(true);2}),2);assert!(!newly.get());}
}
