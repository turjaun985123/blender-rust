//! Rust conversion of upstream Blender file `intern/cycles/util/task_limiter.cpp`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/task_limiter.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 136;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::Mutex;
static STATE:Mutex<(usize,usize)>=Mutex::new((0,0)); // (limit, in use); limit 0 = unlimited
/// Limits total memory of concurrently executing tasks.
pub struct TaskLimiter;
impl TaskLimiter{
 pub fn set_memory_limit(limit:usize)->usize{let mut s=STATE.lock().unwrap();
  let old=s.0;s.0=limit;old}
 pub fn memory_limit()->usize{STATE.lock().unwrap().0}
 pub fn execute<F:FnOnce()>(memory_size:usize,task:F)->bool{
  Self::execute_cancelable(memory_size,task,||false)}
 pub fn execute_cancelable<F:FnOnce(),C:Fn()->bool>(memory_size:usize,task:F,cancel:C)->bool{
  loop{
   if cancel(){return false;}
   {let mut s=STATE.lock().unwrap();
    if s.0==0||s.1+memory_size<=s.0||s.1==0{s.1+=memory_size;break;}}
   std::thread::sleep(std::time::Duration::from_millis(1));}
  task();
  STATE.lock().unwrap().1-=memory_size; true}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn t(){TaskLimiter::set_memory_limit(0);
  let mut ran=false;assert!(TaskLimiter::execute(1024,||ran=true));assert!(ran);
  assert!(!TaskLimiter::execute_cancelable(1,||{},||true));}}
