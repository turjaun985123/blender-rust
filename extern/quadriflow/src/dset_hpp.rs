//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/dset.hpp";
pub const ORIGINAL_LINES: u32 = 163;
pub const STATUS: &str = "written";

use std::sync::atomic::{AtomicU64,Ordering};
/// Lock-free disjoint sets; entry = rank<<32 | parent, bit63 = lock.
pub struct DisjointSets{data:Vec<AtomicU64>}
impl DisjointSets{pub fn new(n:u32)->Self{Self{data:(0..n as u64).map(AtomicU64::new).collect()}}
 pub fn size(&self)->u32{self.data.len() as u32}
 pub fn rank(&self,id:u32)->u32{((self.data[id as usize].load(Ordering::SeqCst)>>32)&0x7fff_ffff)as u32}
 pub fn parent(&self,id:u32)->u32{self.data[id as usize].load(Ordering::SeqCst) as u32}
 pub fn find(&self,id:u32)->u32{let mut x=id;loop{let p=self.parent(x);if p==x{return x}x=p}}
 pub fn same(&self,a:u32,b:u32)->bool{self.find(a)==self.find(b)}
 pub fn try_lock(&self,id:&mut u32)->bool{let v=self.data[*id as usize].load(Ordering::SeqCst);if v>>63!=0{return false}self.data[*id as usize].compare_exchange(v,v|(1<<63),Ordering::SeqCst,Ordering::SeqCst).is_ok()}
 pub fn unlock(&self,id:u32){self.data[id as usize].fetch_and(!(1u64<<63),Ordering::SeqCst);}
 pub fn unite(&self,a:u32,b:u32)->u32{let(mut r1,mut r2)=(self.find(a),self.find(b));if r1==r2{return r1}if self.rank(r1)<self.rank(r2){std::mem::swap(&mut r1,&mut r2)}
   self.data[r2 as usize].store(((self.rank(r2)as u64)<<32)|(r1 as u64),Ordering::SeqCst);
   if self.rank(r1)==self.rank(r2){let v=self.data[r1 as usize].load(Ordering::SeqCst);self.data[r1 as usize].store(v+(1u64<<32),Ordering::SeqCst)}r1}
 pub fn unite_index_locked(&self,a:u32,b:u32)->u32{self.unite(a,b)}
 pub fn unite_unlock(&self,a:u32,b:u32)->u32{let r=self.unite(a,b);self.unlock(a);self.unlock(b);r}}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let d=DisjointSets::new(3);d.unite(0,1);assert!(d.same(0,1));assert_eq!(d.size(),3);}}
