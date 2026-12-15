//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_vertex_attribute_object_cache.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_vertex_attribute_object_cache.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 47;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: per-context cache keyed by batch identity and attribute mask";

use std::collections::HashMap;
pub type AttributeMask=u16;
#[derive(Clone,Debug,Default)] pub struct Vao{pub vertex_input_key:i64,
  pub buffer_bindings:Vec<(u32,u64,u64)>}
#[derive(Default)] pub struct Cache{entries:HashMap<(u64,AttributeMask),Vao>}
impl Cache{
  pub fn new()->Self{Self::default()}
  pub fn lookup(&self,batch:u64,mask:AttributeMask)->Option<&Vao>{
    self.entries.get(&(batch,mask))}
  pub fn store(&mut self,batch:u64,mask:AttributeMask,vao:Vao){
    self.entries.insert((batch,mask),vao);}
  pub fn clear(&mut self){self.entries.clear();}
  pub fn invalidate_batch(&mut self,batch:u64){
    self.entries.retain(|(b,_),_|*b!=batch);}
  pub fn len(&self)->usize{self.entries.len()} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn store_lookup_clear(){let mut c=Cache::new();
  c.store(1,3,Vao{vertex_input_key:5,buffer_bindings:vec![(0,10,0)]});
  c.store(2,3,Vao::default());
  assert_eq!(c.lookup(1,3).unwrap().vertex_input_key,5);
  c.invalidate_batch(1);assert!(c.lookup(1,3).is_none());assert_eq!(c.len(),1);
  c.clear();assert_eq!(c.len(),0);}}
