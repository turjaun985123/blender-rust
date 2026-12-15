//! Rust port of `extern/bullet2/src/LinearMath/TaskScheduler/btThreadSupportWin32.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/TaskScheduler/btThreadSupportWin32.cpp";
pub const ORIGINAL_LINES: u32 = 452;
pub const STATUS: &str = "written-partial: Win32 HANDLE/event calls, processor-group affinity masks (getProcessorTeamMask/Index) and SetThreadIdealProcessor omitted, std::thread/mpsc used; start/stop threads, run_task, wait_for_all_tasks, critical section and bit-count helper implemented";

use std::sync::{mpsc,Arc,Mutex};
use std::thread::JoinHandle;
pub type TaskFn=Arc<dyn Fn(usize)+Send+Sync>;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ConstructionInfo{pub unique_name:String,pub num_threads:usize}
impl ConstructionInfo{pub fn new(name:&str,num_threads:usize)->Self{
 Self{unique_name:name.to_owned(),num_threads:num_threads.max(1)}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ThreadStatus{Uninitialized,Initialized,Running,Waiting,Stopped}
pub fn num_hardware_threads()->usize{
 std::thread::available_parallelism().map(|n|n.get()).unwrap_or(1)}
struct Worker{status:Arc<Mutex<ThreadStatus>>,sender:Option<mpsc::Sender<TaskFn>>,
 handle:Option<JoinHandle<()>>}
/// Win32 thread support: one worker thread per slot, tasks dispatched
/// by index, wait_for_all_tasks joins via completion channel.
pub struct ThreadSupport{workers:Vec<Worker>,done_rx:Mutex<mpsc::Receiver<usize>>,
 pending:Mutex<usize>}
impl ThreadSupport{
 pub fn new(info:ConstructionInfo)->Self{Self::start_threads(info.num_threads)}
 pub fn start_threads(num_threads:usize)->Self{
  let (done_tx,done_rx)=mpsc::channel::<usize>();
  let mut workers=Vec::new();
  for index in 0..num_threads.max(1){
   let (tx,rx)=mpsc::channel::<TaskFn>();
   let status=Arc::new(Mutex::new(ThreadStatus::Initialized));
   let st=status.clone();let done=done_tx.clone();
   let handle=std::thread::Builder::new()
    .name(format!("btWorker{index}"))
    .spawn(move||{
     *st.lock().unwrap_or_else(|e|e.into_inner())=ThreadStatus::Waiting;
     while let Ok(task)=rx.recv(){
      *st.lock().unwrap_or_else(|e|e.into_inner())=ThreadStatus::Running;
      task(index);
      *st.lock().unwrap_or_else(|e|e.into_inner())=ThreadStatus::Waiting;
      let _=done.send(index);}
     *st.lock().unwrap_or_else(|e|e.into_inner())=ThreadStatus::Stopped;})
    .expect("spawn worker thread");
   workers.push(Worker{status,sender:Some(tx),handle:Some(handle)});}
  Self{workers,done_rx:Mutex::new(done_rx),pending:Mutex::new(0)}}
 pub fn num_threads(&self)->usize{self.workers.len()}
 pub fn status(&self,index:usize)->ThreadStatus{
  self.workers.get(index).map(|w|*w.status.lock().unwrap_or_else(|e|e.into_inner()))
   .unwrap_or(ThreadStatus::Uninitialized)}
 pub fn run_task(&self,thread_index:usize,task:TaskFn){
  let idx=thread_index%self.workers.len().max(1);
  *self.pending.lock().unwrap_or_else(|e|e.into_inner())+=1;
  if let Some(tx)=&self.workers[idx].sender{
   if tx.send(task).is_err(){
    *self.pending.lock().unwrap_or_else(|e|e.into_inner())-=1;}}}
 pub fn wait_for_all_tasks(&self){
  let mut pending=self.pending.lock().unwrap_or_else(|e|e.into_inner());
  let rx=self.done_rx.lock().unwrap_or_else(|e|e.into_inner());
  while *pending>0{if rx.recv().is_ok(){*pending-=1;}else{break;}}}
 pub fn stop_threads(&mut self){
  self.wait_for_all_tasks();
  for w in &mut self.workers{w.sender=None;}
  for w in &mut self.workers{
   if let Some(h)=w.handle.take(){let _=h.join();}}}}
impl Drop for ThreadSupport{fn drop(&mut self){self.stop_threads();}}
#[derive(Clone,Default)]
pub struct CriticalSection{inner:Arc<Mutex<()>>}
impl CriticalSection{
 pub fn new()->Self{Self::default()}
 pub fn lock(&self)->std::sync::MutexGuard<'_,()>{self.inner.lock().unwrap_or_else(|e|e.into_inner())}}
pub fn create_critical_section()->CriticalSection{CriticalSection::new()}
pub type BtThreadSupportWin32=ThreadSupport;
pub fn create(info:ConstructionInfo)->ThreadSupport{ThreadSupport::new(info)}
/// countSetBits equivalent for affinity masks.
pub fn count_set_bits(mut mask:u64)->u32{let mut n=0;while mask!=0{n+=1;mask&=mask-1;}n}
/// Processor-team helpers reduced to mask arithmetic (no OS call).
pub fn processor_team_mask(team_size:usize,team_index:usize)->u64{
 if team_size==0||team_size>=64{return u64::MAX;}
 ((1u64<<team_size)-1)<<(team_size*team_index)}
#[cfg(test)] mod tests{use super::*;
 use std::sync::atomic::{AtomicUsize,Ordering};
 #[test] fn dispatch_and_wait(){let ts=ThreadSupport::start_threads(2);
  assert_eq!(ts.num_threads(),2);
  let counter=Arc::new(AtomicUsize::new(0));
  for i in 0..8{let c=counter.clone();
   ts.run_task(i%2,Arc::new(move|_|{c.fetch_add(1,Ordering::SeqCst);}));}
  ts.wait_for_all_tasks();assert_eq!(counter.load(Ordering::SeqCst),8);}
 #[test] fn hardware_threads_positive(){assert!(num_hardware_threads()>=1);}
}
