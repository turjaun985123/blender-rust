//! Rust conversion of upstream Blender file `intern/cycles/util/semaphore.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/semaphore.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 44;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::{Condvar,Mutex};
/// Counting semaphore built on mutex + condvar.
pub struct ThreadCountingSemaphore{state:Mutex<usize>,cond:Condvar}
impl ThreadCountingSemaphore{
 pub fn new(count:usize)->Self{Self{state:Mutex::new(count),cond:Condvar::new()}}
 pub fn acquire(&self){let mut s=self.state.lock().unwrap();
  while *s==0{s=self.cond.wait(s).unwrap();} *s-=1;}
 pub fn try_acquire(&self)->bool{let mut s=self.state.lock().unwrap();
  if *s==0{false}else{*s-=1;true}}
 pub fn release(&self){let mut s=self.state.lock().unwrap();*s+=1;self.cond.notify_one();}
 pub fn available(&self)->usize{*self.state.lock().unwrap()}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let s=ThreadCountingSemaphore::new(1);
 assert!(s.try_acquire());assert!(!s.try_acquire());s.release();assert!(s.try_acquire());}}
