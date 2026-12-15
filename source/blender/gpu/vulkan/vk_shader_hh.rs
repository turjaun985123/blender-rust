//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_shader.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_shader.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 161;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: pipeline/descriptor handles are stand-ins; ShaderCreateInfo modelled locally";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Stage{Vertex,Geometry,Fragment,Compute}
#[derive(Clone,Debug,Default)] pub struct ShaderModule{pub sources:String,pub hash:String,
  pub handle:u64,pub spirv:Vec<u32>,pub is_ready:bool}
#[derive(Clone,Debug,Default)] pub struct PushConstants{pub data:Vec<u8>,pub layout_size:u32,
  pub stage_flags:u32,pub dirty:bool}
impl PushConstants{pub fn set_floats(&mut self,offset:usize,values:&[f32]){
    let need=offset+values.len()*4;if self.data.len()<need{self.data.resize(need,0);}
    for(i,v)in values.iter().enumerate(){
      self.data[offset+i*4..offset+i*4+4].copy_from_slice(&v.to_le_bytes());}
    self.dirty=true;}
  pub fn set_ints(&mut self,offset:usize,values:&[i32]){
    let need=offset+values.len()*4;if self.data.len()<need{self.data.resize(need,0);}
    for(i,v)in values.iter().enumerate(){
      self.data[offset+i*4..offset+i*4+4].copy_from_slice(&v.to_le_bytes());}
    self.dirty=true;}}
#[derive(Clone,Debug,Default)] pub struct CreateInfo{pub name:String,pub is_compute:bool,
  pub is_static:bool,pub use_ray_query:bool,pub resources:Vec<String>,
  pub vertex_inputs:Vec<String>,pub fragment_outputs:Vec<String>,
  pub compute_local_size:[u32;3],pub geometry_in:u32,pub geometry_out:u32,
  pub geometry_max_vertices:u32}
#[derive(Clone,Debug)] pub struct VkShader{pub name:String,pub context_id:u64,
  pub descriptor_set_layout:u64,pub pipeline_base:u64,pub pipeline_layout:u64,
  pub is_compute_shader:bool,pub is_static_shader:bool,pub has_precompiled_pipelines:bool,
  pub use_ray_query:bool,pub vertex_module:ShaderModule,pub geometry_module:ShaderModule,
  pub fragment_module:ShaderModule,pub compute_module:ShaderModule,
  pub push_constants:PushConstants,pub bound:bool,pub info:Option<CreateInfo>,
  pub graphics_pipelines:Vec<u64>,pub compute_pipeline:u64}
impl VkShader{
  pub fn new(name:&str)->Self{Self{name:name.into(),context_id:0,descriptor_set_layout:0,
    pipeline_base:0,pipeline_layout:0,is_compute_shader:false,is_static_shader:false,
    has_precompiled_pipelines:false,use_ray_query:false,
    vertex_module:Default::default(),geometry_module:Default::default(),
    fragment_module:Default::default(),compute_module:Default::default(),
    push_constants:Default::default(),bound:false,info:None,
    graphics_pipelines:vec![],compute_pipeline:0}}
  pub fn init(&mut self,info:CreateInfo,_codegen_only:bool){
    self.is_compute_shader=info.is_compute;self.is_static_shader=info.is_static;
    self.use_ray_query=info.use_ray_query;self.info=Some(info);}
  pub fn module_mut(&mut self,stage:Stage)->&mut ShaderModule{match stage{
    Stage::Vertex=>&mut self.vertex_module,Stage::Geometry=>&mut self.geometry_module,
    Stage::Fragment=>&mut self.fragment_module,Stage::Compute=>&mut self.compute_module}}
  pub fn has_descriptor_set(&self)->bool{self.descriptor_set_layout!=0}
  pub fn use_ray_query_get(&self)->bool{self.use_ray_query}
  pub fn bind(&mut self){self.bound=true;}
  pub fn unbind(&mut self){self.bound=false;}
  pub fn uniform_float(&mut self,location:i32,comp_len:i32,array_size:i32,data:&[f32]){
    let n=(comp_len.max(0)*array_size.max(0))as usize;
    self.push_constants.set_floats((location.max(0)as usize)*4,&data[..n.min(data.len())]);}
  pub fn uniform_int(&mut self,location:i32,comp_len:i32,array_size:i32,data:&[i32]){
    let n=(comp_len.max(0)*array_size.max(0))as usize;
    self.push_constants.set_ints((location.max(0)as usize)*4,&data[..n.min(data.len())]);} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn shader_state(){let mut s=VkShader::new("draw");
  s.init(CreateInfo{name:"draw".into(),use_ray_query:true,..Default::default()},false);
  assert!(s.use_ray_query_get());assert!(!s.has_descriptor_set());
  s.uniform_float(0,4,1,&[1.,2.,3.,4.]);assert_eq!(s.push_constants.data.len(),16);
  s.bind();assert!(s.bound);s.unbind();assert!(!s.bound);}}
