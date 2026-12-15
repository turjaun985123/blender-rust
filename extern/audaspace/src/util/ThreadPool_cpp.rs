//! Rust port of `extern/audaspace/src/util/ThreadPool.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/util/ThreadPool.cpp";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written";

use std::sync::mpsc::{channel,Sender};
use std::sync::{Arc,Mutex};
type Job = Box<dyn FnOnce()+Send+'static>;
/// Fixed-size thread pool: jobs submitted with enqueue run on workers;
/// dropping the pool closes the queue and joins all threads.
pub struct ThreadPool { sender: Option<Sender<Job>>, workers: Vec<std::thread::JoinHandle<()>> }
impl ThreadPool {
    pub fn new(num_threads:usize)->Self{
        let (tx,rx)=channel::<Job>(); let rx=Arc::new(Mutex::new(rx));
        let mut workers=Vec::new();
        for _ in 0..num_threads.max(1) {
            let rx=rx.clone();
            workers.push(std::thread::spawn(move|| loop {
                let job={ let guard=rx.lock().unwrap(); guard.recv() };
                match job { Ok(job)=>job(), Err(_)=>break }
            }));
        } Self{sender:Some(tx),workers}
    }
    pub fn get_num_of_threads(&self)->usize{ self.workers.len() }
    pub fn enqueue<F:FnOnce()+Send+'static>(&self,f:F){ if let Some(tx)=&self.sender { let _=tx.send(Box::new(f)); } }
}
impl Drop for ThreadPool {
    fn drop(&mut self){ self.sender.take();
        for w in self.workers.drain(..){ let _=w.join(); } }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn runs_jobs(){ let pool=ThreadPool::new(2); assert_eq!(pool.get_num_of_threads(),2);
   let (tx,rx)=std::sync::mpsc::channel();
   for i in 0..4 { let tx=tx.clone(); pool.enqueue(move||{ let _=tx.send(i); }); }
   drop(tx); let mut got:Vec<_>=rx.iter().collect(); got.sort(); assert_eq!(got,vec![0,1,2,3]); } }
