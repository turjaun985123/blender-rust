//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_uniform_buffer.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_uniform_buffer.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 115;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: streaming-buffer upload recorded; host copy kept for deferred update";

#[derive(Clone,Debug,PartialEq,Eq)] pub enum Op{Allocate{size:usize},Upload{size:usize},
  Bind{slot:i32},BindAsSsbo{slot:i32},Unbind,Clear}
#[derive(Clone,Debug)] pub struct UniformBuffer{pub name:String,pub size:usize,pub handle:u64,
  pub host_copy:Vec<u8>,pub device_data:Vec<u8>,pub bound_slot:Option<i32>,
  pub ssbo_slot:Option<i32>,pub needs_update:bool,pub ops:Vec<Op>}
impl UniformBuffer{
  pub fn new(size:usize,name:&str)->Self{Self{name:name.into(),size,handle:0,
    host_copy:vec![0;size],device_data:vec![0;size],bound_slot:None,ssbo_slot:None,
    needs_update:true,ops:vec![]}}
  pub fn allocate(&mut self,next_handle:u64){if self.handle==0{self.handle=next_handle;
    self.ops.push(Op::Allocate{size:self.size});}}
  pub fn update(&mut self,data:&[u8]){let n=data.len().min(self.size);
    self.host_copy[..n].copy_from_slice(&data[..n]);self.needs_update=true;}
  pub fn clear_to_zero(&mut self){self.host_copy.iter_mut().for_each(|b|*b=0);
    self.needs_update=true;self.ops.push(Op::Clear);}
  pub fn ensure_updated(&mut self){if self.needs_update{
    self.device_data.copy_from_slice(&self.host_copy);
    self.ops.push(Op::Upload{size:self.size});self.needs_update=false;}}
  pub fn bind(&mut self,slot:i32){self.ensure_updated();self.bound_slot=Some(slot);
    self.ops.push(Op::Bind{slot});}
  pub fn bind_as_ssbo(&mut self,slot:i32){self.ensure_updated();self.ssbo_slot=Some(slot);
    self.ops.push(Op::BindAsSsbo{slot});}
  pub fn unbind(&mut self){self.bound_slot=None;self.ssbo_slot=None;
    self.ops.push(Op::Unbind);}
  pub fn destroy(&mut self,discard:&mut Vec<u64>){
    if self.handle!=0{discard.push(self.handle);}self.handle=0;} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn deferred_upload(){let mut b=UniformBuffer::new(8,"u");b.allocate(1);
  b.update(&[9,9]);assert_eq!(b.device_data[0],0);
  b.bind(0);assert_eq!(b.device_data[0],9);
  b.clear_to_zero();b.ensure_updated();assert_eq!(b.device_data[0],0);
  assert!(b.ops.contains(&Op::Upload{size:8}));}}
