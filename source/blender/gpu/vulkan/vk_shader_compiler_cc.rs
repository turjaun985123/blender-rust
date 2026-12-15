//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_shader_compiler.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_shader_compiler.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 472;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: shaderc/SPIRV-Tools calls modelled; cache dir, sidecar, OpString injection and line-directive patching implemented on data";

use std::collections::HashMap;
use std::path::{Path,PathBuf};
pub const SPIRV_MAGIC:u32=0x0723_0203;
pub const OP_STRING:u32=7; pub const OP_SOURCE:u32=3; pub const OP_NAME:u32=5;
#[derive(Clone,Debug,Default)] pub struct SpirvSidecar{pub spirv_size:u64,pub source_hash:String,
  pub glsl_version:u32,pub use_ray_query:bool}
impl SpirvSidecar{
  pub fn serialize(&self)->String{format!("size={}\nhash={}\nglsl={}\nray_query={}\n",
    self.spirv_size,self.source_hash,self.glsl_version,self.use_ray_query as u8)}
  pub fn parse(text:&str)->Option<Self>{let mut s=Self::default();
    for line in text.lines(){let(k,v)=line.split_once('=')?;
      match k{"size"=>s.spirv_size=v.parse().ok()?,"hash"=>s.source_hash=v.into(),
        "glsl"=>s.glsl_version=v.parse().ok()?,"ray_query"=>s.use_ray_query=v=="1",_=>{}}}
    Some(s)} }
pub fn cache_dir(tmp_dir:&Path)->PathBuf{tmp_dir.join("vk-spirv-cache")}
pub fn spirv_path(cache:&Path,hash:&str)->PathBuf{cache.join(format!("{}.spv",hash))}
pub fn patch_line_directives(source:&str)->String{
  // shaderc wants `#line <n>` without quoted filenames in some paths; keep
  // the number, drop the quoted name, preserve line count.
  source.lines().map(|l|{
    if let Some(rest)=l.strip_prefix("#line "){
      let num:String=rest.chars().take_while(|c|c.is_ascii_digit()).collect();
      if !num.is_empty(){return format!("#line {}",num);}}
    l.to_string()}).collect::<Vec<_>>().join("\n") }
pub fn inject_op_string(spirv:&[u32],text:&str)->Vec<u32>{
  if spirv.len()<5||spirv[0]!=SPIRV_MAGIC{return spirv.to_vec();}
  let bytes=text.as_bytes();let words=(bytes.len()+4)/4; // NUL-terminated, padded
  let mut out=Vec::with_capacity(spirv.len()+words+1);
  out.extend_from_slice(&spirv[..5]);
  out.push(((words as u32+1)<<16)|OP_STRING);
  for i in 0..words{let mut w=0u32;for j in 0..4{
    let idx=i*4+j;if idx<bytes.len(){w|=(bytes[idx]as u32)<<(j*8);}}out.push(w);}
  out.extend_from_slice(&spirv[5..]);out }
pub fn validate_spirv(words:&[u32])->Result<(),String>{
  if words.len()<5{return Err("truncated SPIR-V header".into());}
  if words[0]!=SPIRV_MAGIC{return Err("bad SPIR-V magic".into());}
  if words[3]==0{return Err("bound is zero".into());}
  let mut i=5;while i<words.len(){let len=(words[i]>>16)as usize;
    if len==0{return Err(format!("zero-length instruction at {}",i));}
    i+=len;}
  if i!=words.len(){return Err("instruction stream overruns module".into());}
  Ok(()) }
#[derive(Clone,Debug)] pub struct CacheEntry{pub spirv:Vec<u32>,pub sidecar:SpirvSidecar,pub last_used:u64}
#[derive(Default)] pub struct SpirvCache{entries:HashMap<String,CacheEntry>,clock:u64}
impl SpirvCache{
  pub fn get(&mut self,hash:&str)->Option<Vec<u32>>{self.clock+=1;let c=self.clock;
    self.entries.get_mut(hash).map(|e|{e.last_used=c;e.spirv.clone()})}
  pub fn put(&mut self,hash:&str,spirv:Vec<u32>,glsl_version:u32,use_ray_query:bool){
    self.clock+=1;let sidecar=SpirvSidecar{spirv_size:(spirv.len()*4)as u64,
      source_hash:hash.into(),glsl_version,use_ray_query};
    self.entries.insert(hash.into(),CacheEntry{spirv,sidecar,last_used:self.clock});}
  pub fn clear_old(&mut self,now:u64,max_age:u64)->usize{
    let before=self.entries.len();
    self.entries.retain(|_,e|now.saturating_sub(e.last_used)<=max_age);
    before-self.entries.len()}
  pub fn len(&self)->usize{self.entries.len()} }
#[derive(Clone,Debug)] pub struct Module{pub combined_sources:String,pub sources_hash:String,
  pub spirv_binary:Vec<u32>,pub is_ready:bool,pub log:String}
pub fn compile_module<F>(shader_name:&str,stage_name:&str,module:&mut Module,
    cache:&mut SpirvCache,glsl_version:u32,use_ray_query:bool,mut frontend:F)->bool
  where F:FnMut(&str)->Result<Vec<u32>,String>{
  let full_name=format!("{}_{}",shader_name,stage_name);
  let hash_extra=format!("op_string:{}",full_name);
  let _=hash_extra;
  if let Some(words)=cache.get(&module.sources_hash){
    module.spirv_binary=words;module.is_ready=true;return true;}
  let patched=patch_line_directives(&module.combined_sources);
  match frontend(&patched){
    Ok(words)=>{
      let words=inject_op_string(&words,&full_name);
      if let Err(e)=validate_spirv(&words){module.log=e;module.is_ready=true;return false;}
      cache.put(&module.sources_hash,words.clone(),glsl_version,use_ray_query);
      module.spirv_binary=words;module.is_ready=true;true}
    Err(e)=>{module.log=e;module.is_ready=true;false} } }
pub fn glsl_patch_version(use_ray_query:bool)->u32{if use_ray_query{460}else{450}}
#[cfg(test)] mod tests{use super::*;
 fn fake_spirv()->Vec<u32>{vec![SPIRV_MAGIC,0x0001_0600,0,10,0,(1<<16)|14]}
 #[test] fn compile_caches(){let mut cache=SpirvCache::default();
  let mut m=Module{combined_sources:"#line 3 \"a.glsl\"\nvoid main(){}".into(),
    sources_hash:"h1".into(),spirv_binary:vec![],is_ready:false,log:String::new()};
  assert!(compile_module("draw","vertex",&mut m,&mut cache,450,false,|_|Ok(fake_spirv())));
  assert!(validate_spirv(&m.spirv_binary).is_ok());
  let mut m2=Module{combined_sources:String::new(),sources_hash:"h1".into(),
    spirv_binary:vec![],is_ready:false,log:String::new()};
  assert!(compile_module("draw","vertex",&mut m2,&mut cache,450,false,
    |_|Err("must not run".into())));
  assert_eq!(m2.spirv_binary,m.spirv_binary);}
 #[test] fn sidecar_roundtrip(){let s=SpirvSidecar{spirv_size:64,source_hash:"ab".into(),
   glsl_version:460,use_ray_query:true};
   let p=SpirvSidecar::parse(&s.serialize()).unwrap();
   assert_eq!(p.spirv_size,64);assert!(p.use_ray_query);}
 #[test] fn clear_old_evicts(){let mut c=SpirvCache::default();
   c.put("a",fake_spirv(),450,false);assert_eq!(c.clear_old(1000,10),1);}}
