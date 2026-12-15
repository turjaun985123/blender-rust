//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_vertex_attribute_object.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_vertex_attribute_object.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 70;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type AttributeMask=u16;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct VertexBinding{
  pub binding:u32,pub stride:u32,pub input_rate:u32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct VertexAttribute{
  pub location:u32,pub binding:u32,pub format:u32,pub offset:u32}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct VertexInputDescription{
  pub bindings:Vec<VertexBinding>,pub attributes:Vec<VertexAttribute>}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct BufferBinding{
  pub binding:u32,pub buffer:u64,pub offset:u64}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct VkVertexAttributeObject{
  pub description:VertexInputDescription,pub vertex_input_key:i64,
  pub buffer_bindings:Vec<BufferBinding>,pub attribute_mask:AttributeMask}
impl VkVertexAttributeObject{
  pub fn new()->Self{Self{vertex_input_key:-1,..Default::default()}}
  pub fn clear(&mut self){*self=Self::new();}
  pub fn update_vertex_input_key(&mut self,pool:&mut Vec<VertexInputDescription>)->i64{
    if let Some(i)=pool.iter().position(|d|*d==self.description){
      self.vertex_input_key=i as i64;}
    else{pool.push(self.description.clone());
      self.vertex_input_key=(pool.len()-1)as i64;}
    self.vertex_input_key }
  pub fn bind(&self,out:&mut Vec<BufferBinding>){out.extend_from_slice(&self.buffer_bindings);}
  pub fn debug_print(&self)->String{format!(
    "VAO key={} bindings={} attributes={} buffers={}",self.vertex_input_key,
    self.description.bindings.len(),self.description.attributes.len(),
    self.buffer_bindings.len())} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn key_interning(){let mut pool=vec![];
  let mut a=VkVertexAttributeObject::new();
  a.description.bindings.push(VertexBinding{binding:0,stride:12,input_rate:0});
  assert_eq!(a.update_vertex_input_key(&mut pool),0);
  let mut b=VkVertexAttributeObject::new();b.description=a.description.clone();
  assert_eq!(b.update_vertex_input_key(&mut pool),0);assert_eq!(pool.len(),1);
  a.clear();assert_eq!(a.vertex_input_key,-1);}}
