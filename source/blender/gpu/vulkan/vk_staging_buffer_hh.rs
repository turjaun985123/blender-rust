//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_staging_buffer.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_staging_buffer.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 87;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Direction{HostToDevice,DeviceToHost}
#[derive(Clone,Debug,Default)] pub struct VkBuffer{pub handle:u64,pub size:u64,
  pub mapped:Vec<u8>,pub host_visible:bool}
impl VkBuffer{pub fn new(handle:u64,size:u64,host_visible:bool)->Self{
  Self{handle,size,mapped:if host_visible{vec![0;size as usize]}else{vec![]},host_visible}}}
pub struct VkStagingBuffer{pub device_buffer_handle:u64,pub device_buffer_size:u64,
  host_buffer:VkBuffer,pub direction:Direction,pub device_buffer_offset:u64,pub region_size:u64}
impl VkStagingBuffer{
  pub fn new(device:&VkBuffer,direction:Direction,offset:u64,region_size:u64,host_handle:u64)->Self{
    let region=if region_size==u64::MAX{device.size.saturating_sub(offset)}else{region_size};
    Self{device_buffer_handle:device.handle,device_buffer_size:device.size,
      host_buffer:VkBuffer::new(host_handle,region,true),direction,
      device_buffer_offset:offset,region_size:region}}
  pub fn host_buffer_get(&mut self)->&mut VkBuffer{&mut self.host_buffer}
  pub fn size_in_bytes_get(&self)->u64{self.region_size}
  pub fn mapped_memory_get(&mut self)->&mut [u8]{&mut self.host_buffer.mapped}
  pub fn free(&mut self){self.host_buffer=VkBuffer::default();self.region_size=0;} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn region_defaults_to_rest(){let d=VkBuffer::new(1,100,false);
  let mut s=VkStagingBuffer::new(&d,Direction::HostToDevice,10,u64::MAX,2);
  assert_eq!(s.size_in_bytes_get(),90);assert_eq!(s.mapped_memory_get().len(),90);
  s.free();assert_eq!(s.size_in_bytes_get(),0);}}
