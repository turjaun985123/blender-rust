//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_shader_interface.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_shader_interface.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 501;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: ShaderCreateInfo resource walk modelled with local resource records";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum BindType{UniformBuffer,StorageBuffer,Sampler,
  Image,AccelerationStructure,InputAttachment}
impl BindType{pub fn access_mask(&self,write:bool)->u32{match self{
  BindType::UniformBuffer=>0x0000_0010, // VK_ACCESS_UNIFORM_READ_BIT
  BindType::StorageBuffer=>if write{0x40}else{0x20},
  BindType::Sampler=>0x20,BindType::Image=>if write{0x40}else{0x20},
  BindType::AccelerationStructure=>0x0020_0000,
  BindType::InputAttachment=>0x10}}}
#[derive(Clone,Debug)] pub struct Resource{pub name:String,pub bind_type:BindType,
  pub binding:i32,pub array_size:u32,pub stage_flags:u32,pub write:bool,pub is_arrayed:bool}
#[derive(Clone,Debug)] pub struct BindingInfo{pub name:String,pub bind_type:BindType,
  pub binding:i32,pub set:u32,pub descriptor_type:u32,pub count:u32,
  pub stage_flags:u32,pub access_mask:u32,pub arrayed:bool}
pub fn descriptor_type(t:BindType)->u32{match t{BindType::UniformBuffer=>6,
  BindType::StorageBuffer=>7,BindType::Sampler=>1,BindType::Image=>3,
  BindType::AccelerationStructure=>1000150000,BindType::InputAttachment=>10}}
#[derive(Clone,Debug,Default)] pub struct Interface{pub bindings:Vec<BindingInfo>,
  pub push_constant_size:u32,pub push_constant_stages:u32,
  pub builtin_uniform_locations:Vec<(u32,i32)>,pub builtin_block_bindings:Vec<(u32,i32)>}
pub struct InitContext{pub next_binding:u32,pub supports_local_read:bool}
impl Interface{
  pub fn init(resources:&[Resource],push_constants:&[(String,u32,u32)],
      supports_local_read:bool)->Self{
    let mut ctx=InitContext{next_binding:0,supports_local_read};
    let mut iface=Interface::default();
    iface.compute_resource_counts(resources,&mut ctx);
    iface.populate_resource_bindings(resources,&mut ctx);
    for(_,size,stages)in push_constants{
      iface.push_constant_size+=size;iface.push_constant_stages|=stages;}
    iface }
  fn compute_resource_counts(&mut self,resources:&[Resource],ctx:&mut InitContext){
    ctx.next_binding=resources.iter().map(|r|(r.binding.max(0)as u32)+r.array_size.max(1))
      .max().unwrap_or(0); }
  fn populate_resource_bindings(&mut self,resources:&[Resource],ctx:&InitContext){
    for r in resources{
      let bind_type=if r.bind_type==BindType::InputAttachment&&ctx.supports_local_read{
        BindType::InputAttachment}else{r.bind_type};
      self.bindings.push(BindingInfo{name:r.name.clone(),bind_type,
        binding:r.binding,set:0,descriptor_type:descriptor_type(bind_type),
        count:r.array_size.max(1),stage_flags:r.stage_flags,
        access_mask:bind_type.access_mask(r.write),arrayed:r.is_arrayed});}
    self.bindings.sort_by_key(|b|b.binding); }
  pub fn populate_builtins(&mut self,uniform_names:&[&str],block_names:&[&str]){
    for(i,name)in uniform_names.iter().enumerate(){
      let loc=self.bindings.iter().find(|b|&b.name==name).map(|b|b.binding).unwrap_or(-1);
      self.builtin_uniform_locations.push((i as u32,loc));}
    for(i,name)in block_names.iter().enumerate(){
      let loc=self.bindings.iter().find(|b|&b.name==name).map(|b|b.binding).unwrap_or(-1);
      self.builtin_block_bindings.push((i as u32,loc));} }
  pub fn binding_for(&self,name:&str)->Option<&BindingInfo>{
    self.bindings.iter().find(|b|b.name==name)}
  pub fn descriptor_set_layout_bindings(&self)->Vec<(u32,u32,u32,u32)>{
    self.bindings.iter().map(|b|(b.binding as u32,b.descriptor_type,b.count,b.stage_flags)).collect()} }
#[cfg(test)] mod tests{use super::*;
 fn res(name:&str,t:BindType,b:i32)->Resource{Resource{name:name.into(),bind_type:t,binding:b,
   array_size:1,stage_flags:0x10,write:false,is_arrayed:false}}
 #[test] fn init_sorts_and_types(){let i=Interface::init(&[
   res("tex",BindType::Sampler,2),res("ubo",BindType::UniformBuffer,0)],
   &[("pc".into(),16,1)],false);
   assert_eq!(i.bindings[0].name,"ubo");assert_eq!(i.bindings[0].descriptor_type,6);
   assert_eq!(i.push_constant_size,16);
   assert_eq!(i.descriptor_set_layout_bindings().len(),2);}
 #[test] fn builtins_resolve(){let mut i=Interface::init(
   &[res("ModelMatrix",BindType::UniformBuffer,4)],&[],false);
   i.populate_builtins(&["ModelMatrix","Missing"],&[]);
   assert_eq!(i.builtin_uniform_locations,vec![(0,4),(1,-1)]);}}
