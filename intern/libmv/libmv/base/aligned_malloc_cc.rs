//! Aligned malloc/free implementation over a padded allocation with header offset.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/base/aligned_malloc.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/base/aligned_malloc.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 71;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const HEADER_SIZE:usize=16;
pub fn allocation_size(size:usize,alignment:usize)->usize{
 size+alignment.max(1)+HEADER_SIZE}
pub fn aligned_offset(base:usize,alignment:usize)->usize{
 let a=alignment.max(1);let start=base+HEADER_SIZE;
 start.div_ceil(a)*a-base}
/// Simulated allocation: buffer plus the offset at which the aligned payload
/// begins, mirroring the pointer-arithmetic contract without raw-pointer code.
#[derive(Debug)] pub struct AlignedBlock{pub buffer:Vec<u8>,pub offset:usize,pub size:usize}
impl AlignedBlock{
 pub fn new(size:usize,alignment:usize)->Self{
  let buffer=vec![0u8;allocation_size(size,alignment)];
  let offset=aligned_offset(buffer.as_ptr() as usize,alignment);
  Self{buffer,offset,size}}
 pub fn payload(&self)->&[u8]{&self.buffer[self.offset..self.offset+self.size]}
 pub fn payload_mut(&mut self)->&mut [u8]{
  let (o,s)=(self.offset,self.size);&mut self.buffer[o..o+s]}
 pub fn payload_is_aligned(&self,alignment:usize)->bool{
  (self.buffer.as_ptr() as usize+self.offset)%alignment.max(1)==0}
}
pub fn aligned_free(block:AlignedBlock){drop(block);}
#[cfg(test)] mod tests{use super::*;
 #[test] fn block(){let mut b=AlignedBlock::new(100,32);
  assert!(b.payload_is_aligned(32));b.payload_mut()[0]=9;
  assert_eq!(b.payload()[0],9);assert_eq!(b.payload().len(),100);aligned_free(b);}}
