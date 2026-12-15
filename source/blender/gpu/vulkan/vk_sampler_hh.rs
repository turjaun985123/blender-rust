//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_sampler.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_sampler.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 40;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type VkSampler=u64; pub const VK_NULL_HANDLE:u64=0;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum GpuSamplerExtendMode{
  Extend=0,Repeat=1,MirroredRepeat=2,ClampToBorder=3}
pub const GPU_SAMPLER_EXTEND_MODES_COUNT:usize=4;
pub mod filtering{pub const DEFAULT:u32=0;pub const LINEAR:u32=1<<0;pub const MIPMAP:u32=1<<1;
  pub const ANISOTROPIC_2:u32=2<<2;pub const ANISOTROPIC_4:u32=3<<2;
  pub const ANISOTROPIC_8:u32=4<<2;pub const ANISOTROPIC_16:u32=5<<2;
  pub const TYPES_COUNT:usize=((LINEAR|MIPMAP|ANISOTROPIC_16)+1)as usize;
  pub const ANISOTROPIC_MASK:u32=ANISOTROPIC_2|ANISOTROPIC_4|ANISOTROPIC_8|ANISOTROPIC_16;
  pub fn anisotropic_samples(f:u32)->u32{match f&ANISOTROPIC_MASK{
    ANISOTROPIC_2=>2,ANISOTROPIC_4=>4,ANISOTROPIC_8=>8,ANISOTROPIC_16=>16,_=>1}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum GpuSamplerCustomType{Compare=0,Icon=1}
pub const GPU_SAMPLER_CUSTOM_TYPES_COUNT:usize=2;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum GpuSamplerStateType{Parameters=0,Custom=1,Internal=2}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct GpuSamplerState{pub filtering:u32,
  pub extend_x:GpuSamplerExtendMode,pub extend_yz:GpuSamplerExtendMode,
  pub custom_type:GpuSamplerCustomType,pub state_type:GpuSamplerStateType}
impl Default for GpuSamplerState{fn default()->Self{Self{filtering:filtering::DEFAULT,
  extend_x:GpuSamplerExtendMode::Extend,extend_yz:GpuSamplerExtendMode::Extend,
  custom_type:GpuSamplerCustomType::Compare,state_type:GpuSamplerStateType::Parameters}}}
impl GpuSamplerState{
  pub fn compare_sampler()->Self{Self{state_type:GpuSamplerStateType::Custom,
    custom_type:GpuSamplerCustomType::Compare,..Self::default()}}
  pub fn icon_sampler()->Self{Self{state_type:GpuSamplerStateType::Custom,
    custom_type:GpuSamplerCustomType::Icon,..Self::default()}} }
#[derive(Clone,Copy,Debug,Default)] pub struct VkSamplerCreateInfo{pub mag_filter:u32,pub min_filter:u32,
  pub mipmap_mode:u32,pub address_mode_u:u32,pub address_mode_v:u32,pub address_mode_w:u32,
  pub anisotropy_enable:bool,pub max_anisotropy:f32,pub compare_enable:bool,pub compare_op:u32,
  pub min_lod:f32,pub max_lod:f32}
#[derive(Debug,Default)] pub struct VkSamplerObj{vk_sampler:VkSampler,pub create_info:Option<VkSamplerCreateInfo>}
impl VkSamplerObj{
  pub fn new()->Self{Self::default()}
  pub fn is_initialized(&self)->bool{self.vk_sampler!=VK_NULL_HANDLE}
  pub fn vk_handle(&self)->VkSampler{assert_ne!(self.vk_sampler,VK_NULL_HANDLE);self.vk_sampler}
  pub fn set_handle(&mut self,h:VkSampler,info:VkSamplerCreateInfo){self.vk_sampler=h;self.create_info=Some(info);}
  pub fn free(&mut self)->Option<VkSampler>{let h=self.vk_sampler;self.vk_sampler=VK_NULL_HANDLE;
    self.create_info=None;if h==0{None}else{Some(h)}} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn constants(){assert_eq!(filtering::TYPES_COUNT,24);
  assert_eq!(filtering::anisotropic_samples(filtering::ANISOTROPIC_8),8);
  assert_eq!(GpuSamplerExtendMode::ClampToBorder as i32,3);}
 #[test] fn lifecycle(){let mut s=VkSamplerObj::new();assert!(!s.is_initialized());
  s.set_handle(9,Default::default());assert_eq!(s.vk_handle(),9);assert_eq!(s.free(),Some(9));}}
