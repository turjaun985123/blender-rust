//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_uniform_buffer.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_uniform_buffer.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 79;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Debug)] pub struct VkUniformBuffer{pub name:String,pub size_in_bytes:usize,
  pub handle:u64,pub data:Vec<u8>,pub bound_slot:Option<i32>,pub bound_as_ssbo:Option<i32>,
  pub dirty:bool,pub allocated:bool}
impl VkUniformBuffer{
  pub fn new(size:usize,name:&str)->Self{Self{name:name.into(),size_in_bytes:size,handle:0,
    data:vec![0;size],bound_slot:None,bound_as_ssbo:None,dirty:true,allocated:false}}
  pub fn allocate(&mut self,next_handle:u64){self.handle=next_handle;self.allocated=true;}
  pub fn update(&mut self,data:&[u8]){let n=data.len().min(self.size_in_bytes);
    self.data[..n].copy_from_slice(&data[..n]);self.dirty=true;}
  pub fn clear_to_zero(&mut self){self.data.iter_mut().for_each(|b|*b=0);self.dirty=true;}
  pub fn bind(&mut self,slot:i32){self.bound_slot=Some(slot);}
  pub fn bind_as_ssbo(&mut self,slot:i32){self.bound_as_ssbo=Some(slot);}
  pub fn unbind(&mut self){self.bound_slot=None;self.bound_as_ssbo=None;}
  pub fn ensure_updated(&mut self)->bool{let d=self.dirty;self.dirty=false;d}
  pub fn free(&mut self)->Option<u64>{let h=self.handle;self.handle=0;
    self.allocated=false;self.unbind();if h==0{None}else{Some(h)}} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn uniform_ops(){let mut b=VkUniformBuffer::new(16,"ubo");b.allocate(4);
  b.update(&[1,2,3]);assert!(b.ensure_updated());assert!(!b.ensure_updated());
  b.clear_to_zero();assert!(b.data.iter().all(|v|*v==0));
  b.bind(2);b.bind_as_ssbo(3);b.unbind();
  assert_eq!(b.bound_slot,None);assert_eq!(b.free(),Some(4));}}
