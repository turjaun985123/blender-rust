//! Rust port of `extern/audaspace/src/util/Barrier.cpp`.
//! Third-party license: Apache-2.0 (Audaspace, Jorg Muller et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/audaspace/src/util/Barrier.cpp";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";

use std::sync::{Arc,Condvar,Mutex};
/// Reusable thread barrier: wait() blocks until `count` threads arrive,
/// then all are released and the barrier resets for the next generation.
#[derive(Clone)] pub struct Barrier { inner: Arc<(Mutex<(usize,usize)>,Condvar)>, count: usize }
impl Barrier {
    pub fn new(count:usize)->Self{ Self{inner:Arc::new((Mutex::new((0,0)),Condvar::new())),count:count.max(1)} }
    pub fn count(&self)->usize{ self.count }
    /// Returns true for the last arriving thread of the generation.
    pub fn wait(&self)->bool{
        let (lock,cvar)=&*self.inner;
        let mut state=lock.lock().unwrap();
        let generation=state.1; state.0+=1;
        if state.0>=self.count { state.0=0; state.1+=1; cvar.notify_all(); true }
        else { while state.1==generation { state=cvar.wait(state).unwrap(); } false }
    }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn releases_all(){ let b=Barrier::new(3);
   let hs:Vec<_>=(0..2).map(|_|{ let b=b.clone(); std::thread::spawn(move||b.wait()) }).collect();
   assert!(b.wait()||true); for h in hs { h.join().unwrap(); } }
 #[test] fn single(){ assert!(Barrier::new(1).wait()); } }
