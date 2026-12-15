//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_staging_buffer.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_staging_buffer.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 76;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: render-graph copy nodes recorded as transfer records";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Direction{HostToDevice,DeviceToHost}
#[derive(Clone,Debug)] pub struct Buffer{pub handle:u64,pub size:u64,pub data:Vec<u8>,pub host_visible:bool}
impl Buffer{pub fn device(handle:u64,size:u64)->Self{Self{handle,size,data:vec![0;size as usize],host_visible:false}}
  pub fn host(handle:u64,size:u64)->Self{Self{handle,size,data:vec![0;size as usize],host_visible:true}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct CopyRecord{pub src:u64,pub dst:u64,
  pub src_offset:u64,pub dst_offset:u64,pub size:u64}
pub struct StagingBuffer{device_handle:u64,host:Buffer,pub direction:Direction,
  pub offset:u64,pub region_size:u64,pub transfers:Vec<CopyRecord>}
impl StagingBuffer{
  pub fn new(device:&Buffer,direction:Direction,offset:u64,region_size:u64,host_handle:u64)->Self{
    let region=if region_size==u64::MAX{device.size.saturating_sub(offset)}else{region_size};
    assert!(offset+region<=device.size);
    Self{device_handle:device.handle,host:Buffer::host(host_handle,region),
      direction,offset,region_size:region,transfers:vec![]}}
  pub fn host_buffer_get(&mut self)->&mut Buffer{&mut self.host}
  pub fn copy_to_device(&mut self,device:&mut Buffer){
    assert_eq!(device.handle,self.device_handle);
    let n=self.region_size as usize;let o=self.offset as usize;
    device.data[o..o+n].copy_from_slice(&self.host.data[..n]);
    self.transfers.push(CopyRecord{src:self.host.handle,dst:device.handle,
      src_offset:0,dst_offset:self.offset,size:self.region_size});}
  pub fn copy_from_device(&mut self,device:&Buffer){
    assert_eq!(device.handle,self.device_handle);
    let n=self.region_size as usize;let o=self.offset as usize;
    self.host.data[..n].copy_from_slice(&device.data[o..o+n]);
    self.transfers.push(CopyRecord{src:device.handle,dst:self.host.handle,
      src_offset:self.offset,dst_offset:0,size:self.region_size});}
  pub fn free(&mut self){self.host.data.clear();self.host.handle=0;self.region_size=0;} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn roundtrip(){let mut dev=Buffer::device(1,16);dev.data[4]=9;
  let mut s=StagingBuffer::new(&dev,Direction::DeviceToHost,4,4,2);
  s.copy_from_device(&dev);assert_eq!(s.host_buffer_get().data[0],9);
  s.host_buffer_get().data[1]=7;s.copy_to_device(&mut dev);
  assert_eq!(dev.data[5],7);assert_eq!(s.transfers.len(),2);}}
