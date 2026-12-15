//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_storage_buffer.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_storage_buffer.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 84;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum GpuUsage{Static,Dynamic,Stream,DeviceOnly}
#[derive(Clone,Debug)] pub struct VkStorageBuffer{pub name:String,pub size:usize,
  pub usage:GpuUsage,pub handle:u64,pub data:Vec<u8>,pub bound_slot:Option<i32>,
  pub allocated:bool,pub dirty:bool}
impl VkStorageBuffer{
  pub fn new(size:usize,usage:GpuUsage,name:&str)->Self{Self{name:name.into(),size,usage,
    handle:0,data:vec![0;size],bound_slot:None,allocated:false,dirty:true}}
  pub fn ensure_allocated(&mut self,next_handle:u64){if !self.allocated{self.allocate(next_handle);}}
  pub fn allocate(&mut self,next_handle:u64){self.handle=next_handle;self.allocated=true;
    if self.data.len()!=self.size{self.data.resize(self.size,0);}}
  pub fn update(&mut self,data:&[u8]){let n=data.len().min(self.size);
    self.data[..n].copy_from_slice(&data[..n]);self.dirty=true;}
  pub fn bind(&mut self,slot:i32){self.bound_slot=Some(slot);}
  pub fn unbind(&mut self){self.bound_slot=None;}
  pub fn clear(&mut self,clear_value:u32){let b=clear_value.to_le_bytes();
    for chunk in self.data.chunks_mut(4){chunk.copy_from_slice(&b[..chunk.len()]);}
    self.dirty=true;}
  pub fn copy_sub(&mut self,src:&[u8],dst_offset:usize,src_offset:usize,copy_size:usize){
    let n=copy_size.min(src.len().saturating_sub(src_offset))
      .min(self.size.saturating_sub(dst_offset));
    self.data[dst_offset..dst_offset+n]
      .copy_from_slice(&src[src_offset..src_offset+n]);self.dirty=true;}
  pub fn read(&self,out:&mut [u8]){let n=out.len().min(self.size);
    out[..n].copy_from_slice(&self.data[..n]);}
  pub fn async_flush_to_host(&mut self){self.dirty=false;}
  pub fn sync_as_indirect_buffer(&self){}
  pub fn free(&mut self)->Option<u64>{let h=self.handle;self.handle=0;
    self.allocated=false;self.bound_slot=None;if h==0{None}else{Some(h)}} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn storage_ops(){let mut b=VkStorageBuffer::new(16,GpuUsage::Dynamic,"ssbo");
  b.ensure_allocated(3);assert_eq!(b.handle,3);b.clear(0x11223344);
  assert_eq!(&b.data[..4],&[0x44,0x33,0x22,0x11]);
  b.copy_sub(&[9,8,7],4,0,3);assert_eq!(&b.data[4..7],&[9,8,7]);
  b.bind(1);b.unbind();assert_eq!(b.bound_slot,None);
  let mut out=[0u8;4];b.read(&mut out);assert_eq!(out[0],0x44);}}
