//! Rust port of `extern/audaspace/include/util/Barrier.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/util/Barrier.h";
pub const ORIGINAL_LINES: u32 = 78;
pub const STATUS: &str = "written";

use std::sync::{Arc,Condvar,Mutex};
/// Reusable rendezvous barrier for a fixed number of threads.
#[derive(Clone,Debug)] pub struct Barrier{inner:Arc<(Mutex<State>,Condvar)>,count:usize}
#[derive(Debug)] struct State{arrived:usize,generation:u64}
impl Barrier{pub fn new(count:usize)->Self{Self{inner:Arc::new((Mutex::new(State{arrived:0,generation:0}),Condvar::new())),count:count.max(1)}}
 pub fn count(&self)->usize{self.count}
 /// Block until all parties arrive; returns true for exactly one leader.
 pub fn wait(&self)->bool{if self.count==1{return true;}
  let (lock,cvar)=&*self.inner;let mut s=lock.lock().unwrap();let gen=s.generation;s.arrived+=1;
  if s.arrived>=self.count{s.arrived=0;s.generation+=1;cvar.notify_all();true}
  else{while s.generation==gen{s=cvar.wait(s).unwrap();}false}}
 pub fn generation(&self)->u64{self.inner.0.lock().unwrap().generation}}
#[cfg(test)] mod tests{use super::*;#[test] fn rendezvous(){let b=Barrier::new(2);let b2=b.clone();
 let h=std::thread::spawn(move||b2.wait());let leader=b.wait();let other=h.join().unwrap();
 assert!(leader^other);assert_eq!(b.generation(),1);assert!(Barrier::new(1).wait());}}
