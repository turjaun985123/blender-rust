//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_shader_module.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_shader_module.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 96;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Stage{Vertex,Geometry,Fragment,Compute}
impl Stage{pub fn name(&self)->&'static str{match self{Stage::Vertex=>"vertex",
  Stage::Geometry=>"geometry",Stage::Fragment=>"fragment",Stage::Compute=>"compute"}}
  pub fn shaderc_kind(&self)->i32{match self{Stage::Vertex=>0,Stage::Fragment=>1,
  Stage::Compute=>2,Stage::Geometry=>3}}}
#[derive(Clone,Debug,Default)] pub struct CompilationResult{pub words:Vec<u32>,pub errors:String,pub success:bool}
#[derive(Clone,Debug)] pub struct VkShaderModule{
  pub original_sources:String,pub combined_sources:String,pub sources_hash:String,
  pub vk_shader_module:u64,pub compilation_result:CompilationResult,
  pub spirv_binary:Vec<u32>,pub is_ready:bool,pub name:String }
impl Default for VkShaderModule{fn default()->Self{Self{original_sources:String::new(),
  combined_sources:String::new(),sources_hash:String::new(),vk_shader_module:0,
  compilation_result:Default::default(),spirv_binary:vec![],is_ready:true,name:String::new()}}}
impl VkShaderModule{
  pub fn new()->Self{Self::default()}
  pub fn set_sources(&mut self,original:&str,combined:&str){self.original_sources=original.into();
    self.combined_sources=combined.into();self.is_ready=false;}
  pub fn build_sources_hash(&mut self,extra:&str){
    // FNV-1a over combined sources plus caller-supplied distinguishing data.
    let mut h:u64=0xcbf2_9ce4_8422_2325;
    for b in self.combined_sources.bytes().chain(extra.bytes()){
      h^=b as u64;h=h.wrapping_mul(0x0000_0100_0000_01b3);}
    self.sources_hash=format!("{:016x}",h);}
  pub fn finalize(&mut self,name:&str,next_handle:u64)->bool{
    self.name=name.into();
    if !self.spirv_binary.is_empty()||self.compilation_result.success{
      if self.spirv_binary.is_empty(){self.spirv_binary=self.compilation_result.words.clone();}
      self.vk_shader_module=next_handle;}
    self.is_ready=true;self.vk_shader_module!=0}
  pub fn clear_sources_after_finalize(&mut self){self.original_sources.clear();
    self.combined_sources.clear();self.compilation_result=Default::default();}
  pub fn discard_handle(&mut self)->Option<u64>{let h=self.vk_shader_module;
    self.vk_shader_module=0;if h==0{None}else{Some(h)}} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn hash_depends_on_extra(){let mut m=VkShaderModule::new();
  m.set_sources("a","void main(){}");m.build_sources_hash("op_string:x_vertex");
  let h1=m.sources_hash.clone();m.build_sources_hash("op_string:y_vertex");
  assert_ne!(h1,m.sources_hash);assert_eq!(h1.len(),16);}
 #[test] fn finalize_flow(){let mut m=VkShaderModule::new();m.set_sources("a","b");
  assert!(!m.is_ready);m.spirv_binary=vec![0x0723_0203];
  assert!(m.finalize("s_vertex",77));assert!(m.is_ready);
  m.clear_sources_after_finalize();assert!(m.combined_sources.is_empty());
  assert_eq!(m.discard_handle(),Some(77));}}
