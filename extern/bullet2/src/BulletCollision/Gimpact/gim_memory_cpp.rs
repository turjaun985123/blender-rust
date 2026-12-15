//! GImpact allocation handler registry (safe Rust replacement for malloc hooks)
//! Third-party origin: Bullet Physics / GImpact, zlib license (Bullet); GImpact portions LGPL/zlib dual as in upstream header.
//! Original code re-expressed in idiomatic Rust; no verbatim C/C++.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/gim_memory.cpp";
pub const ORIGINAL_LINES: u32 = 132;
pub const STATUS: &str = "written";
pub type Scalar = f32;

use std::sync::atomic::{AtomicUsize,Ordering};
pub type GimAllocFunction=fn(usize)->Vec<u8>;
pub type GimReallocFunction=fn(Vec<u8>,usize)->Vec<u8>;
static ALLOC_COUNT:AtomicUsize=AtomicUsize::new(0);
static FREE_COUNT:AtomicUsize=AtomicUsize::new(0);
static BYTES_LIVE:AtomicUsize=AtomicUsize::new(0);
static BYTES_PEAK:AtomicUsize=AtomicUsize::new(0);
fn default_alloc(size:usize)->Vec<u8>{vec![0u8;size]}
fn default_realloc(mut v:Vec<u8>,new_size:usize)->Vec<u8>{v.resize(new_size,0);v}
/// Handler table mirroring gim_set_*_handler / gim_get_*_handler.
#[derive(Clone,Copy)]
pub struct GimHandlers{pub alloc:GimAllocFunction,pub alloca:GimAllocFunction,pub realloc:GimReallocFunction}
impl Default for GimHandlers{fn default()->Self{Self{alloc:default_alloc,alloca:default_alloc,realloc:default_realloc}}}
pub struct GimAllocator{handlers:GimHandlers}
impl GimAllocator{
 pub fn new()->Self{Self{handlers:GimHandlers::default()}}
 pub fn set_alloc_handler(&mut self,f:GimAllocFunction){self.handlers.alloc=f;}
 pub fn set_alloca_handler(&mut self,f:GimAllocFunction){self.handlers.alloca=f;}
 pub fn set_realloc_handler(&mut self,f:GimReallocFunction){self.handlers.realloc=f;}
 pub fn alloc_handler(&self)->GimAllocFunction{self.handlers.alloc}
 pub fn alloca_handler(&self)->GimAllocFunction{self.handlers.alloca}
 pub fn realloc_handler(&self)->GimReallocFunction{self.handlers.realloc}
 pub fn alloc(&self,size:usize)->Vec<u8>{let v=(self.handlers.alloc)(size);track_alloc(v.len());v}
 pub fn alloca(&self,size:usize)->Vec<u8>{let v=(self.handlers.alloca)(size);track_alloc(v.len());v}
 pub fn realloc(&self,v:Vec<u8>,new_size:usize)->Vec<u8>{let old=v.len();let v=(self.handlers.realloc)(v,new_size);
   if v.len()>=old{track_alloc(v.len()-old);}else{track_free(old-v.len());}v}
 pub fn free(&self,v:Vec<u8>){track_free(v.len());drop(v);}
}
impl Default for GimAllocator{fn default()->Self{Self::new()}}
fn track_alloc(n:usize){ALLOC_COUNT.fetch_add(1,Ordering::Relaxed);let live=BYTES_LIVE.fetch_add(n,Ordering::Relaxed)+n;BYTES_PEAK.fetch_max(live,Ordering::Relaxed);}
fn track_free(n:usize){FREE_COUNT.fetch_add(1,Ordering::Relaxed);BYTES_LIVE.fetch_sub(n.min(BYTES_LIVE.load(Ordering::Relaxed)),Ordering::Relaxed);}
#[derive(Clone,Copy,Debug,Default)] pub struct GimMemoryStats{pub allocs:usize,pub frees:usize,pub bytes_live:usize,pub bytes_peak:usize}
pub fn gim_memory_stats()->GimMemoryStats{GimMemoryStats{allocs:ALLOC_COUNT.load(Ordering::Relaxed),frees:FREE_COUNT.load(Ordering::Relaxed),bytes_live:BYTES_LIVE.load(Ordering::Relaxed),bytes_peak:BYTES_PEAK.load(Ordering::Relaxed)}}
pub fn gim_alloc(size:usize)->Vec<u8>{GimAllocator::new().alloc(size)}
pub fn gim_free(v:Vec<u8>){GimAllocator::new().free(v);}
#[cfg(test)] mod tests{use super::*;#[test]fn alloc_realloc_free(){let a=GimAllocator::new();let v=a.alloc(16);assert_eq!(v.len(),16);let v=a.realloc(v,4);assert_eq!(v.len(),4);a.free(v);}}
