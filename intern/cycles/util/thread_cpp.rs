//! Rust conversion of upstream Blender file `intern/cycles/util/thread.cpp`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/thread.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 64;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::{Mutex,Condvar};
pub type ThreadMutex=Mutex<()>;
pub type ThreadConditionVariable=Condvar;
/// Owning thread handle; joins on drop if not joined explicitly.
pub struct Thread{handle:Option<std::thread::JoinHandle<()>>,joined:bool}
impl Thread{
 pub fn new<F:FnOnce()+Send+'static>(run_cb:F)->Self{
  Self{handle:Some(std::thread::spawn(run_cb)),joined:false}}
 pub fn join(&mut self)->bool{
  if self.joined{return true;}
  match self.handle.take(){Some(h)=>{self.joined=h.join().is_ok();self.joined}None=>false}}
 pub fn is_joined(&self)->bool{self.joined}}
impl Drop for Thread{fn drop(&mut self){let _=self.join();}}
/// Spin lock (TBB spin_mutex stand-in).
#[derive(Default)] pub struct ThreadSpinLock{locked:std::sync::atomic::AtomicBool}
impl ThreadSpinLock{
 pub fn new()->Self{Self::default()}
 pub fn lock(&self){use std::sync::atomic::Ordering;
  while self.locked.compare_exchange_weak(false,true,Ordering::Acquire,Ordering::Relaxed).is_err(){
   std::hint::spin_loop();}}
 pub fn unlock(&self){self.locked.store(false,std::sync::atomic::Ordering::Release);}
 pub fn try_lock(&self)->bool{self.locked.compare_exchange(false,true,
  std::sync::atomic::Ordering::Acquire,std::sync::atomic::Ordering::Relaxed).is_ok()}}
pub struct ThreadScopedSpinLock<'a>{lock:&'a ThreadSpinLock}
impl<'a> ThreadScopedSpinLock<'a>{pub fn new(lock:&'a ThreadSpinLock)->Self{lock.lock();Self{lock}}}
impl Drop for ThreadScopedSpinLock<'_>{fn drop(&mut self){self.lock.unlock();}}
#[cfg(test)] mod tests{use super::*;use std::sync::Arc;
 #[test] fn t(){let v=Arc::new(Mutex::new(0));let v2=v.clone();
  let mut t=Thread::new(move||{*v2.lock().unwrap()=7;});assert!(t.join());
  assert_eq!(*v.lock().unwrap(),7);
  let spin=ThreadSpinLock::new();{let _g=ThreadScopedSpinLock::new(&spin);}assert!(spin.try_lock());}}
