//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_vertex_buffer.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_vertex_buffer.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 94;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum GpuUsage{Static,Dynamic,Stream}
#[derive(Clone,Debug)] pub struct VkVertexBuffer{pub name:String,pub vertex_len:usize,
  pub stride:usize,pub usage:GpuUsage,pub handle:u64,pub buffer_view:u64,
  pub data:Vec<u8>,pub device_data:Vec<u8>,pub dirty:bool,pub wrapped:bool,
  pub bound_ssbo:Option<u32>,pub bound_texture:Option<u32>}
impl VkVertexBuffer{
  pub fn new(vertex_len:usize,stride:usize,usage:GpuUsage,name:&str)->Self{
    let size=vertex_len*stride;
    Self{name:name.into(),vertex_len,stride,usage,handle:0,buffer_view:0,
      data:vec![0;size],device_data:vec![0;size],dirty:true,wrapped:false,
      bound_ssbo:None,bound_texture:None}}
  pub fn size_in_bytes(&self)->usize{self.vertex_len*self.stride}
  pub fn allocate(&mut self,next_handle:u64){if self.handle==0{self.handle=next_handle;}}
  pub fn wrap_handle(&mut self,handle:u64){self.handle=handle;self.wrapped=true;}
  pub fn bind_as_ssbo(&mut self,binding:u32){self.bound_ssbo=Some(binding);}
  pub fn bind_as_texture(&mut self,binding:u32){self.bound_texture=Some(binding);}
  pub fn ensure_buffer_view(&mut self,next_handle:u64){
    if self.buffer_view==0{self.buffer_view=next_handle;}}
  pub fn acquire_data(&mut self){}
  pub fn release_data(&mut self){}
  pub fn update_sub(&mut self,start_offset:usize,data:&[u8])->bool{
    if start_offset+data.len()>self.size_in_bytes(){return false;}
    self.data[start_offset..start_offset+data.len()].copy_from_slice(data);
    self.dirty=true;true}
  pub fn ensure_updated(&mut self){if self.dirty{
    self.device_data.copy_from_slice(&self.data);self.dirty=false;}}
  pub fn upload_data(&mut self)->bool{self.ensure_updated();true}
  pub fn read(&self,out:&mut [u8])->bool{let n=out.len().min(self.size_in_bytes());
    out[..n].copy_from_slice(&self.device_data[..n]);true}
  pub fn free(&mut self)->Vec<u64>{let mut out=vec![];
    if self.buffer_view!=0{out.push(self.buffer_view);self.buffer_view=0;}
    if self.handle!=0&&!self.wrapped{out.push(self.handle);}
    self.handle=0;out} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn vertex_buffer_ops(){let mut b=VkVertexBuffer::new(4,12,GpuUsage::Static,"v");
  assert_eq!(b.size_in_bytes(),48);b.allocate(1);
  assert!(b.update_sub(12,&[9;4]));assert!(!b.update_sub(46,&[1;4]));
  b.ensure_updated();let mut out=[0u8;16];assert!(b.read(&mut out));
  assert_eq!(out[12],9);b.ensure_buffer_view(2);
  assert_eq!(b.free(),vec![2,1]);}}
