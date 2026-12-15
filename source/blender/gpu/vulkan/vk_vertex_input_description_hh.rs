//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_vertex_input_description.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_vertex_input_description.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 106;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::HashMap;
use std::sync::Mutex;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)] pub struct BindingDescription{
  pub binding:u32,pub stride:u32,pub input_rate:u32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)] pub struct AttributeDescription{
  pub location:u32,pub binding:u32,pub format:u32,pub offset:u32}
#[derive(Clone,Debug,Default,PartialEq,Eq,Hash)] pub struct VkVertexInputDescription{
  pub bindings:Vec<BindingDescription>,pub attributes:Vec<AttributeDescription>}
impl VkVertexInputDescription{
  pub fn new()->Self{Self::default()}
  pub fn clear(&mut self){self.bindings.clear();self.attributes.clear();}
  pub fn is_empty(&self)->bool{self.bindings.is_empty()&&self.attributes.is_empty()} }
pub struct VkVertexInputDescriptionPool{
  inner:Mutex<HashMap<VkVertexInputDescription,i64>>,ordered:Mutex<Vec<VkVertexInputDescription>>}
impl Default for VkVertexInputDescriptionPool{fn default()->Self{Self::new()}}
impl VkVertexInputDescriptionPool{
  pub fn new()->Self{Self{inner:Mutex::new(HashMap::new()),ordered:Mutex::new(vec![])}}
  pub fn key_for(&self,desc:&VkVertexInputDescription)->i64{
    let mut map=self.inner.lock().unwrap();
    if let Some(k)=map.get(desc){return *k;}
    let mut ordered=self.ordered.lock().unwrap();
    let key=ordered.len()as i64;ordered.push(desc.clone());
    map.insert(desc.clone(),key);key}
  pub fn description(&self,key:i64)->Option<VkVertexInputDescription>{
    self.ordered.lock().unwrap().get(key as usize).cloned()}
  pub fn len(&self)->usize{self.ordered.lock().unwrap().len()}
  pub fn clear(&self){self.inner.lock().unwrap().clear();
    self.ordered.lock().unwrap().clear();} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn pool_interns(){let pool=VkVertexInputDescriptionPool::new();
  let mut d=VkVertexInputDescription::new();
  d.bindings.push(BindingDescription{binding:0,stride:12,input_rate:0});
  d.attributes.push(AttributeDescription{location:0,binding:0,format:106,offset:0});
  assert_eq!(pool.key_for(&d),0);assert_eq!(pool.key_for(&d),0);
  assert_eq!(pool.len(),1);assert_eq!(pool.description(0).unwrap(),d);
  pool.clear();assert_eq!(pool.len(),0);}}
