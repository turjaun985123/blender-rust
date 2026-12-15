//! Rust port of `extern/audaspace/include/util/ThreadPool.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/util/ThreadPool.h";
pub const ORIGINAL_LINES: u32 = 119;
pub const STATUS: &str = "written";

use std::sync::{Arc,Condvar,Mutex};
use std::collections::VecDeque;
type Job=Box<dyn FnOnce()+Send+'static>;
/// Fixed-size worker pool with a shared job queue (enqueue returns a
/// completion flag handle in this model instead of std::future).
#[derive(Clone)] pub struct ThreadPool{queue:Arc<(Mutex<Queue>,Condvar)>,workers:usize}
#[derive(Default)] struct Queue{jobs:VecDeque<Job>,stop:bool,completed:usize}
pub struct TaskHandle{done:Arc<(Mutex<bool>,Condvar)>}
impl TaskHandle{pub fn wait(&self){let (l,c)=&*self.done;let mut d=l.lock().unwrap();
  while !*d{d=c.wait(d).unwrap();}} pub fn is_done(&self)->bool{*self.done.0.lock().unwrap()}}
impl ThreadPool{pub fn new(workers:usize)->Self{let workers=workers.max(1);
  let queue=Arc::new((Mutex::new(Queue::default()),Condvar::new()));
  for _ in 0..workers{let q=queue.clone();std::thread::spawn(move||Self::thread_function(q));}
  Self{queue,workers}}
 pub fn worker_count(&self)->usize{self.workers}
 fn thread_function(queue:Arc<(Mutex<Queue>,Condvar)>){loop{let job={let (l,c)=&*queue;
   let mut q=l.lock().unwrap();loop{if let Some(j)=q.jobs.pop_front(){break Some(j);}
    if q.stop{break None;}q=c.wait(q).unwrap();}};
  match job{Some(j)=>{j();let (l,_)=&*queue;l.lock().unwrap().completed+=1;}None=>return;}}}
 pub fn enqueue<F:FnOnce()+Send+'static>(&self,f:F)->TaskHandle{
  let done=Arc::new((Mutex::new(false),Condvar::new()));let d=done.clone();
  let job:Job=Box::new(move||{f();let (l,c)=&*d;*l.lock().unwrap()=true;c.notify_all();});
  let (l,c)=&*self.queue;l.lock().unwrap().jobs.push_back(job);c.notify_one();TaskHandle{done}}
 pub fn pending(&self)->usize{self.queue.0.lock().unwrap().jobs.len()}
 pub fn completed(&self)->usize{self.queue.0.lock().unwrap().completed}
 pub fn shutdown(&self){let (l,c)=&*self.queue;l.lock().unwrap().stop=true;c.notify_all();}}
impl Drop for ThreadPool{fn drop(&mut self){self.shutdown();}}
#[cfg(test)] mod tests{use super::*;#[test] fn pool(){let p=ThreadPool::new(2);
 let h=p.enqueue(||{});h.wait();assert!(h.is_done());}}
