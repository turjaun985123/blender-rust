//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_streaming_buffer.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_streaming_buffer.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 88;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: host buffer mapping modelled with owned bytes; context submission recorded";

pub fn align_up(v:u64,a:u64)->u64{if a==0{v}else{(v+a-1)/a*a}}
#[derive(Clone,Debug)] pub struct HostBuffer{pub handle:u64,pub size:u64,pub mapped:Vec<u8>}
#[derive(Debug)] pub struct StreamingBuffer{host:Option<HostBuffer>,pub capacity:u64,
  pub alignment:u64,pub offset:u64,pub submissions:Vec<(u64,u64)>}
impl StreamingBuffer{
  pub fn new(handle:u64,capacity:u64,alignment:u64)->Self{
    Self{host:Some(HostBuffer{handle,size:capacity,mapped:vec![0;capacity as usize]}),
      capacity,alignment,offset:0,submissions:vec![]}}
  pub fn host_buffer(&mut self)->&mut HostBuffer{self.host.as_mut().expect("host buffer freed")}
  pub fn update(&mut self,data:&[u8])->u64{
    let mut start=align_up(self.offset,self.alignment);
    if start+data.len() as u64>self.capacity{start=0;}
    assert!(data.len() as u64<=self.capacity,"streaming update larger than buffer");
    let host=self.host.as_mut().expect("host buffer freed");
    host.mapped[start as usize..start as usize+data.len()].copy_from_slice(data);
    self.offset=start+data.len() as u64;
    self.submissions.push((start,data.len() as u64));start}
  pub fn free(&mut self)->Option<u64>{self.host.take().map(|h|h.handle)}
  pub fn is_allocated(&self)->bool{self.host.is_some()} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn streaming_offsets(){let mut s=StreamingBuffer::new(7,128,64);
  assert_eq!(s.update(&[1;8]),0);assert_eq!(s.update(&[2;8]),64);
  assert_eq!(s.update(&[3;8]),0);assert_eq!(s.submissions.len(),3);
  assert_eq!(s.free(),Some(7));assert!(!s.is_allocated());}}
