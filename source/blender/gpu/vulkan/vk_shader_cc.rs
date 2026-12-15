//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_shader.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_shader.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1485;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GLSL codegen for resources/interfaces/layouts implemented; vkCreateGraphicsPipelines/ComputePipelines and descriptor-set layout creation modelled as cached handle allocation";

use std::collections::HashMap;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum Stage{Vertex,Geometry,Fragment,Compute}
impl Stage{pub fn name(&self)->&'static str{match self{Stage::Vertex=>"vertex",
  Stage::Geometry=>"geometry",Stage::Fragment=>"fragment",Stage::Compute=>"compute"}}
  pub fn stage_flag(&self)->u32{match self{Stage::Vertex=>0x1,Stage::Geometry=>0x8,
  Stage::Fragment=>0x10,Stage::Compute=>0x20}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ResourceKind{UniformBuffer,StorageBuffer,
  Sampler,Image,AccelerationStructure,InputAttachment,PushConstant}
#[derive(Clone,Debug)] pub struct Resource{pub kind:ResourceKind,pub name:String,pub binding:i32,
  pub array_size:u32,pub type_name:String,pub write:bool}
#[derive(Clone,Debug)] pub struct InterfaceVar{pub name:String,pub type_name:String,pub location:i32}
#[derive(Clone,Debug,Default)] pub struct CreateInfo{pub name:String,pub is_compute:bool,
  pub use_ray_query:bool,pub resources:Vec<Resource>,pub vertex_inputs:Vec<InterfaceVar>,
  pub fragment_outputs:Vec<InterfaceVar>,pub stage_inputs:Vec<InterfaceVar>,
  pub stage_outputs:Vec<InterfaceVar>,pub compute_local_size:[u32;3],
  pub geometry_input:u32,pub geometry_output:u32,pub geometry_max_vertices:u32,
  pub builtins:u64}
pub mod builtins{pub const CLIP_DISTANCES:u64=1<<0;pub const LAYER:u64=1<<1;
  pub const POINT_SIZE:u64=1<<2;pub const FRAG_COORD:u64=1<<3;}
pub fn resources_declare(info:&CreateInfo)->String{
  let mut out=String::new();
  for r in &info.resources{
    let arr=if r.array_size>1{format!("[{}]",r.array_size)}else{String::new()};
    match r.kind{
      ResourceKind::UniformBuffer=>out+=&format!(
        "layout(set=0,binding={}) uniform {} {{ }} {};\n",r.binding,r.type_name,r.name),
      ResourceKind::StorageBuffer=>out+=&format!(
        "layout(set=0,binding={}) {} buffer {} {{ }} {};\n",r.binding,
        if r.write{""}else{"readonly"},r.type_name,r.name),
      ResourceKind::Sampler=>out+=&format!(
        "layout(set=0,binding={}) uniform {} {}{};\n",r.binding,r.type_name,r.name,arr),
      ResourceKind::Image=>out+=&format!(
        "layout(set=0,binding={}) uniform {} {}{};\n",r.binding,r.type_name,r.name,arr),
      ResourceKind::AccelerationStructure=>out+=&format!(
        "layout(set=0,binding={}) uniform accelerationStructureEXT {};\n",r.binding,r.name),
      ResourceKind::InputAttachment=>out+=&format!(
        "layout(set=0,binding={},input_attachment_index={}) uniform subpassInput {};\n",
        r.binding,r.binding,r.name),
      ResourceKind::PushConstant=>out+=&format!(
        "layout(push_constant) uniform {} {{ }} {};\n",r.type_name,r.name),}}
  out }
pub fn vertex_interface_declare(info:&CreateInfo)->String{
  info.vertex_inputs.iter().map(|v|format!("layout(location={}) in {} {};\n",
    v.location,v.type_name,v.name)).collect() }
pub fn fragment_interface_declare(info:&CreateInfo,uses_layer:bool)->String{
  let mut out:String=info.stage_inputs.iter().map(|v|format!(
    "layout(location={}) in {} {};\n",v.location,v.type_name,v.name)).collect();
  out+=&info.fragment_outputs.iter().map(|v|format!(
    "layout(location={}) out {} {};\n",v.location,v.type_name,v.name)).collect::<String>();
  if uses_layer{out+="layout(location=31) flat in int gpu_Layer;\n";}
  out }
pub fn geometry_interface_declare(info:&CreateInfo,has_matching_out:bool,has_matching_in:bool)->String{
  let in_suffix=if has_matching_out{"_in[]"}else{"[]"};
  let out_suffix=if has_matching_in{"_out"}else{""};
  let mut out=String::new();
  for v in &info.stage_inputs{out+=&format!("layout(location={}) in {} {}{};\n",
    v.location,v.type_name,v.name,in_suffix);}
  for v in &info.stage_outputs{out+=&format!("layout(location={}) out {} {}{};\n",
    v.location,v.type_name,v.name,out_suffix);}
  out }
pub fn primitive_name(topology:u32)->&'static str{match topology{
  0=>"points",1=>"lines",2=>"line_strip",3=>"triangles",4=>"triangle_strip",
  5=>"triangle_fan",10=>"lines_adjacency",11=>"line_strip_adjacency",
  12=>"triangles_adjacency",13=>"triangle_strip_adjacency",_=>"triangles"}}
pub fn geometry_layout_declare(info:&CreateInfo)->String{
  format!("layout({}) in;\nlayout({},max_vertices={}) out;\n",
    primitive_name(info.geometry_input),primitive_name(info.geometry_output),
    info.geometry_max_vertices) }
pub fn compute_layout_declare(info:&CreateInfo)->String{
  format!("layout(local_size_x={},local_size_y={},local_size_z={}) in;\n",
    info.compute_local_size[0].max(1),info.compute_local_size[1].max(1),
    info.compute_local_size[2].max(1)) }
pub fn workaround_geometry_shader_source(info:&CreateInfo,body:&str)->String{
  // Geometry stages get an injected pass-through main wrapper when the
  // create info declares no explicit geometry body.
  if body.contains("void main"){body.to_string()}
  else{format!("{}{}\nvoid main(){{}}\n",geometry_layout_declare(info),
    geometry_interface_declare(info,false,false))} }
#[derive(Clone,Debug,Default)] pub struct Module{pub sources:String,pub handle:u64,
  pub spirv:Vec<u32>,pub ready:bool}
#[derive(Clone,Debug,PartialEq,Eq,Hash)] pub struct PipelineKey{pub primitive:u32,
  pub vertex_input_key:i64,pub framebuffer_formats:Vec<u32>,pub specialization:Vec<u8>,
  pub depth_format:u32,pub stencil_format:u32}
#[derive(Debug)] pub struct Shader{pub name:String,pub info:Option<CreateInfo>,
  pub modules:HashMap<Stage,Module>,pub descriptor_set_layout:u64,pub pipeline_layout:u64,
  pub pipelines:HashMap<PipelineKey,u64>,pub compute_pipelines:HashMap<Vec<u8>,u64>,
  pub bound:bool,pub push_data:Vec<u8>,next_handle:u64,discard:Vec<u64>}
impl Shader{
  pub fn new(name:&str)->Self{Self{name:name.into(),info:None,modules:HashMap::new(),
    descriptor_set_layout:0,pipeline_layout:0,pipelines:HashMap::new(),
    compute_pipelines:HashMap::new(),bound:false,push_data:vec![],next_handle:1,discard:vec![]}}
  fn alloc(&mut self)->u64{let h=self.next_handle;self.next_handle+=1;h}
  pub fn init(&mut self,info:CreateInfo){self.info=Some(info);}
  pub fn build_shader_module(&mut self,stage:Stage,sources:&[&str]){
    let combined=sources.concat();
    self.modules.insert(stage,Module{sources:combined,handle:0,spirv:vec![],ready:false});}
  pub fn finalize_shader_module(&mut self,stage:Stage,spirv:Vec<u32>)->bool{
    if spirv.is_empty(){return false;}
    let h=self.alloc();
    if let Some(m)=self.modules.get_mut(&stage){m.spirv=spirv;m.handle=h;m.ready=true;true}
    else{false}}
  pub fn finalize(&mut self)->bool{
    let Some(info)=&self.info else{return false};
    if !info.resources.iter().all(|r|r.kind==ResourceKind::PushConstant)
      && !info.resources.is_empty(){self.descriptor_set_layout=self.alloc();}
    self.pipeline_layout=self.alloc();
    self.modules.values().all(|m|m.ready)||self.modules.is_empty() }
  pub fn ensure_graphics_pipeline(&mut self,key:PipelineKey)->u64{
    if let Some(h)=self.pipelines.get(&key){return *h;}
    let h=self.alloc();self.pipelines.insert(key,h);h}
  pub fn ensure_compute_pipeline(&mut self,specialization:&[u8])->u64{
    if let Some(h)=self.compute_pipelines.get(specialization){return *h;}
    let h=self.alloc();self.compute_pipelines.insert(specialization.to_vec(),h);h}
  pub fn warm_cache(&mut self,limit:i32,keys:&[PipelineKey])->usize{
    let n=if limit<0{keys.len()}else{(limit as usize).min(keys.len())};
    for k in &keys[..n]{self.ensure_graphics_pipeline(k.clone());}n}
  pub fn bind(&mut self){self.bound=true;}
  pub fn unbind(&mut self){self.bound=false;}
  pub fn uniform_float(&mut self,location:i32,data:&[f32]){
    let offset=(location.max(0)as usize)*4;let need=offset+data.len()*4;
    if self.push_data.len()<need{self.push_data.resize(need,0);}
    for(i,v)in data.iter().enumerate(){
      self.push_data[offset+i*4..offset+i*4+4].copy_from_slice(&v.to_le_bytes());}}
  pub fn uniform_int(&mut self,location:i32,data:&[i32]){
    let offset=(location.max(0)as usize)*4;let need=offset+data.len()*4;
    if self.push_data.len()<need{self.push_data.resize(need,0);}
    for(i,v)in data.iter().enumerate(){
      self.push_data[offset+i*4..offset+i*4+4].copy_from_slice(&v.to_le_bytes());}}
  pub fn destroy(&mut self){for(_,m)in self.modules.drain(){
      if m.handle!=0{self.discard.push(m.handle);}}
    for(_,h)in self.pipelines.drain(){self.discard.push(h);}
    if self.pipeline_layout!=0{self.discard.push(self.pipeline_layout);self.pipeline_layout=0;}
    if self.descriptor_set_layout!=0{self.discard.push(self.descriptor_set_layout);
      self.descriptor_set_layout=0;}}
  pub fn discarded(&self)->&[u64]{&self.discard} }
pub fn to_vk_primitive_topology(prim:u32)->u32{match prim{0=>0,1=>1,2=>2,3=>3,4=>4,5=>5,_=>3}}
#[cfg(test)] mod tests{use super::*;
 fn info()->CreateInfo{CreateInfo{name:"s".into(),resources:vec![
   Resource{kind:ResourceKind::Sampler,name:"tex".into(),binding:1,array_size:1,
     type_name:"sampler2D".into(),write:false}],
   vertex_inputs:vec![InterfaceVar{name:"pos".into(),type_name:"vec3".into(),location:0}],
   compute_local_size:[8,8,1],geometry_input:3,geometry_output:4,
   geometry_max_vertices:3,..Default::default()}}
 #[test] fn codegen(){let i=info();
  assert!(resources_declare(&i).contains("binding=1"));
  assert!(vertex_interface_declare(&i).contains("layout(location=0) in vec3 pos;"));
  assert!(compute_layout_declare(&i).contains("local_size_x=8"));
  assert!(geometry_layout_declare(&i).contains("max_vertices=3"));}
 #[test] fn pipeline_cache(){let mut s=Shader::new("s");s.init(info());
  s.build_shader_module(Stage::Vertex,&["void main(){}"]);
  assert!(s.finalize_shader_module(Stage::Vertex,vec![0x07230203]));
  assert!(s.finalize());assert_ne!(s.descriptor_set_layout,0);
  let k=PipelineKey{primitive:3,vertex_input_key:1,framebuffer_formats:vec![44],
    specialization:vec![],depth_format:126,stencil_format:0};
  let h=s.ensure_graphics_pipeline(k.clone());
  assert_eq!(s.ensure_graphics_pipeline(k),h);
  s.destroy();assert!(!s.discarded().is_empty());}}
