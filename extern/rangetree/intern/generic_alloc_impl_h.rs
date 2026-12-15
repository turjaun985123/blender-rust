//! 
//! Third-party: RangeTree (rangetree-c), Apache-2.0, (c) 2016 Campbell Barton.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/rangetree/intern/generic_alloc_impl.h";
pub const ORIGINAL_LINES: u32 = 215;
pub const STATUS: &str = "written";

pub const TPOOL_CHUNK_SIZE:usize=1<<16; // 64 KiB
pub fn chunk_default_num<T>() -> usize { TPOOL_CHUNK_SIZE.saturating_sub(16) / std::mem::size_of::<T>().max(1) }
pub struct TPoolChunk<T>{pub prev:Option<Box<TPoolChunk<T>>>,pub size:u32,pub bufsize:u32,pub buf:Vec<Option<T>>}
pub struct TPoolChunkElemFree{pub next:Option<usize>} // free-list index (safe analogue of intrusive next pointer)
/// Safe pool: chunks of slots + free list; indices replace raw element pointers.
pub struct Pool<T:Default>{chunk:Option<Box<TPoolChunk<T>>>,free:Vec<(usize,usize)>,chunks:Vec<Vec<Option<T>>>}
impl<T:Default> Pool<T>{
 pub fn pool_create(tot_reserve:u32)->Self{let n=if tot_reserve>1{tot_reserve as usize}else{chunk_default_num::<T>().max(1)};
   Self{chunk:None,free:Vec::new(),chunks:vec![(0..n).map(|_|None).collect()]}}
 fn pool_alloc_chunk(&mut self,tot_elems:usize){self.chunks.push((0..tot_elems).map(|_|None).collect())}
 pub fn pool_elem_alloc(&mut self)->(usize,usize){if let Some(idx)=self.free.pop(){return idx}
   let last=self.chunks.len()-1;if self.chunks[last].iter().all(|s|s.is_some()){self.pool_alloc_chunk(chunk_default_num::<T>().max(1));}
   let c=self.chunks.len()-1;let i=self.chunks[c].iter().position(|s|s.is_none()).unwrap();self.chunks[c][i]=Some(T::default());(c,i)}
 pub fn pool_elem_calloc(&mut self)->(usize,usize){let idx=self.pool_elem_alloc();self.chunks[idx.0][idx.1]=Some(T::default());idx}
 pub fn pool_elem_free(&mut self,elem:(usize,usize)){self.chunks[elem.0][elem.1]=None;self.free.push(elem)}
 pub fn get(&self,elem:(usize,usize))->Option<&T>{self.chunks[elem.0][elem.1].as_ref()}
 pub fn get_mut(&mut self,elem:(usize,usize))->Option<&mut T>{self.chunks[elem.0][elem.1].as_mut()}
 pub fn pool_clear(&mut self){self.chunks.truncate(1);for s in &mut self.chunks[0]{*s=None}self.free.clear()}
 pub fn pool_destroy(&mut self){self.chunks.clear();self.free.clear();self.chunk=None}
}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let mut p:Pool<i32>=Pool::pool_create(2);let a=p.pool_elem_alloc();*p.get_mut(a).unwrap()=7;assert_eq!(p.get(a),Some(&7));p.pool_elem_free(a);let b=p.pool_elem_calloc();assert_eq!(p.get(b),Some(&0));p.pool_clear();p.pool_destroy();}}
