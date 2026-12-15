//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_state_manager.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_state_manager.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 161;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: render-graph barrier node emission recorded as barrier records";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct BarrierRecord{pub src_stage:u32,pub dst_stage:u32,
  pub src_access:u32,pub dst_access:u32}
pub mod stage{pub const TOP:u32=0x1;pub const VERTEX_INPUT:u32=0x4;pub const VERTEX_SHADER:u32=0x8;
  pub const FRAGMENT_SHADER:u32=0x80;pub const COLOR_ATTACHMENT_OUTPUT:u32=0x400;
  pub const COMPUTE_SHADER:u32=0x800;pub const TRANSFER:u32=0x1000;pub const BOTTOM:u32=0x2000;
  pub const ALL_COMMANDS:u32=0x10000;}
pub mod access{pub const NONE:u32=0;pub const VERTEX_ATTRIBUTE_READ:u32=0x2;
  pub const INDEX_READ:u32=0x2;pub const UNIFORM_READ:u32=0x10;pub const SHADER_READ:u32=0x20;
  pub const SHADER_WRITE:u32=0x40;pub const COLOR_ATTACHMENT_WRITE:u32=0x100;
  pub const TRANSFER_READ:u32=0x800;pub const TRANSFER_WRITE:u32=0x1000;}
pub mod gpu_barrier{pub const VERTEX_BUFFER:u32=1<<0;pub const INDEX_BUFFER:u32=1<<1;
  pub const TEXTURE_FETCH:u32=1<<2;pub const IMAGE_ACCESS:u32=1<<3;
  pub const BUFFER_UPDATE:u32=1<<4;pub const FRAMEBUFFER:u32=1<<5;
  pub const UNIFORM:u32=1<<6;pub const SHADER:u32=1<<7;}
pub fn barrier_for(bits:u32)->BarrierRecord{
  let mut r=BarrierRecord{src_stage:0,dst_stage:0,src_access:0,dst_access:0};
  if bits&gpu_barrier::VERTEX_BUFFER!=0{r.src_stage|=stage::TRANSFER;
    r.dst_stage|=stage::VERTEX_INPUT;r.src_access|=access::TRANSFER_WRITE;
    r.dst_access|=access::VERTEX_ATTRIBUTE_READ;}
  if bits&gpu_barrier::INDEX_BUFFER!=0{r.src_stage|=stage::TRANSFER;
    r.dst_stage|=stage::VERTEX_INPUT;r.src_access|=access::TRANSFER_WRITE;
    r.dst_access|=access::INDEX_READ;}
  if bits&gpu_barrier::TEXTURE_FETCH!=0{r.src_stage|=stage::COLOR_ATTACHMENT_OUTPUT|stage::COMPUTE_SHADER;
    r.dst_stage|=stage::FRAGMENT_SHADER;r.src_access|=access::COLOR_ATTACHMENT_WRITE|access::SHADER_WRITE;
    r.dst_access|=access::SHADER_READ;}
  if bits&gpu_barrier::IMAGE_ACCESS!=0{r.src_stage|=stage::COMPUTE_SHADER|stage::FRAGMENT_SHADER;
    r.dst_stage|=stage::COMPUTE_SHADER|stage::FRAGMENT_SHADER;
    r.src_access|=access::SHADER_WRITE;r.dst_access|=access::SHADER_READ|access::SHADER_WRITE;}
  if bits&gpu_barrier::BUFFER_UPDATE!=0{r.src_stage|=stage::TRANSFER;
    r.dst_stage|=stage::ALL_COMMANDS;r.src_access|=access::TRANSFER_WRITE;
    r.dst_access|=access::SHADER_READ|access::UNIFORM_READ;}
  if bits&gpu_barrier::FRAMEBUFFER!=0{r.src_stage|=stage::COLOR_ATTACHMENT_OUTPUT;
    r.dst_stage|=stage::FRAGMENT_SHADER;r.src_access|=access::COLOR_ATTACHMENT_WRITE;
    r.dst_access|=access::SHADER_READ;}
  if bits&gpu_barrier::UNIFORM!=0{r.src_stage|=stage::TRANSFER;
    r.dst_stage|=stage::ALL_COMMANDS;r.src_access|=access::TRANSFER_WRITE;
    r.dst_access|=access::UNIFORM_READ;}
  if bits&gpu_barrier::SHADER!=0{r.src_stage|=stage::COMPUTE_SHADER;
    r.dst_stage|=stage::ALL_COMMANDS;r.src_access|=access::SHADER_WRITE;
    r.dst_access|=access::SHADER_READ;}
  if r.src_stage==0{r.src_stage=stage::TOP;} if r.dst_stage==0{r.dst_stage=stage::BOTTOM;}
  r }
#[derive(Default)] pub struct StateManager{pub emitted:Vec<BarrierRecord>,
  pub bound_textures:Vec<(i32,u64,u32)>,pub bound_images:Vec<(i32,u64)>,pub dirty:bool}
impl StateManager{
  pub fn issue_barrier(&mut self,bits:u32){if bits!=0{self.emitted.push(barrier_for(bits));}}
  pub fn texture_bind(&mut self,texture:u64,sampler:u32,binding:i32){
    self.bound_textures.retain(|(b,_,_)|*b!=binding);
    self.bound_textures.push((binding,texture,sampler));self.dirty=true;}
  pub fn texture_unbind(&mut self,texture:u64){
    self.bound_textures.retain(|(_,t,_)|*t!=texture);self.dirty=true;}
  pub fn image_bind(&mut self,texture:u64,binding:i32){
    self.bound_images.retain(|(b,_)|*b!=binding);
    self.bound_images.push((binding,texture));self.dirty=true;}
  pub fn apply_state(&mut self)->bool{let d=self.dirty;self.dirty=false;d}
  pub fn force_state(&mut self){self.dirty=true;} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn barrier_translation(){let r=barrier_for(gpu_barrier::TEXTURE_FETCH);
  assert!(r.dst_stage&stage::FRAGMENT_SHADER!=0);
  assert!(r.dst_access&access::SHADER_READ!=0);
  let mut s=StateManager::default();s.issue_barrier(0);assert!(s.emitted.is_empty());
  s.issue_barrier(gpu_barrier::SHADER);assert_eq!(s.emitted.len(),1);}
 #[test] fn bind_replace(){let mut s=StateManager::default();
  s.texture_bind(1,0,0);s.texture_bind(2,0,0);
  assert_eq!(s.bound_textures.len(),1);assert!(s.apply_state());}}
