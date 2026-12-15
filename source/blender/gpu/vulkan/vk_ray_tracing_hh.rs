//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_ray_tracing.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_ray_tracing.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 113;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live Vulkan AS handles/device addresses are local stand-ins; render-graph node omitted";

pub type VkAccelerationStructureKhr = u64;
pub type VkDeviceAddress = u64;
pub const VK_NULL_HANDLE: u64 = 0;
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Float4x4(pub [[f32;4];4]);
impl Float4x4 { pub fn identity()->Self{Self([[1.,0.,0.,0.],[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]])}
  pub fn transposed3x4(&self)->[f32;12]{let m=&self.0;[m[0][0],m[1][0],m[2][0],m[3][0],m[0][1],m[1][1],m[2][1],m[3][1],m[0][2],m[1][2],m[2][2],m[3][2]]} }
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct InstanceId(pub u32);
#[derive(Clone,Copy,Debug,PartialEq)] pub struct AccelerationStructureInstance {
  pub transform:[f32;12], pub custom_index:u32, pub mask:u8, pub shader_binding_table_record_offset:u32,
  pub flags:u32, pub blas_address:VkDeviceAddress }
impl AccelerationStructureInstance {
  pub fn packed_custom_index_mask(&self)->u32{(self.custom_index&0x00ff_ffff)|((self.mask as u32)<<24)}
  pub fn packed_offset_flags(&self)->u32{(self.shader_binding_table_record_offset&0x00ff_ffff)|((self.flags&0xff)<<24)} }
#[derive(Clone,Debug,Default)] pub struct VkBufferStandIn{pub handle:u64,pub size:u64,pub device_address:VkDeviceAddress}
#[derive(Clone,Debug)] pub struct BuildInfo{pub primitive_counts:Vec<u32>,pub update:bool,pub scratch_size:u64}
#[derive(Clone,Debug)] pub struct VkTopLevelAs{
  pub name:String, vk_acceleration_structure:VkAccelerationStructureKhr, vk_device_address:VkDeviceAddress,
  pub max_primitive_count:u32, pub buffer:VkBufferStandIn, pub build_info:BuildInfo,
  pub instances:Vec<AccelerationStructureInstance>, pub blas_per_instance:Vec<u64>,
  pub instances_buffer:VkBufferStandIn, pub is_dirty:bool, pub bound_slot:Option<i32> }
impl VkTopLevelAs{
  pub fn new(name:&str)->Self{Self{name:name.into(),vk_acceleration_structure:0,vk_device_address:0,max_primitive_count:0,
    buffer:Default::default(),build_info:BuildInfo{primitive_counts:vec![],update:false,scratch_size:0},
    instances:vec![],blas_per_instance:vec![],instances_buffer:Default::default(),is_dirty:true,bound_slot:None}}
  pub fn add_instance(&mut self,blas_address:VkDeviceAddress,mat:&Float4x4,custom_index:u32,mask:u8)->InstanceId{
    let id=InstanceId(self.instances.len() as u32);
    self.instances.push(AccelerationStructureInstance{transform:mat.transposed3x4(),custom_index,mask,
      shader_binding_table_record_offset:0,flags:0,blas_address});
    self.blas_per_instance.push(blas_address); self.is_dirty=true; id }
  pub fn update_instance(&mut self,id:InstanceId,mat:&Float4x4,mask:u8)->bool{
    match self.instances.get_mut(id.0 as usize){Some(i)=>{i.transform=mat.transposed3x4();i.mask=mask;self.is_dirty=true;true}None=>false}}
  pub fn build(&mut self){self.max_primitive_count=self.instances.len() as u32;
    self.build_info.primitive_counts=vec![self.max_primitive_count];
    self.instances_buffer.size=(self.instances.len()*64) as u64;
    if self.vk_acceleration_structure==0{self.vk_acceleration_structure=0xA500+self.max_primitive_count as u64;
      self.vk_device_address=0x1000_0000+self.instances_buffer.size;}
    self.is_dirty=false;}
  pub fn bind(&mut self,slot:i32){self.bound_slot=Some(slot);}
  pub fn vk_acceleration_structure(&self)->VkAccelerationStructureKhr{assert_ne!(self.vk_acceleration_structure,0);self.vk_acceleration_structure}
  pub fn vk_device_address(&self)->VkDeviceAddress{assert_ne!(self.vk_device_address,0);self.vk_device_address} }
#[derive(Clone,Debug)] pub struct VkBottomLevelAs{
  pub name:String, vk_acceleration_structure:VkAccelerationStructureKhr, vk_device_address:VkDeviceAddress,
  pub max_primitive_count_per_geometry:Vec<u32>, pub buffer:VkBufferStandIn, pub build_info:BuildInfo,
  pub geometries:Vec<(u64,u64,u32)> }
impl VkBottomLevelAs{
  pub fn new(name:&str)->Self{Self{name:name.into(),vk_acceleration_structure:0,vk_device_address:0,
    max_primitive_count_per_geometry:vec![],buffer:Default::default(),
    build_info:BuildInfo{primitive_counts:vec![],update:false,scratch_size:0},geometries:vec![]}}
  pub fn add_geometry(&mut self,index_buffer:u64,vertex_buffer:u64,index_len:u32){
    self.geometries.push((index_buffer,vertex_buffer,index_len));
    self.max_primitive_count_per_geometry.push(index_len/3);}
  pub fn build(&mut self){self.build_info.primitive_counts=self.max_primitive_count_per_geometry.clone();
    let tris:u32=self.max_primitive_count_per_geometry.iter().sum();
    self.buffer.size=(tris as u64)*64; self.vk_acceleration_structure=0xB500+tris as u64;
    self.vk_device_address=0x2000_0000+self.buffer.size;}
  pub fn vk_acceleration_structure(&self)->VkAccelerationStructureKhr{assert_ne!(self.vk_acceleration_structure,0);self.vk_acceleration_structure}
  pub fn vk_device_address(&self)->VkDeviceAddress{assert_ne!(self.vk_device_address,0);self.vk_device_address} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn tlas_instance_packing(){let mut t=VkTopLevelAs::new("t");let id=t.add_instance(0x1234,&Float4x4::identity(),7,0xff);
  assert_eq!(t.instances[0].packed_custom_index_mask(),0xff00_0007);t.build();assert!(!t.is_dirty);
  assert!(t.update_instance(id,&Float4x4::identity(),1));assert!(t.is_dirty);}
 #[test] fn blas_counts(){let mut b=VkBottomLevelAs::new("b");b.add_geometry(1,2,9);b.build();
  assert_eq!(b.max_primitive_count_per_geometry,vec![3]);assert_ne!(b.vk_device_address(),0);}}
