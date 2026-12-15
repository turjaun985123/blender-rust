//! Rust mirror of `source/blender/gpu/intern/gpu_worker.cc`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_worker.cc";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written";

use std::collections::VecDeque;
use std::sync::{
    Arc,Condvar,Mutex};
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum ContextType{
    PerThread,Shared}
#[derive(Clone,Copy,PartialEq,Eq,Debug,PartialOrd,Ord)] pub enum Priority{
    Low=0,Normal=1,High=2}
pub type WorkId=u64;
struct Queue{
    items:VecDeque<(WorkId,Priority,u64)>,next:WorkId,closed:bool}
pub struct GpuWorker{
    queue:Arc<(Mutex<Queue>,Condvar)>,threads:Vec<std::thread::JoinHandle<()>>,context_type:ContextType}
impl GpuWorker{
    pub fn new<F>(threads_count:u32,context_type:ContextType,callback:F)->Self
    where F:Fn(u64)+Send+Sync+'static{
        let queue=Arc::new((Mutex::new(Queue{
            items:VecDeque::new(),next:1,closed:false}),Condvar::new()));
        let callback=Arc::new(callback);
        let mut threads=vec![];
        for _ in 0..threads_count.max(1){
            let q=queue.clone();
            let cb=callback.clone();
            threads.push(std::thread::spawn(move||{
                // PerThread secondary context activation is recorded by the caller in this mirror.
                loop{
                    let work={
                        let(lock,cvar)=&*q;
                        let mut g=lock.lock().unwrap();
                        loop{
                            if let Some((_,_,w))=g.items.pop_front(){
                                break Some(w);
                            }
                            if g.closed{
                                break None;
                            }
                            g=cvar.wait(g).unwrap();
                        }
                    };
                    match work{
                        Some(w)=>cb(w),None=>break}
                }
            }));
        }
        Self{
            queue,threads,context_type}
    }
    pub fn push_work(&self,work:u64,priority:Priority)->WorkId{
        let(lock,cvar)=&*self.queue;
        let mut g=lock.lock().unwrap();
        let id=g.next;
        g.next+=1;
        // Higher priority ahead of lower, FIFO within a priority.
        let pos=g.items.iter().position(|&(_,p,_)|p<priority).unwrap_or(g.items.len());
        g.items.insert(pos,(id,priority,work));
        cvar.notify_one();
        id}
    pub fn cancel_work(&self,id:WorkId)->bool{
        let(lock,_)=&*self.queue;
        let mut g=lock.lock().unwrap();
        if let Some(pos)=g.items.iter().position(|&(i,_,_)|i==id){
            g.items.remove(pos);
            true}
        else{
            false}
    }
    pub fn is_empty(&self)->bool{
        self.queue.0.lock().unwrap().items.is_empty()}
    pub fn context_type(&self)->ContextType{
        self.context_type}
    pub fn shutdown(mut self){
        self.close_and_join();
    }
    fn close_and_join(&mut self){
        let(lock,cvar)=&*self.queue;
        {
            let mut g=lock.lock().unwrap();
            g.closed=true;
        }
        cvar.notify_all();
        for t in self.threads.drain(..){
            let _=t.join();
        }
    }
}
impl Drop for GpuWorker{
    fn drop(&mut self){
        if !self.threads.is_empty(){
            self.close_and_join();
        }
    }
}
#[cfg(test)] mod tests{
    use super::*;
    use std::sync::atomic::{
        AtomicUsize,Ordering};
    #[test]fn runs_work(){
        let n=Arc::new(AtomicUsize::new(0));
        let c=n.clone();
        let w=GpuWorker::new(2,ContextType::Shared,move|_|{
            c.fetch_add(1,Ordering::SeqCst);
        });
        w.push_work(1,Priority::Normal);
        w.shutdown();
        assert_eq!(n.load(Ordering::SeqCst),1);
    }
}
