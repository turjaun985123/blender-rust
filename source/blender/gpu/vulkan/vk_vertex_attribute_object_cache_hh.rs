//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_vertex_attribute_object_cache.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_vertex_attribute_object_cache.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 53;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::HashMap;
pub type AttributeMask=u16;
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct VertexAttributeObject{
  pub key:i64,pub bindings:Vec<(u32,u64,u64)>,pub attributes:Vec<(u32,u32,u32,u32)>}
#[derive(Default)] pub struct VkVertexAttributeObjectCache{
  cache:HashMap<(u64,AttributeMask),VertexAttributeObject>,pub hits:u64,pub misses:u64}
impl VkVertexAttributeObjectCache{
  pub fn new()->Self{Self::default()}
  pub fn get_or_insert<F:FnOnce()->VertexAttributeObject>(&mut self,batch:u64,
      mask:AttributeMask,create:F)->&VertexAttributeObject{
    if self.cache.contains_key(&(batch,mask)){self.hits+=1;}
    else{self.misses+=1;self.cache.insert((batch,mask),create());}
    self.cache.get(&(batch,mask)).unwrap() }
  pub fn clear(&mut self){self.cache.clear();}
  pub fn len(&self)->usize{self.cache.len()}
  pub fn is_empty(&self)->bool{self.cache.is_empty()} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn cache_hits(){let mut c=VkVertexAttributeObjectCache::new();
  c.get_or_insert(1,0b101,||VertexAttributeObject{key:7,..Default::default()});
  let v=c.get_or_insert(1,0b101,||VertexAttributeObject{key:9,..Default::default()});
  assert_eq!(v.key,7);assert_eq!(c.hits,1);assert_eq!(c.misses,1);
  c.clear();assert!(c.is_empty());}}
