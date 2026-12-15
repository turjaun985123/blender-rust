//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_sampler.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_sampler.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 91;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: vkCreateSampler/vkDestroySampler modelled by handle allocation counter";

pub mod vk{pub const FILTER_NEAREST:u32=0;pub const FILTER_LINEAR:u32=1;
  pub const MIPMAP_NEAREST:u32=0;pub const MIPMAP_LINEAR:u32=1;
  pub const ADDRESS_REPEAT:u32=0;pub const ADDRESS_MIRRORED_REPEAT:u32=1;
  pub const ADDRESS_CLAMP_TO_EDGE:u32=2;pub const ADDRESS_CLAMP_TO_BORDER:u32=3;
  pub const COMPARE_LESS_OR_EQUAL:u32=3;}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Extend{Extend,Repeat,MirroredRepeat,ClampToBorder}
pub fn to_vk_sampler_address_mode(e:Extend)->u32{match e{
  Extend::Repeat=>vk::ADDRESS_REPEAT,Extend::MirroredRepeat=>vk::ADDRESS_MIRRORED_REPEAT,
  Extend::Extend=>vk::ADDRESS_CLAMP_TO_EDGE,Extend::ClampToBorder=>vk::ADDRESS_CLAMP_TO_BORDER}}
pub mod filtering{pub const LINEAR:u32=1;pub const MIPMAP:u32=2;
  pub const ANISOTROPIC_ENABLE:u32=(2<<2)|(3<<2)|(4<<2)|(5<<2);
  pub fn samples(f:u32)->f32{match f&ANISOTROPIC_ENABLE{8=>2.,12=>4.,16=>8.,20=>16.,_=>1.}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum StateKind{Parameters,CustomCompare,CustomIcon,Internal}
#[derive(Clone,Copy,Debug)] pub struct SamplerState{pub kind:StateKind,pub filtering:u32,
  pub extend_x:Extend,pub extend_yz:Extend}
#[derive(Clone,Copy,Debug)] pub struct DeviceCaps{pub sampler_anisotropy:bool,pub max_sampler_anisotropy:f32}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct SamplerCreateInfo{pub mag_filter:u32,pub min_filter:u32,
  pub mipmap_mode:u32,pub address_u:u32,pub address_v:u32,pub address_w:u32,
  pub anisotropy_enable:bool,pub max_anisotropy:f32,pub compare_enable:bool,pub compare_op:u32,
  pub min_lod:f32,pub max_lod:f32}
pub fn build_create_info(state:&SamplerState,caps:&DeviceCaps)->SamplerCreateInfo{
  assert_ne!(state.kind,StateKind::Internal);
  let mut info=SamplerCreateInfo{mag_filter:vk::FILTER_NEAREST,min_filter:vk::FILTER_NEAREST,
    mipmap_mode:vk::MIPMAP_NEAREST,address_u:to_vk_sampler_address_mode(state.extend_x),
    address_v:to_vk_sampler_address_mode(state.extend_yz),
    address_w:to_vk_sampler_address_mode(state.extend_yz),anisotropy_enable:false,
    max_anisotropy:1.,compare_enable:false,compare_op:0,min_lod:0.,max_lod:0.};
  match state.kind{
    StateKind::Parameters=>{
      if state.filtering&filtering::LINEAR!=0{info.mag_filter=vk::FILTER_LINEAR;info.min_filter=vk::FILTER_LINEAR;}
      if state.filtering&filtering::MIPMAP!=0{info.mipmap_mode=vk::MIPMAP_LINEAR;info.max_lod=1000.;}
      if state.filtering&filtering::MIPMAP!=0 && state.filtering&filtering::ANISOTROPIC_ENABLE!=0
        && caps.sampler_anisotropy{
        info.anisotropy_enable=true;
        info.max_anisotropy=filtering::samples(state.filtering).min(caps.max_sampler_anisotropy);}}
    StateKind::CustomIcon=>{info.mag_filter=vk::FILTER_LINEAR;info.min_filter=vk::FILTER_LINEAR;
      info.mipmap_mode=vk::MIPMAP_NEAREST;info.max_lod=1.;}
    StateKind::CustomCompare=>{info.mag_filter=vk::FILTER_LINEAR;info.min_filter=vk::FILTER_LINEAR;
      info.compare_enable=true;info.compare_op=vk::COMPARE_LESS_OR_EQUAL;}
    StateKind::Internal=>unreachable!() }
  info }
#[derive(Debug,Default)] pub struct Sampler{handle:u64,pub info:Option<SamplerCreateInfo>,pub label:String}
impl Sampler{
  pub fn create(&mut self,state:&SamplerState,caps:&DeviceCaps,next_handle:u64,label:&str){
    assert_eq!(self.handle,0);self.info=Some(build_create_info(state,caps));
    self.handle=next_handle;self.label=label.into();}
  pub fn free(&mut self,device_alive:bool)->Option<u64>{let h=self.handle;self.handle=0;self.info=None;
    if h!=0&&device_alive{Some(h)}else{None}}
  pub fn is_initialized(&self)->bool{self.handle!=0} }
#[cfg(test)] mod tests{use super::*;
 fn caps()->DeviceCaps{DeviceCaps{sampler_anisotropy:true,max_sampler_anisotropy:8.}}
 #[test] fn anisotropic_clamped(){let s=SamplerState{kind:StateKind::Parameters,
   filtering:filtering::LINEAR|filtering::MIPMAP|(5<<2),extend_x:Extend::Repeat,extend_yz:Extend::Extend};
   let i=build_create_info(&s,&caps());assert!(i.anisotropy_enable);assert_eq!(i.max_anisotropy,8.);
   assert_eq!(i.max_lod,1000.);assert_eq!(i.address_u,vk::ADDRESS_REPEAT);}
 #[test] fn compare_sampler(){let s=SamplerState{kind:StateKind::CustomCompare,filtering:0,
   extend_x:Extend::Extend,extend_yz:Extend::Extend};let i=build_create_info(&s,&caps());
   assert!(i.compare_enable);assert_eq!(i.compare_op,3);}}
