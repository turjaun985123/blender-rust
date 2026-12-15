//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_shader_interface.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_shader_interface.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 147;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)] pub enum VkBindType{
  UniformBuffer=0,StorageBuffer=1,Sampler=2,Image=3,AccelerationStructure=4,InputAttachment=5}
impl VkBindType{pub fn descriptor_type(&self)->u32{match self{
  VkBindType::UniformBuffer=>6,VkBindType::StorageBuffer=>7,VkBindType::Sampler=>1,
  VkBindType::Image=>3,VkBindType::AccelerationStructure=>1000150000,
  VkBindType::InputAttachment=>10}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ImageViewArrayed{DontCare,Arrayed,NonArrayed}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct DescriptorLocation{pub set:u32,pub binding:u32}
#[derive(Clone,Copy,Debug)] pub struct VkResourceBinding{pub bind_type:VkBindType,pub binding:i32,
  pub location:DescriptorLocation,pub arrayed:ImageViewArrayed,pub access_mask:u32}
impl Default for VkResourceBinding{fn default()->Self{Self{bind_type:VkBindType::UniformBuffer,
  binding:-1,location:Default::default(),arrayed:ImageViewArrayed::DontCare,access_mask:0}}}
#[derive(Clone,Debug)] pub struct ShaderInput{pub name:String,pub binding:i32,pub location:i32,
  pub bind_type:VkBindType,pub array_size:u32}
#[derive(Clone,Debug,Default)] pub struct PushConstantLayout{pub size:u32,pub stage_flags:u32}
#[derive(Clone,Debug,Default)] pub struct DescriptorSetLayoutInfo{
  pub bindings:Vec<(u32,u32,u32,u32)>} // binding, descriptor type, count, stage flags
#[derive(Clone,Debug,Default)] pub struct VkShaderInterface{
  pub inputs:Vec<ShaderInput>,pub resource_bindings:Vec<VkResourceBinding>,
  pub descriptor_set_layout_info:DescriptorSetLayoutInfo,
  pub push_constants_layout:PushConstantLayout,
  pub builtin_uniforms:Vec<(String,i32)>,pub builtin_blocks:Vec<(String,i32)> }
impl VkShaderInterface{
  pub fn new()->Self{Self::default()}
  pub fn uniform_get(&self,name:&str)->Option<&ShaderInput>{
    self.inputs.iter().find(|i|i.name==name&&i.bind_type==VkBindType::UniformBuffer)}
  pub fn attr_get(&self,name:&str)->Option<&ShaderInput>{
    self.inputs.iter().find(|i|i.name==name&&i.location>=0)}
  pub fn shader_input_get(&self,bind_type:VkBindType,binding:i32)->Option<&ShaderInput>{
    self.inputs.iter().find(|i|i.bind_type==bind_type&&i.binding==binding)}
  pub fn resource_binding_info(&self,input:&ShaderInput)->Option<&VkResourceBinding>{
    let idx=self.inputs.iter().position(|i|std::ptr::eq(i,input))?;
    self.resource_bindings.get(idx)}
  pub fn descriptor_set_location(&self,input:&ShaderInput)->Option<DescriptorLocation>{
    self.resource_binding_info(input).map(|b|b.location)}
  pub fn has_descriptor_set(&self)->bool{!self.descriptor_set_layout_info.bindings.is_empty()} }
pub fn builtin_uniform_name(index:u32)->Option<&'static str>{match index{
  0=>Some("ModelMatrix"),1=>Some("ModelMatrixInverse"),2=>Some("ViewMatrix"),
  3=>Some("ViewMatrixInverse"),4=>Some("ProjectionMatrix"),
  5=>Some("ProjectionMatrixInverse"),6=>Some("ModelViewMatrix"),
  7=>Some("ModelViewProjectionMatrix"),8=>Some("NormalMatrix"),
  9=>Some("ClipPlanes"),10=>Some("Viewport"),_=>None}}
pub fn builtin_uniform_block_name(index:u32)->Option<&'static str>{match index{
  0=>Some("globalsBlock"),1=>Some("viewBlock"),_=>None}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn bind_type_values(){assert_eq!(VkBindType::UniformBuffer as i32,0);
  assert_eq!(VkBindType::InputAttachment as i32,5);
  assert_eq!(VkBindType::StorageBuffer.descriptor_type(),7);}
 #[test] fn lookup(){let mut i=VkShaderInterface::new();
  i.inputs.push(ShaderInput{name:"tex".into(),binding:2,location:-1,
    bind_type:VkBindType::Sampler,array_size:1});
  i.resource_bindings.push(VkResourceBinding{bind_type:VkBindType::Sampler,binding:2,
    location:DescriptorLocation{set:0,binding:2},..Default::default()});
  let input=i.shader_input_get(VkBindType::Sampler,2).unwrap();
  assert_eq!(i.descriptor_set_location(input).unwrap().binding,2);}}
