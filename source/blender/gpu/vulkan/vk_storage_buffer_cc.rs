//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_storage_buffer.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_storage_buffer.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 206;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: staging transfers and render-graph copies recorded; buffer memory held host-side";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Usage{Static,Dynamic,Stream}
#[derive(Clone,Debug,PartialEq,Eq)] pub enum Transfer{HostToDevice{size:usize},
  DeviceToHost{size:usize},BufferCopy{dst_offset:usize,src_offset:usize,size:usize},
  Clear{value:u32,size:usize}}
#[derive(Clone,Debug)] pub struct StorageBuffer{pub name:String,pub size:usize,pub usage:Usage,
  pub handle:u64,pub device_data:Vec<u8>,pub bound_slot:Option<i32>,
  pub transfers:Vec<Transfer>,pub host_dirty:bool}
impl StorageBuffer{
  pub fn new(size:usize,usage:Usage,name:&str)->Self{Self{name:name.into(),size,usage,
    handle:0,device_data:vec![0;size],bound_slot:None,transfers:vec![],host_dirty:true}}
  pub fn allocate(&mut self,next_handle:u64){if self.handle==0{self.handle=next_handle;}}
  pub fn ensure_allocated(&mut self,next_handle:u64){self.allocate(next_handle);}
  pub fn update(&mut self,data:&[u8]){let n=data.len().min(self.size);
    self.device_data[..n].copy_from_slice(&data[..n]);
    self.transfers.push(Transfer::HostToDevice{size:n});self.host_dirty=false;}
  pub fn bind(&mut self,slot:i32){self.bound_slot=Some(slot);}
  pub fn unbind(&mut self){self.bound_slot=None;}
  pub fn clear(&mut self,value:u32){let b=value.to_le_bytes();
    for c in self.device_data.chunks_mut(4){c.copy_from_slice(&b[..c.len()]);}
    self.transfers.push(Transfer::Clear{value,size:self.size});}
  pub fn copy_sub(&mut self,src:&[u8],dst_offset:usize,src_offset:usize,copy_size:usize){
    let n=copy_size.min(src.len().saturating_sub(src_offset))
      .min(self.size.saturating_sub(dst_offset));
    self.device_data[dst_offset..dst_offset+n]
      .copy_from_slice(&src[src_offset..src_offset+n]);
    self.transfers.push(Transfer::BufferCopy{dst_offset,src_offset,size:n});}
  pub fn read(&mut self,out:&mut [u8]){let n=out.len().min(self.size);
    out[..n].copy_from_slice(&self.device_data[..n]);
    self.transfers.push(Transfer::DeviceToHost{size:n});}
  pub fn async_flush_to_host(&mut self){
    self.transfers.push(Transfer::DeviceToHost{size:self.size});}
  pub fn destroy(&mut self,discard:&mut Vec<u64>){
    if self.handle!=0{discard.push(self.handle);}self.handle=0;self.bound_slot=None;} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn transfers_recorded(){let mut b=StorageBuffer::new(8,Usage::Dynamic,"s");
  b.allocate(1);b.update(&[1,2,3,4]);b.clear(0);b.copy_sub(&[9],2,0,1);
  let mut out=[0u8;8];b.read(&mut out);assert_eq!(out[2],9);
  assert_eq!(b.transfers.len(),4);
  let mut d=vec![];b.destroy(&mut d);assert_eq!(d,vec![1]);}}
