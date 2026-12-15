//! Rust port of `extern/audaspace/include/util/ILockable.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/include/util/ILockable.h";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";

use std::sync::{Mutex,MutexGuard};
/// Interface for objects with explicit lock/unlock (recursive in C++).
pub trait ILockable{fn lock(&self);fn unlock(&self);fn is_locked(&self)->bool{false}}
/// RAII guard mirroring manual lock/unlock pairing.
pub struct LockGuard<'a,T:ILockable>(pub &'a T);
impl<T:ILockable> Drop for LockGuard<'_,T>{fn drop(&mut self){self.0.unlock();}}
pub fn scoped_lock<T:ILockable>(obj:&T)->LockGuard<'_,T>{obj.lock();LockGuard(obj)}
/// Simple lockable counter used by sequence objects in this model.
#[derive(Debug,Default)] pub struct LockableState{depth:Mutex<usize>}
impl ILockable for LockableState{
 fn lock(&self){*self.depth.lock().unwrap()+=1;}
 fn unlock(&self){let mut d=self.depth.lock().unwrap();*d=d.saturating_sub(1);}
 fn is_locked(&self)->bool{*self.depth.lock().unwrap()>0}}
impl LockableState{pub fn depth(&self)->usize{*self.depth.lock().unwrap()}
 pub fn guard(&self)->MutexGuard<'_,usize>{self.depth.lock().unwrap()}}
#[cfg(test)] mod tests{use super::*;#[test] fn lock(){let s=LockableState::default();
 {let _g=scoped_lock(&s);assert!(s.is_locked());}assert!(!s.is_locked());}}
