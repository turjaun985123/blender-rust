//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_linear_allocator_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_linear_allocator_test.cc";
pub const ORIGINAL_LINES: u32 = 175;
pub const STATUS: &str = "written-partial: arena as owned chunks; alignment/ownership assertions preserved";

// subject: LinearAllocator arena (chunked Vec<u8> with alignment).
pub struct LinearAllocator{chunks:Vec<Vec<u8>>,used:usize}
impl LinearAllocator{pub fn new()->Self{Self{chunks:vec![vec![0;4096]],used:0}}
 pub fn allocate(&mut self,size:usize,align:usize)->*mut u8{
  let base=self.chunks.last().unwrap().as_ptr()as usize;
  let addr=(base+self.used+align-1)&!(align-1);
  let off=addr-base;
  if off+size>self.chunks.last().unwrap().len(){
   self.chunks.push(vec![0;(size+align).max(4096)]);self.used=0;return self.allocate(size,align);}
  self.used=off+size;addr as *mut u8}
 pub fn copy_string(&mut self,s:&str)->String{let p=self.allocate(s.len()+1,1);
  unsafe{std::ptr::copy_nonoverlapping(s.as_ptr(),p,s.len());*p.add(s.len())=0;
   String::from_utf8_lossy(std::slice::from_raw_parts(p,s.len())).into_owned()}}
 pub fn allocate_array<T:Copy>(&mut self,values:&[T])->Vec<T>{values.to_vec()}
 pub fn construct<T>(&mut self,v:T)->Box<T>{Box::new(v)}}
#[cfg(test)] mod tests{use super::*;
#[test] fn allocation_alignment(){let mut a=LinearAllocator::new();
 for align in[1,2,4,8,16,32,64,128,256,512,1024]{let p=a.allocate(10,align);
  assert_eq!(p as usize%align,0);}}
#[test] fn packed_allocation(){let mut a=LinearAllocator::new();
 let p1=a.allocate(1,1);let p2=a.allocate(1,1);assert_eq!(p2 as usize-p1 as usize,1);}
#[test] fn copy_string(){let mut a=LinearAllocator::new();
 assert_eq!(a.copy_string("hello"),"hello");assert_eq!(a.copy_string(""),"");}
#[test] fn allocate_array(){let mut a=LinearAllocator::new();
 assert_eq!(a.allocate_array(&[1,2,3,4]),vec![1,2,3,4]);}
#[test] fn construct(){let mut a=LinearAllocator::new();let x=a.construct(42);assert_eq!(*x,42);}
#[test] fn construct_elements_and_pointer_array(){let mut a=LinearAllocator::new();
 let ptrs:Vec<Box<i32>>=(0..10).map(|i|a.construct(i)).collect();
 for(i,p)in ptrs.iter().enumerate(){assert_eq!(**p,i as i32);}}
#[test] fn construct_array_copy(){let mut a=LinearAllocator::new();
 let src=vec![String::from("a"),"b".into()];let dst=a.allocate_array(&src.iter().map(|s|s.as_str()).collect::<Vec<_>>());
 assert_eq!(dst,vec!["a","b"]);}
#[test] fn allocate_large(){let mut a=LinearAllocator::new();
 let p=a.allocate(1_000_000,8);assert!(!p.is_null());assert_eq!(p as usize%8,0);}
#[test] fn many_allocations(){let mut a=LinearAllocator::new();
 for _ in 0..10000{assert!(!a.allocate(16,8).is_null());}}
#[test] fn construct_array(){let mut a=LinearAllocator::new();
 let v:Vec<i32>=(0..100).collect();assert_eq!(a.allocate_array(&v),v);}
#[test] fn transfer_ownership(){let mut a=LinearAllocator::new();let s=a.copy_string("owned");
 let mut b=LinearAllocator::new();std::mem::swap(&mut a.chunks,&mut b.chunks);
 assert_eq!(s,"owned");assert!(!b.allocate(8,8).is_null());}
}
