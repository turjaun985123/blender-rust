//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_samplers.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_samplers.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 34;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const EXTEND_MODES:usize=4; pub const FILTERING_TYPES:usize=24; pub const CUSTOM_TYPES:usize=2;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct SamplerSlot{pub handle:u64,pub initialized:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum StateKind{Parameters,Custom(usize),Internal}
#[derive(Clone,Copy,Debug)] pub struct SamplerState{pub kind:StateKind,pub extend_x:usize,
  pub extend_yz:usize,pub filtering:usize}
pub struct VkSamplers{
  pub sampler_cache:[[[SamplerSlot;FILTERING_TYPES];EXTEND_MODES];EXTEND_MODES],
  pub custom_sampler_cache:[SamplerSlot;CUSTOM_TYPES] }
impl Default for VkSamplers{fn default()->Self{Self{
  sampler_cache:[[[SamplerSlot::default();FILTERING_TYPES];EXTEND_MODES];EXTEND_MODES],
  custom_sampler_cache:[SamplerSlot::default();CUSTOM_TYPES]}}}
impl VkSamplers{
  pub fn new()->Self{Self::default()}
  pub fn total_slots(&self)->usize{EXTEND_MODES*EXTEND_MODES*FILTERING_TYPES+CUSTOM_TYPES}
  pub fn get(&self,state:&SamplerState)->&SamplerSlot{
    assert_ne!(state.kind,StateKind::Internal);
    match state.kind{StateKind::Custom(i)=>&self.custom_sampler_cache[i],
      _=>&self.sampler_cache[state.extend_yz][state.extend_x][state.filtering]}}
  pub fn get_mut(&mut self,state:&SamplerState)->&mut SamplerSlot{
    match state.kind{StateKind::Custom(i)=>&mut self.custom_sampler_cache[i],
      _=>&mut self.sampler_cache[state.extend_yz][state.extend_x][state.filtering]}}
  pub fn initialized_count(&self)->usize{
    let mut n=self.custom_sampler_cache.iter().filter(|s|s.initialized).count();
    for yz in &self.sampler_cache{for x in yz{for s in x{if s.initialized{n+=1;}}}} n} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn cache_shape(){let s=VkSamplers::new();assert_eq!(s.total_slots(),386);
  assert_eq!(s.initialized_count(),0);}
 #[test] fn indexing_order(){let mut s=VkSamplers::new();
  let st=SamplerState{kind:StateKind::Parameters,extend_x:1,extend_yz:2,filtering:3};
  s.get_mut(&st).handle=42;assert_eq!(s.sampler_cache[2][1][3].handle,42);
  assert_eq!(s.get(&st).handle,42);}}
