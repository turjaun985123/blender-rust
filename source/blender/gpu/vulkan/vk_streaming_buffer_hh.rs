// Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_streaming_buffer.hh`.
//
// Self-contained conversion: Vulkan/GPU types are local stand-ins and
// device operations are modelled as state transitions and records, so
// this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_streaming_buffer.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 61;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub fn align_up(value:u64,alignment:u64)->u64{
  if alignment==0{value}else{(value+alignment-1)/alignment*alignment}}
#[derive(Clone,Debug)] pub struct VkStreamingBuffer{pub buffer_handle:u64,pub capacity:u64,
  pub min_offset_alignment:u64,pub offset:u64,pub data:Vec<u8>,pub wrap_count:u64}
impl VkStreamingBuffer{
  pub fn new(buffer_handle:u64,capacity:u64,min_offset_alignment:u64)->Self{
    Self{buffer_handle,capacity,min_offset_alignment,offset:0,
      data:vec![0;capacity as usize],wrap_count:0}}
  pub fn update(&mut self,data:&[u8])->u64{
    let aligned=align_up(self.offset,self.min_offset_alignment);
    let start=if aligned+data.len() as u64>self.capacity{
      self.wrap_count+=1;0}else{aligned};
    assert!(data.len() as u64<=self.capacity);
    self.data[start as usize..start as usize+data.len()].copy_from_slice(data);
    self.offset=start+data.len() as u64;start}
  pub fn reset(&mut self){self.offset=0;}
  pub fn remaining(&self)->u64{self.capacity.saturating_sub(
    align_up(self.offset,self.min_offset_alignment))} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn alignment_and_wrap(){let mut s=VkStreamingBuffer::new(1,64,16);
  assert_eq!(s.update(&[1;4]),0);assert_eq!(s.update(&[2;4]),16);
  // Upstream update(): offset is pre-aligned (32 after two 4-byte
  // writes at alignment 16) and a new buffer is allocated when
  // offset + data_size > size; 32 + 40 > 64, so this write wraps to 0
  // and the next starts at ceil(40 / 16) * 16 = 48.
  assert_eq!(s.update(&[3;40]),0);
  assert_eq!(s.update(&[4;4]),48);assert_eq!(s.wrap_count,1);
  assert_eq!(align_up(17,16),32);}}
