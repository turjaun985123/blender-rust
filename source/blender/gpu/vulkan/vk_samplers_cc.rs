//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_samplers.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_samplers.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 58;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: sampler creation delegated to handle allocator stand-in";

pub const EXTEND_MODES:usize=4; pub const FILTERING_TYPES:usize=24;
pub const CUSTOM_COMPARE:usize=0; pub const CUSTOM_ICON:usize=1; pub const CUSTOM_TYPES:usize=2;
#[derive(Clone,Copy,Debug,Default)] pub struct Sampler{pub handle:u64}
impl Sampler{pub fn is_initialized(&self)->bool{self.handle!=0}
  pub fn create(&mut self,handle:u64){assert_eq!(self.handle,0);self.handle=handle;}
  pub fn free(&mut self){self.handle=0;}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Kind{Parameters,Custom(usize),Internal}
#[derive(Clone,Copy,Debug)] pub struct State{pub kind:Kind,pub extend_x:usize,pub extend_yz:usize,pub filtering:usize}
pub struct Samplers{cache:[[[Sampler;FILTERING_TYPES];EXTEND_MODES];EXTEND_MODES],
  custom:[Sampler;CUSTOM_TYPES],next_handle:u64}
impl Default for Samplers{fn default()->Self{Self{
  cache:[[[Sampler::default();FILTERING_TYPES];EXTEND_MODES];EXTEND_MODES],
  custom:[Sampler::default();CUSTOM_TYPES],next_handle:1}}}
impl Samplers{
  pub fn new()->Self{Self::default()}
  fn alloc(&mut self)->u64{let h=self.next_handle;self.next_handle+=1;h}
  pub fn init(&mut self){
    if self.custom[0].is_initialized(){return;}
    let h=self.alloc();self.custom[CUSTOM_COMPARE].create(h);
    let h=self.alloc();self.custom[CUSTOM_ICON].create(h);
    for yz in 0..EXTEND_MODES{for x in 0..EXTEND_MODES{for f in 0..FILTERING_TYPES{
      let h=self.alloc();self.cache[yz][x][f].create(h);}}}}
  pub fn free(&mut self){self.custom[CUSTOM_COMPARE].free();self.custom[CUSTOM_ICON].free();
    for yz in &mut self.cache{for x in yz{for s in x{s.free();}}}}
  pub fn get(&self,state:&State)->&Sampler{assert_ne!(state.kind,Kind::Internal);
    match state.kind{Kind::Custom(i)=>&self.custom[i],
      _=>&self.cache[state.extend_yz][state.extend_x][state.filtering]}}
  pub fn initialized_count(&self)->usize{let mut n=self.custom.iter().filter(|s|s.is_initialized()).count();
    for yz in &self.cache{for x in yz{for s in x{if s.is_initialized(){n+=1;}}}}n} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn init_idempotent_and_free(){let mut s=Samplers::new();s.init();
  assert_eq!(s.initialized_count(),386);let first=s.get(&State{kind:Kind::Custom(0),
    extend_x:0,extend_yz:0,filtering:0}).handle;s.init();
  assert_eq!(s.get(&State{kind:Kind::Custom(0),extend_x:0,extend_yz:0,filtering:0}).handle,first);
  s.free();assert_eq!(s.initialized_count(),0);}}
