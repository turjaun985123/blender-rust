//! Rust conversion of upstream Blender file `intern/cycles/util/task.cpp`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/task.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 241;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: TBB task_group/global_control backend; std threads used";

use std::sync::{Arc,Mutex};
use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};
use std::time::Instant;
pub type TaskRunFunction=Box<dyn FnOnce()+Send>;
thread_local!{static CANCELED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
/// Pool of tasks executed on spawned threads; wait_work joins them all.
pub struct TaskPool{
 handles:Vec<std::thread::JoinHandle<()>>,start:Instant,
 num_pushed:usize,cancel_flag:Arc<AtomicBool>,handled:Arc<AtomicUsize>}
#[derive(Clone,Debug,Default)] pub struct TaskPoolSummary{pub time_total:f64,pub num_tasks_handled:i32}
impl TaskPoolSummary{pub fn full_report(&self)->String{
 format!("{} tasks in {:.3}s",self.num_tasks_handled,self.time_total)}}
impl Default for TaskPool{fn default()->Self{Self::new()}}
impl TaskPool{
 pub fn new()->Self{Self{handles:Vec::new(),start:Instant::now(),num_pushed:0,
  cancel_flag:Arc::new(AtomicBool::new(false)),handled:Arc::new(AtomicUsize::new(0))}}
 pub fn push<F:FnOnce()+Send+'static>(&mut self,task:F){
  self.num_pushed+=1; let flag=self.cancel_flag.clone(); let handled=self.handled.clone();
  self.handles.push(std::thread::spawn(move||{
   CANCELED.with(|c|c.set(flag.load(Ordering::Relaxed)));
   task(); handled.fetch_add(1,Ordering::Relaxed);}));}
 pub fn wait_work(&mut self)->TaskPoolSummary{
  for h in self.handles.drain(..){let _=h.join();}
  TaskPoolSummary{time_total:self.start.elapsed().as_secs_f64(),
   num_tasks_handled:self.handled.load(Ordering::Relaxed) as i32}}
 pub fn cancel(&mut self){self.cancel_flag.store(true,Ordering::Relaxed);let _=self.wait_work();}
 pub fn canceled()->bool{CANCELED.with(|c|c.get())}
 pub fn num_tasks_pushed(&self)->usize{self.num_pushed}}
static SCHEDULER:Mutex<(i32,i32)>=Mutex::new((0,0)); // (users, active threads)
pub struct TaskScheduler;
impl TaskScheduler{
 pub fn init(num_threads:i32){let mut s=SCHEDULER.lock().unwrap();s.0+=1;
  if s.1==0{s.1=if num_threads>0{num_threads}else{Self::max_concurrency()};}}
 pub fn exit(){let mut s=SCHEDULER.lock().unwrap();s.0=(s.0-1).max(0);if s.0==0{s.1=0;}}
 pub fn free_memory(){}
 pub fn max_concurrency()->i32{std::thread::available_parallelism().map(|n|n.get() as i32).unwrap_or(1)}
 pub fn active_num_threads()->i32{SCHEDULER.lock().unwrap().1}}
/// Single dedicated worker thread executing pushed tasks in order.
pub struct DedicatedTaskPool{
 sender:Option<std::sync::mpsc::Sender<TaskRunFunction>>,
 handle:Option<std::thread::JoinHandle<()>>}
impl Default for DedicatedTaskPool{fn default()->Self{Self::new()}}
impl DedicatedTaskPool{
 pub fn new()->Self{
  let (tx,rx)=std::sync::mpsc::channel::<TaskRunFunction>();
  let handle=std::thread::spawn(move||{while let Ok(task)=rx.recv(){task();}});
  Self{sender:Some(tx),handle:Some(handle)}}
 pub fn push<F:FnOnce()+Send+'static>(&self,task:F){
  if let Some(tx)=&self.sender{let _=tx.send(Box::new(task));}}
 pub fn wait_work(&mut self){self.sender=None;
  if let Some(h)=self.handle.take(){let _=h.join();}}}
impl Drop for DedicatedTaskPool{fn drop(&mut self){self.wait_work();}}
#[cfg(test)] mod tests{use super::*;use std::sync::atomic::AtomicI32;
 #[test] fn t(){let counter=Arc::new(AtomicI32::new(0));let mut pool=TaskPool::new();
  for _ in 0..4{let c=counter.clone();pool.push(move||{c.fetch_add(1,Ordering::Relaxed);});}
  let s=pool.wait_work();assert_eq!(s.num_tasks_handled,4);
  assert_eq!(counter.load(Ordering::Relaxed),4);}}
