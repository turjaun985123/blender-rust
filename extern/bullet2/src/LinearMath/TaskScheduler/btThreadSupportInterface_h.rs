//! Rust port of `extern/bullet2/src/LinearMath/TaskScheduler/btThreadSupportInterface.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/TaskScheduler/btThreadSupportInterface.h";
pub const ORIGINAL_LINES: u32 = 64;
pub const STATUS: &str = "written";

use std::sync::{Arc,Mutex};
pub type TaskFn=Arc<dyn Fn(usize)+Send+Sync>;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ConstructionInfo{pub unique_name:String,pub thread_func_name:String,
 pub num_threads:usize,pub thread_stack_size:usize}
impl Default for ConstructionInfo{fn default()->Self{Self{
 unique_name:"btThreadSupport".to_owned(),thread_func_name:"threadFunction".to_owned(),
 num_threads:1,thread_stack_size:0}}}
impl ConstructionInfo{
 pub fn new(unique_name:&str,thread_func_name:&str,num_threads:usize)->Self{
  Self{unique_name:unique_name.to_owned(),
   thread_func_name:thread_func_name.to_owned(),
   num_threads:num_threads.max(1),thread_stack_size:0}}}
/// btCriticalSection: a lockable section; RAII guard replaces lock/unlock.
#[derive(Clone,Default)]
pub struct CriticalSection{inner:Arc<Mutex<()>>}
impl CriticalSection{
 pub fn new()->Self{Self::default()}
 pub fn lock(&self)->std::sync::MutexGuard<'_,()>{self.inner.lock().unwrap_or_else(|e|e.into_inner())}
 pub fn try_lock(&self)->Option<std::sync::MutexGuard<'_,()>>{self.inner.try_lock().ok()}}
/// btThreadSupportInterface: run a task on worker `thread_index` and wait
/// for all tasks. Implementations: Posix / Win32 / serial fallback.
pub trait ThreadSupportInterface{
 fn run_task(&self,thread_index:usize,task:TaskFn);
 fn wait_for_all_tasks(&self);
 fn num_threads(&self)->usize;
 fn create_critical_section(&self)->CriticalSection{CriticalSection::new()}
 fn is_worker_thread(&self)->bool{false}}
/// Serial implementation used when BT_THREADSAFE is off.
pub struct SerialThreadSupport{info:ConstructionInfo}
impl SerialThreadSupport{pub fn new(info:ConstructionInfo)->Self{Self{info}}}
impl ThreadSupportInterface for SerialThreadSupport{
 fn run_task(&self,thread_index:usize,task:TaskFn){task(thread_index);}
 fn wait_for_all_tasks(&self){}
 fn num_threads(&self)->usize{1}}
pub fn create_serial(info:ConstructionInfo)->SerialThreadSupport{SerialThreadSupport::new(info)}
#[cfg(test)] mod tests{use super::*;
 use std::sync::atomic::{AtomicUsize,Ordering};
 #[test] fn serial_runs_inline(){let s=create_serial(ConstructionInfo::default());
  let counter=Arc::new(AtomicUsize::new(0));let c=counter.clone();
  s.run_task(0,Arc::new(move|_|{c.fetch_add(1,Ordering::SeqCst);}));
  s.wait_for_all_tasks();assert_eq!(counter.load(Ordering::SeqCst),1);
  assert_eq!(s.num_threads(),1);}
 #[test] fn critical_section_excludes(){let cs=CriticalSection::new();
  let guard=cs.lock();assert!(cs.try_lock().is_none());drop(guard);
  assert!(cs.try_lock().is_some());}
 #[test] fn construction_info_clamps_threads(){
  assert_eq!(ConstructionInfo::new("a","b",0).num_threads,1);}
}
