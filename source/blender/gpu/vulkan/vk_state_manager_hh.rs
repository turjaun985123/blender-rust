//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_state_manager.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_state_manager.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 393;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: descriptor-set tracker interaction modelled as dirty-slot sets";

use std::collections::BTreeMap;
pub const MAX_TEXTURE_SLOTS:usize=32; pub const MAX_IMAGE_SLOTS:usize=16;
pub const MAX_UNIFORM_BUFFER_SLOTS:usize=16; pub const MAX_STORAGE_BUFFER_SLOTS:usize=16;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Bound{pub resource:u64,pub sampler_state:u32}
#[derive(Clone,Debug)] pub struct BindSpace{pub slots:BTreeMap<i32,Bound>,pub dirty:bool}
impl Default for BindSpace{fn default()->Self{Self{slots:BTreeMap::new(),dirty:true}}}
impl BindSpace{
  pub fn bind(&mut self,slot:i32,resource:u64,sampler_state:u32){
    let b=Bound{resource,sampler_state};
    if self.slots.get(&slot)!=Some(&b){self.slots.insert(slot,b);self.dirty=true;}}
  pub fn unbind_resource(&mut self,resource:u64){
    let before=self.slots.len();self.slots.retain(|_,b|b.resource!=resource);
    if self.slots.len()!=before{self.dirty=true;}}
  pub fn unbind_all(&mut self){if !self.slots.is_empty(){self.slots.clear();self.dirty=true;}}
  pub fn take_dirty(&mut self)->bool{let d=self.dirty;self.dirty=false;d} }
pub type BindSpaceUniformBuffers=BindSpace;
pub type BindSpaceStorageBuffers=BindSpace;
pub type BindSpaceTextures=BindSpace;
pub type BindSpaceImages=BindSpace;
pub type BindSpaceTopLevelAs=BindSpace;
pub mod barrier{pub const NONE:u32=0;pub const VERTEX_BUFFER:u32=1<<0;
  pub const INDEX_BUFFER:u32=1<<1;pub const TEXTURE_FETCH:u32=1<<2;
  pub const IMAGE_ACCESS:u32=1<<3;pub const BUFFER_UPDATE:u32=1<<4;
  pub const FRAMEBUFFER:u32=1<<5;pub const UNIFORM:u32=1<<6;pub const SHADER:u32=1<<7;}
#[derive(Default)] pub struct VkStateManager{
  pub textures:BindSpaceTextures,pub images:BindSpaceImages,
  pub uniform_buffers:BindSpaceUniformBuffers,pub storage_buffers:BindSpaceStorageBuffers,
  pub texel_buffers:BindSpace,pub toplevel_as:BindSpaceTopLevelAs,
  pub pending_barriers:u32,pub applied_count:u64,pub forced:bool }
impl VkStateManager{
  pub fn new()->Self{Self::default()}
  pub fn texture_bind(&mut self,texture:u64,sampler_state:u32,binding:i32){
    self.textures.bind(binding,texture,sampler_state);}
  pub fn texture_unbind(&mut self,texture:u64){self.textures.unbind_resource(texture);}
  pub fn texture_unbind_all(&mut self){self.textures.unbind_all();}
  pub fn image_bind(&mut self,texture:u64,binding:i32){self.images.bind(binding,texture,0);}
  pub fn image_unbind(&mut self,texture:u64){self.images.unbind_resource(texture);}
  pub fn image_unbind_all(&mut self){self.images.unbind_all();}
  pub fn uniform_buffer_bind(&mut self,buffer:u64,binding:i32){
    self.uniform_buffers.bind(binding,buffer,0);}
  pub fn uniform_buffer_unbind(&mut self,buffer:u64){
    self.uniform_buffers.unbind_resource(buffer);}
  pub fn uniform_buffer_unbind_all(&mut self){self.uniform_buffers.unbind_all();}
  pub fn texel_buffer_bind(&mut self,buffer:u64,binding:i32){
    self.texel_buffers.bind(binding,buffer,0);}
  pub fn texel_buffer_unbind(&mut self,buffer:u64){self.texel_buffers.unbind_resource(buffer);}
  pub fn storage_buffer_bind(&mut self,buffer:u64,binding:i32){
    self.storage_buffers.bind(binding,buffer,0);}
  pub fn storage_buffer_unbind(&mut self,resource:u64){
    self.storage_buffers.unbind_resource(resource);}
  pub fn storage_buffer_unbind_all(&mut self){self.storage_buffers.unbind_all();}
  pub fn toplevelas_bind(&mut self,tlas:u64,slot:i32){self.toplevel_as.bind(slot,tlas,0);}
  pub fn toplevelas_unbind(&mut self,resource:u64){self.toplevel_as.unbind_resource(resource);}
  pub fn issue_barrier(&mut self,bits:u32){self.pending_barriers|=bits;}
  pub fn any_dirty(&self)->bool{self.textures.dirty||self.images.dirty
    ||self.uniform_buffers.dirty||self.storage_buffers.dirty
    ||self.texel_buffers.dirty||self.toplevel_as.dirty}
  pub fn apply_state(&mut self)->bool{
    if !self.any_dirty()&&self.pending_barriers==0&&!self.forced{return false;}
    self.textures.take_dirty();self.images.take_dirty();
    self.uniform_buffers.take_dirty();self.storage_buffers.take_dirty();
    self.texel_buffers.take_dirty();self.toplevel_as.take_dirty();
    self.pending_barriers=0;self.forced=false;self.applied_count+=1;true}
  pub fn force_state(&mut self){self.forced=true;
    self.textures.dirty=true;self.images.dirty=true;self.uniform_buffers.dirty=true;
    self.storage_buffers.dirty=true;self.texel_buffers.dirty=true;self.toplevel_as.dirty=true;} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn bind_apply_cycle(){let mut s=VkStateManager::new();
  assert!(s.apply_state());assert!(!s.apply_state());
  s.texture_bind(10,1,0);s.uniform_buffer_bind(20,1);
  assert!(s.apply_state());s.texture_unbind(10);assert!(s.apply_state());
  s.force_state();assert!(s.apply_state());assert_eq!(s.applied_count,4);}
 #[test] fn barrier_pending(){let mut s=VkStateManager::new();s.apply_state();
  s.issue_barrier(barrier::IMAGE_ACCESS);assert!(s.apply_state());}}
