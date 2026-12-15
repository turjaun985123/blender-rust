//! Rust conversion of upstream Blender file `intern/cycles/util/stats.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/stats.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 35;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::atomic::{AtomicUsize,Ordering};
/// Atomic memory-use accounting with peak tracking.
#[derive(Debug,Default)] pub struct Stats{pub mem_used:AtomicUsize,pub mem_peak:AtomicUsize}
impl Stats{
 pub fn new()->Self{Self::default()}
 pub fn mem_alloc(&self,size:usize){
  let used=self.mem_used.fetch_add(size,Ordering::Relaxed)+size;
  let mut peak=self.mem_peak.load(Ordering::Relaxed);
  while peak<used{
   match self.mem_peak.compare_exchange_weak(peak,used,Ordering::Relaxed,Ordering::Relaxed){
    Ok(_)=>break,Err(p)=>peak=p}}}
 pub fn mem_free(&self,size:usize){
  debug_assert!(self.mem_used.load(Ordering::Relaxed)>=size);
  self.mem_used.fetch_sub(size,Ordering::Relaxed);}
 pub fn used(&self)->usize{self.mem_used.load(Ordering::Relaxed)}
 pub fn peak(&self)->usize{self.mem_peak.load(Ordering::Relaxed)}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let s=Stats::new();
 s.mem_alloc(100);s.mem_alloc(50);s.mem_free(80);
 assert_eq!(s.used(),70);assert_eq!(s.peak(),150);}}
