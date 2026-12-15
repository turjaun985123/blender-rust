//! Rust conversion of upstream Blender file `intern/cycles/util/tbb.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/tbb.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 67;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: oneTBB itself; parallel algorithms modelled with std threads";

#[derive(Clone,Copy,Debug)] pub struct BlockedRange{pub begin:usize,pub end:usize,pub grain:usize}
impl BlockedRange{pub fn new(begin:usize,end:usize)->Self{Self{begin,end,grain:1}}
 pub fn size(&self)->usize{self.end.saturating_sub(self.begin)}
 pub fn is_empty(&self)->bool{self.begin>=self.end}}
#[derive(Clone,Copy,Debug)] pub struct BlockedRange2d{pub rows:BlockedRange,pub cols:BlockedRange}
#[derive(Clone,Copy,Debug)] pub struct BlockedRange3d{pub pages:BlockedRange,pub rows:BlockedRange,pub cols:BlockedRange}
pub fn parallel_for<F:Fn(usize)+Sync>(range:BlockedRange,f:F){
 let n=std::thread::available_parallelism().map(|v|v.get()).unwrap_or(1).max(1);
 let total=range.size(); if total==0{return;}
 let chunk=(total/n).max(range.grain).max(1);
 std::thread::scope(|scope|{
  let mut start=range.begin;
  while start<range.end{let end=(start+chunk).min(range.end);let f=&f;
   scope.spawn(move||{for i in start..end{f(i);}});start=end;}});}
pub fn parallel_for_each<T:Sync,F:Fn(&T)+Sync>(items:&[T],f:F){
 parallel_for(BlockedRange::new(0,items.len()),|i|f(&items[i]));}
pub fn parallel_reduce<T:Send+Default,F:Fn(usize)->T+Sync,R:Fn(T,T)->T>
 (range:BlockedRange,identity:impl Fn()->T,body:F,reduce:R)->T{
 let mut acc=identity();
 for i in range.begin..range.end{acc=reduce(acc,body(i));} acc}
pub fn thread_capture_fp_settings(){}
pub fn parallel_for_cancel(){}
pub fn isolate_task<F:FnOnce()>(f:F){f();}
#[cfg(test)] mod tests{use super::*;use std::sync::atomic::{AtomicUsize,Ordering};
 #[test] fn t(){let c=AtomicUsize::new(0);
  parallel_for(BlockedRange::new(0,100),|_|{c.fetch_add(1,Ordering::Relaxed);});
  assert_eq!(c.load(Ordering::Relaxed),100);}}
