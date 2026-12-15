//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_ray_tracing.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_ray_tracing.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 533;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: vkCmdBuildAccelerationStructuresKHR/render-graph submission and VMA allocation modelled as state transitions only";

pub type VkDeviceAddress=u64;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum BuildMode{Build,Update}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum GeometryKind{Triangles,Aabbs,Instances}
#[derive(Clone,Debug)] pub struct GeometryDesc{pub kind:GeometryKind,pub vertex_format:u32,pub vertex_stride:u64,
  pub max_vertex:u32,pub index_type:u32,pub index_count:u32,pub opaque:bool}
impl GeometryDesc{pub fn primitive_count(&self)->u32{match self.kind{GeometryKind::Triangles=>self.index_count/3,_=>self.index_count}}}
#[derive(Clone,Debug,Default)] pub struct BuildSizes{pub acceleration_structure_size:u64,pub update_scratch_size:u64,pub build_scratch_size:u64}
pub fn estimate_build_sizes(geometries:&[GeometryDesc],instances:u32)->BuildSizes{
  let prims:u64=geometries.iter().map(|g|g.primitive_count() as u64).sum::<u64>()+instances as u64;
  // Stand-in sizing: fixed node overhead plus per-primitive storage, 256-byte aligned.
  let raw=4096+prims*128; let aligned=(raw+255)&!255;
  BuildSizes{acceleration_structure_size:aligned,update_scratch_size:aligned/2,build_scratch_size:aligned} }
#[derive(Clone,Debug)] pub struct InstanceRecord{pub transform:[f32;12],pub custom_index:u32,pub mask:u8,pub blas_address:VkDeviceAddress}
impl InstanceRecord{pub fn to_bytes(&self)->[u8;64]{let mut b=[0u8;64];
  for(i,v)in self.transform.iter().enumerate(){b[i*4..i*4+4].copy_from_slice(&v.to_le_bytes());}
  let packed=(self.custom_index&0x00ff_ffff)|((self.mask as u32)<<24);
  b[48..52].copy_from_slice(&packed.to_le_bytes());
  b[56..64].copy_from_slice(&self.blas_address.to_le_bytes());b}}
#[derive(Clone,Debug,PartialEq,Eq)] pub enum AsState{Empty,Dirty,Built,Discarded}
#[derive(Clone,Debug)] pub struct AccelerationStructure{pub name:String,pub handle:u64,pub address:VkDeviceAddress,
  pub buffer_size:u64,pub state:AsState,pub geometries:Vec<GeometryDesc>,pub instances:Vec<InstanceRecord>,
  pub scratch_size:u64,pub bound_slot:Option<i32>,pub discard_pending:Vec<u64>}
impl AccelerationStructure{
  pub fn new(name:&str)->Self{Self{name:name.into(),handle:0,address:0,buffer_size:0,state:AsState::Empty,
    geometries:vec![],instances:vec![],scratch_size:0,bound_slot:None,discard_pending:vec![]}}
  pub fn add_geometry(&mut self,g:GeometryDesc){self.geometries.push(g);self.state=AsState::Dirty;}
  pub fn add_instance(&mut self,r:InstanceRecord)->u32{self.instances.push(r);self.state=AsState::Dirty;(self.instances.len()-1)as u32}
  pub fn update_instance(&mut self,id:u32,transform:[f32;12],mask:u8)->bool{
    match self.instances.get_mut(id as usize){Some(r)=>{r.transform=transform;r.mask=mask;
      if self.state==AsState::Built{self.state=AsState::Dirty;}true}None=>false}}
  pub fn instances_buffer_size(&self)->usize{self.instances.len()*64}
  pub fn serialize_instances(&self)->Vec<u8>{self.instances.iter().flat_map(|r|r.to_bytes()).collect()}
  pub fn build(&mut self,mode:BuildMode)->BuildSizes{
    let sizes=estimate_build_sizes(&self.geometries,self.instances.len() as u32);
    if self.handle!=0 && mode==BuildMode::Build{self.discard_pending.push(self.handle);}
    if mode==BuildMode::Build||self.handle==0{self.handle=0xA500_0000+self.buffer_size+self.instances.len() as u64;
      self.address=0x4000_0000+self.handle;}
    self.buffer_size=sizes.acceleration_structure_size;
    self.scratch_size=match mode{BuildMode::Build=>sizes.build_scratch_size,BuildMode::Update=>sizes.update_scratch_size};
    self.state=AsState::Built; sizes}
  pub fn bind(&mut self,slot:i32){assert_eq!(self.state,AsState::Built);self.bound_slot=Some(slot);}
  pub fn destroy(&mut self){if self.handle!=0{self.discard_pending.push(self.handle);}
    self.handle=0;self.address=0;self.state=AsState::Discarded;self.bound_slot=None;} }
pub fn vertex_format_is_supported(format:u32)->bool{matches!(format,100|101|102|103)} // R32/R64 float family stand-ins
#[cfg(test)] mod tests{use super::*;
 #[test] fn build_and_serialize(){let mut a=AccelerationStructure::new("tlas");
  a.add_instance(InstanceRecord{transform:[0.;12],custom_index:3,mask:0xff,blas_address:0x99});
  assert_eq!(a.instances_buffer_size(),64);assert_eq!(a.serialize_instances().len(),64);
  let s=a.build(BuildMode::Build);assert!(s.acceleration_structure_size%256==0);
  a.bind(2);assert_eq!(a.bound_slot,Some(2));a.destroy();assert_eq!(a.state,AsState::Discarded);}
 #[test] fn triangles_primitives(){let g=GeometryDesc{kind:GeometryKind::Triangles,vertex_format:100,
  vertex_stride:12,max_vertex:8,index_type:1,index_count:9,opaque:true};assert_eq!(g.primitive_count(),3);}}
