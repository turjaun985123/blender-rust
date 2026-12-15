//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_shader_module.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_shader_module.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 66;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: vkCreateShaderModule/vkDestroyShaderModule via handle stand-in; hash is FNV-1a stand-in for upstream hasher";

pub fn hash_sources(combined:&str,extra:&str)->String{
  let mut h1:u64=0xcbf2_9ce4_8422_2325;let mut h2:u64=0x8422_2325_cbf2_9ce4;
  for (i,b) in combined.bytes().chain(extra.bytes()).enumerate(){
    h1^=b as u64;h1=h1.wrapping_mul(0x0000_0100_0000_01b3);
    h2=h2.wrapping_add((b as u64)<<((i%8)*8));h2=h2.rotate_left(13).wrapping_mul(0x9e37_79b1);}
  format!("{:016x}{:016x}",h1,h2) }
#[derive(Clone,Debug,Default)] pub struct ShaderModule{pub original_sources:String,
  pub combined_sources:String,pub sources_hash:String,pub vk_shader_module:u64,
  pub spirv_binary:Vec<u32>,pub compilation_words:Vec<u32>,pub compilation_ok:bool,
  pub is_ready:bool,pub debug_name:String}
impl ShaderModule{
  pub fn new()->Self{Self{is_ready:true,..Default::default()}}
  pub fn build_sources_hash(&mut self,extra:&str){
    self.sources_hash=hash_sources(&self.combined_sources,extra);}
  pub fn finalize(&mut self,name:&str,next_handle:u64)->bool{
    self.debug_name=name.into();
    let words=if !self.spirv_binary.is_empty(){self.spirv_binary.clone()}
      else if self.compilation_ok{self.compilation_words.clone()}else{vec![]};
    if !words.is_empty()&&words[0]==0x0723_0203{
      self.spirv_binary=words;self.vk_shader_module=next_handle;}
    self.is_ready=true;self.vk_shader_module!=0}
  pub fn destroy(&mut self,device_alive:bool,discard:&mut Vec<u64>){
    if self.vk_shader_module!=0&&device_alive{discard.push(self.vk_shader_module);}
    self.vk_shader_module=0;} }
pub const SPIRV_MAGIC:u32=0x0723_0203;
pub fn validate_spirv_header(words:&[u32])->bool{
  words.len()>=5&&words[0]==SPIRV_MAGIC&&words[3]!=0 }
#[cfg(test)] mod tests{use super::*;
 #[test] fn finalize_requires_magic(){let mut m=ShaderModule::new();
  m.compilation_ok=true;m.compilation_words=vec![1,2,3];
  assert!(!m.finalize("x",5));
  m.compilation_words=vec![SPIRV_MAGIC,0x0001_0600,0,10,0];
  assert!(m.finalize("x",5));let mut d=vec![];m.destroy(true,&mut d);
  assert_eq!(d,vec![5]);}
 #[test] fn hash_stable(){assert_eq!(hash_sources("abc","e"),hash_sources("abc","e"));
  assert_ne!(hash_sources("abc","e"),hash_sources("abd","e"));}
}
