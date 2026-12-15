//! Rust port of `extern/bullet2/src/LinearMath/TaskScheduler/btTaskScheduler.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/TaskScheduler/btTaskScheduler.cpp";
pub const ORIGINAL_LINES: u32 = 792;
pub const STATUS: &str = "written-partial: spin-wait worker directives, job-stealing queues and btThreads integration omitted; parallel-for/parallel-sum scheduling over std threads, grain splitting, num-threads control and serial fallback implemented";

use std::sync::atomic::{AtomicUsize,Ordering};
use std::sync::Arc;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorkerStatus{Uninitialized,Sleeping,Working,Terminating}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Directive{None,Work,Terminate}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ParallelForParams{pub begin:usize,pub end:usize,pub grain_size:usize}
impl ParallelForParams{
 pub fn chunks(&self,num_threads:usize)->Vec<(usize,usize)>{
  let total=self.end.saturating_sub(self.begin);
  if total==0{return Vec::new();}
  let grain=self.grain_size.max(1);
  let wanted=(total+grain-1)/grain;
  let parts=wanted.min(num_threads.max(1)).max(1);
  let per=(total+parts-1)/parts;
  let mut out=Vec::new();let mut at=self.begin;
  while at<self.end{let next=(at+per).min(self.end);out.push((at,next));at=next;}
  out}}
pub struct TaskScheduler{num_threads:usize,pub name:String}
impl Default for TaskScheduler{fn default()->Self{Self::new()}}
impl TaskScheduler{
 pub fn new()->Self{Self{num_threads:hardware_threads(),name:"btTaskSchedulerDefault".to_owned()}}
 pub fn with_threads(n:usize)->Self{Self{num_threads:n.max(1),name:"btTaskSchedulerDefault".to_owned()}}
 pub fn num_threads(&self)->usize{self.num_threads}
 pub fn set_num_threads(&mut self,n:usize){self.num_threads=n.max(1);}
 pub fn max_num_threads(&self)->usize{hardware_threads()}
 /// btParallelFor: run `body(begin,end)` over chunks on worker threads;
 /// grain_size 0 means one chunk per thread. Serial when 1 thread.
 pub fn parallel_for<F>(&self,begin:usize,end:usize,grain_size:usize,body:F)
 where F:Fn(usize,usize)+Send+Sync{
  let params=ParallelForParams{begin,end,grain_size};
  let chunks=params.chunks(self.num_threads);
  if chunks.len()<=1{for (b,e) in chunks{body(b,e);}return;}
  let body=&body;
  std::thread::scope(|scope|{
   for (b,e) in chunks{scope.spawn(move||body(b,e));}});}
 /// Index-at-a-time parallel for with atomic work stealing of single
 /// indices (the job-queue behaviour reduced to a shared counter).
 pub fn parallel_for_each<F>(&self,begin:usize,end:usize,body:F)
 where F:Fn(usize)+Send+Sync{
  if end<=begin{return;}
  if self.num_threads<=1{for i in begin..end{body(i);}return;}
  let next=Arc::new(AtomicUsize::new(begin));let body=&body;
  std::thread::scope(|scope|{
   for _ in 0..self.num_threads{
    let next=next.clone();
    scope.spawn(move||loop{
     let i=next.fetch_add(1,Ordering::Relaxed);
     if i>=end{break;}body(i);});}});}
 /// btParallelSum: map each index to f64, sum per chunk, combine.
 pub fn parallel_sum<F>(&self,begin:usize,end:usize,grain_size:usize,body:F)->f64
 where F:Fn(usize)->f64+Send+Sync{
  let params=ParallelForParams{begin,end,grain_size};
  let chunks=params.chunks(self.num_threads);
  if chunks.len()<=1{return (begin..end).map(|i|body(i)).sum();}
  let body=&body;
  std::thread::scope(|scope|{
   let handles:Vec<_>=chunks.into_iter().map(|(b,e)|
    scope.spawn(move||(b..e).map(|i|body(i)).sum::<f64>())).collect();
   handles.into_iter().map(|h|h.join().unwrap_or(0.0)).sum()})}
 pub fn wait_jobs(&self){} // scoped threads already joined on return
}
pub fn hardware_threads()->usize{
 std::thread::available_parallelism().map(|n|n.get()).unwrap_or(1)}
pub fn create_default_task_scheduler()->TaskScheduler{TaskScheduler::new()}
pub fn create_serial_task_scheduler()->TaskScheduler{TaskScheduler::with_threads(1)}
#[cfg(test)] mod tests{use super::*;
 use std::sync::Mutex;
 #[test] fn parallel_for_covers_range(){let s=TaskScheduler::with_threads(4);
  let seen=Arc::new(Mutex::new(Vec::new()));let seen2=seen.clone();
  s.parallel_for(0,100,10,move|b,e|{let mut v=seen2.lock().unwrap();
   for i in b..e{v.push(i);}});
  let mut v=seen.lock().unwrap().clone();v.sort_unstable();
  assert_eq!(v,(0..100).collect::<Vec<_>>());}
 #[test] fn parallel_sum(){let s=TaskScheduler::with_threads(4);
  assert_eq!(s.parallel_sum(0,101,10,|i|i as f64),5050.0);
  let serial=create_serial_task_scheduler();
  assert_eq!(serial.parallel_sum(0,101,0,|i|i as f64),5050.0);}
 #[test] fn chunks_respect_grain(){let p=ParallelForParams{begin:0,end:10,grain_size:3};
  assert_eq!(p.chunks(8).len(),4);assert_eq!(p.chunks(2).len(),2);
  assert!(ParallelForParams{begin:5,end:5,grain_size:1}.chunks(4).is_empty());}
 #[test] fn for_each_steals(){let s=TaskScheduler::with_threads(3);
  let counter=Arc::new(AtomicUsize::new(0));let c=counter.clone();
  s.parallel_for_each(0,50,move|_|{c.fetch_add(1,Ordering::SeqCst);});
  assert_eq!(counter.load(Ordering::SeqCst),50);}
}
