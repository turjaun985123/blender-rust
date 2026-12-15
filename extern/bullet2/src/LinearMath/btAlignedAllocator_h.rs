//! Rust port of `extern/bullet2/src/LinearMath/btAlignedAllocator.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btAlignedAllocator.h";
pub const ORIGINAL_LINES: u32 = 115;
pub const STATUS: &str = "written-partial: btAlignedAllocator<T> STL-allocator raw-pointer interface omitted, tracked safe buffers with ids used; allocation/free signatures, custom-hook registration and leak dump implemented";

use std::collections::HashMap;
use std::sync::Mutex;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Allocation{pub id:u64,pub size:usize,pub alignment:usize,
 pub requested_size:usize,pub magic:u32}
pub const DEBUG_MAGIC:u32=0xB7A110C;
pub fn align_up(size:usize,alignment:usize)->usize{
 let a=alignment.max(1);(size+a-1)&!(a-1)}
pub fn is_power_of_two_alignment(a:usize)->bool{a>0&&(a&(a-1))==0}
/// Safe stand-in for the raw-pointer allocator: allocations are tracked
/// byte buffers keyed by id, with the upstream size/alignment bookkeeping
/// and leak reporting. Custom alloc/free hooks are recorded by name.
pub struct AlignedAllocator{
 blocks:HashMap<u64,Vec<u8>>,meta:HashMap<u64,Allocation>,next_id:u64,
 pub custom_alloc_name:Option<String>,pub custom_free_name:Option<String>,
 pub total_allocated:usize,pub peak_allocated:usize}
impl Default for AlignedAllocator{fn default()->Self{Self::new()}}
impl AlignedAllocator{
 pub fn new()->Self{Self{blocks:HashMap::new(),meta:HashMap::new(),next_id:1,
  custom_alloc_name:None,custom_free_name:None,total_allocated:0,peak_allocated:0}}
 /// btAlignedAllocInternal: allocate `size` bytes at `alignment`
 /// (alignment 0/1 = plain malloc path). Returns allocation id, 0 on failure.
 pub fn alloc(&mut self,size:usize,alignment:usize)->u64{
  if size==0{return 0;}
  let alignment=if alignment<=1{1}else if is_power_of_two_alignment(alignment){
   alignment}else{return 0;};
  // Upstream stores the offset in the padding before the aligned pointer;
  // the tracked block reserves alignment slack the same way.
  let padded=size+alignment;
  let id=self.next_id;self.next_id+=1;
  self.blocks.insert(id,vec![0u8;padded]);
  self.meta.insert(id,Allocation{id,size:padded,alignment,
   requested_size:size,magic:DEBUG_MAGIC});
  self.total_allocated+=size;
  self.peak_allocated=self.peak_allocated.max(self.total_allocated);
  id}
 pub fn alloc_default(&mut self,size:usize)->u64{self.alloc(size,1)}
 pub fn free(&mut self,id:u64)->bool{
  if let Some(m)=self.meta.remove(&id){
   self.blocks.remove(&id);
   self.total_allocated=self.total_allocated.saturating_sub(m.requested_size);
   true}else{false}}
 pub fn free_default(&mut self,id:u64)->bool{self.free(id)}
 pub fn set_custom(&mut self,alloc_name:&str,free_name:&str){
  self.custom_alloc_name=Some(alloc_name.to_owned());
  self.custom_free_name=Some(free_name.to_owned());}
 pub fn set_custom_aligned(&mut self,alloc_name:&str,free_name:&str){
  self.set_custom(alloc_name,free_name);}
 pub fn live_count(&self)->usize{self.meta.len()}
 pub fn allocation(&self,id:u64)->Option<Allocation>{self.meta.get(&id).copied()}
 pub fn bytes_mut(&mut self,id:u64)->Option<&mut [u8]>{
  let size=self.meta.get(&id)?.requested_size;
  self.blocks.get_mut(&id).map(|b|&mut b[..size])}
 /// btDumpMemoryLeaks: one line per live allocation plus a summary.
 pub fn dump_memory_leaks(&self)->String{
  let mut out=String::new();
  let mut ids:Vec<u64>=self.meta.keys().copied().collect();ids.sort_unstable();
  for id in ids{let m=&self.meta[&id];
   out.push_str(&format!("leak id={} size={} alignment={}\n",
    m.id,m.requested_size,m.alignment));}
  out.push_str(&format!("{} allocations, {} bytes leaked\n",
   self.meta.len(),self.total_allocated));
  out}}
static GLOBAL:Mutex<Option<AlignedAllocator>>=Mutex::new(None);
fn with_global<R>(f:impl FnOnce(&mut AlignedAllocator)->R)->R{
 let mut guard=GLOBAL.lock().unwrap_or_else(|e|e.into_inner());
 f(guard.get_or_insert_with(AlignedAllocator::new))}
pub fn bt_aligned_alloc(size:usize,alignment:usize)->u64{
 with_global(|a|a.alloc(size,alignment))}
pub fn bt_aligned_free(id:u64)->bool{with_global(|a|a.free(id))}
pub fn bt_alloc(size:usize)->u64{with_global(|a|a.alloc_default(size))}
pub fn bt_free(id:u64)->bool{with_global(|a|a.free_default(id))}
pub fn bt_dump_memory_leaks()->String{with_global(|a|a.dump_memory_leaks())}
#[cfg(test)] mod tests{use super::*;
 #[test] fn alloc_free_accounting(){let mut a=AlignedAllocator::new();
  let id=a.alloc(100,16);assert_ne!(id,0);
  assert_eq!(a.allocation(id).unwrap().alignment,16);
  assert_eq!(a.total_allocated,100);assert_eq!(a.live_count(),1);
  a.bytes_mut(id).unwrap()[0]=7;
  assert!(a.free(id));assert!(!a.free(id));assert_eq!(a.total_allocated,0);}
 #[test] fn rejects_bad_alignment(){let mut a=AlignedAllocator::new();
  assert_eq!(a.alloc(10,3),0);assert_eq!(a.alloc(0,16),0);
  assert_ne!(a.alloc(10,0),0);}
 #[test] fn leak_dump(){let mut a=AlignedAllocator::new();
  let _=a.alloc(32,16);let dump=a.dump_memory_leaks();
  assert!(dump.contains("32"));assert!(dump.contains("1 allocations"));}
 #[test] fn align_up_math(){assert_eq!(align_up(17,16),32);
  assert_eq!(align_up(16,16),16);assert!(is_power_of_two_alignment(64));
  assert!(!is_power_of_two_alignment(48));}
}

/// Typed convenience mirroring btAlignedAllocator<T>::allocate/deallocate
/// element counts on top of the byte allocator.
pub fn allocate_elements<T>(a:&mut AlignedAllocator,count:usize)->u64{
 a.alloc(count*std::mem::size_of::<T>(),std::mem::align_of::<T>().max(16))}
pub fn deallocate_elements(a:&mut AlignedAllocator,id:u64)->bool{a.free(id)}
