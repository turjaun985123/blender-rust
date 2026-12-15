//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/btGenericPoolAllocator.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/btGenericPoolAllocator.cpp";
pub const ORIGINAL_LINES: u32 = 266;
pub const STATUS: &str = "written-partial: GIM_STANDARD_ALLOCATOR global raw malloc/free wrappers not ported; pool growth/failback accounting ported";
/// btGenericMemoryPool: fixed-size element pool over a Vec of slots.
/// Safe Rust: free list holds slot indices, no raw pointers.
#[derive(Clone,Debug,PartialEq)]
pub struct BtGenericMemoryPool<T:Clone>{pub element_size:usize,
 slots:Vec<Option<T>>,free_list:Vec<usize>,pub allocated_count:usize}
impl<T:Clone> BtGenericMemoryPool<T>{
 pub fn new(element_size:usize,initial_capacity:usize)->Self{
  Self{element_size,slots:vec![None;initial_capacity],
   free_list:(0..initial_capacity).rev().collect(),allocated_count:0}}
 pub fn capacity(&self)->usize{self.slots.len()}
 pub fn allocate_from_free_nodes(&mut self,value:T)->Option<usize>{
  let idx=self.free_list.pop()?;self.slots[idx]=Some(value);
  self.allocated_count+=1;Some(idx)}
 pub fn push_new_pool(&mut self,extra:usize){
  let start=self.slots.len();
  self.slots.resize_with(start+extra,||None);
  self.free_list.extend((start..start+extra).rev());}
 pub fn allocate(&mut self,value:T)->usize{
  if let Some(i)=self.allocate_from_free_nodes(value.clone()){return i;}
  self.push_new_pool((self.slots.len()/2).max(16));
  self.allocate_from_free_nodes(value).unwrap_or(usize::MAX)}
 pub fn free_memory(&mut self,index:usize)->Option<T>{
  let v=self.slots.get_mut(index)?.take()?;
  self.free_list.push(index);self.allocated_count-=1;Some(v)}
 pub fn get(&self,index:usize)->Option<&T>{self.slots.get(index)?.as_ref()}
 pub fn get_mut(&mut self,index:usize)->Option<&mut T>{
  self.slots.get_mut(index)?.as_mut()}
 pub fn end_pool(&mut self){self.slots.clear();self.free_list.clear();
  self.allocated_count=0;}}
/// btGenericPoolAllocator: several pools keyed by element size class,
/// with failback (heap) allocation for oversize requests.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct BtGenericPoolAllocator{pub pool_sizes:Vec<usize>,
 pub failback_allocations:usize,pub total_allocations:usize}
impl BtGenericPoolAllocator{
 pub fn new(pool_sizes:Vec<usize>)->Self{Self{pool_sizes,
  failback_allocations:0,total_allocations:0}}
 pub fn pool_index_for(&self,size:usize)->Option<usize>{
  self.pool_sizes.iter().position(|&s|s>=size)}
 pub fn is_failback(&self,size:usize)->bool{self.pool_index_for(size).is_none()}
 pub fn note_alloc(&mut self,size:usize){self.total_allocations+=1;
  if self.is_failback(size){self.failback_allocations+=1;}}
 pub fn note_free(&mut self,size:usize){
  if self.is_failback(size)&&self.failback_allocations>0{
   self.failback_allocations-=1;}}}

/// btPoolAlloc/btPoolRealloc/btPoolFree over Vec<u8> buffers.
pub fn bt_pool_alloc(alloc:&mut BtGenericPoolAllocator,size:usize)->Vec<u8>{
 alloc.note_alloc(size);vec![0u8;size]}
pub fn bt_pool_realloc(alloc:&mut BtGenericPoolAllocator,
 mut buf:Vec<u8>,new_size:usize)->Vec<u8>{
 alloc.note_alloc(new_size);buf.resize(new_size,0);buf}
pub fn bt_pool_free(alloc:&mut BtGenericPoolAllocator,buf:Vec<u8>){
 alloc.note_free(buf.len());drop(buf);}
/// init_pool/end_pool lifecycle on a typed pool.
pub fn init_pool<T:Clone>(element_size:usize,capacity:usize)
 ->BtGenericMemoryPool<T>{BtGenericMemoryPool::new(element_size,capacity)}
pub fn end_pool<T:Clone>(pool:&mut BtGenericMemoryPool<T>){pool.end_pool();}
#[cfg(test)]mod tests{use super::*;
 #[test]fn failback(){let mut a=BtGenericPoolAllocator::new(vec![16,64]);
  let buf=bt_pool_alloc(&mut a,128);assert_eq!(a.failback_allocations,1);
  bt_pool_free(&mut a,buf);assert_eq!(a.failback_allocations,0);}}
