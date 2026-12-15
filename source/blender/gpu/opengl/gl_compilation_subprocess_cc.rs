// Rust conversion of upstream Blender `source/blender/gpu/opengl/gl_compilation_subprocess.cc` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal/OpenGL calls are
// recorded as actions instead of being issued. No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_compilation_subprocess.cc";
pub const ORIGINAL_LINES: u32 = 339;
pub const STATUS: &str = "written-partial: native GHOST context, shared memory/semaphores and glCompileShader/glGetProgramBinary recorded as actions; filesystem cache modelled in memory";

use std::collections::HashMap;
pub const SHARED_MEMORY_SIZE:usize=1024*1024*5;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum ShaderType{Compute,Graphics,GraphicsWithGeometryStage}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Stage{Vertex,Geometry,Fragment,Compute}
impl Stage{pub fn gl_enum_name(self)->&'static str{match self{Self::Vertex=>"GL_VERTEX_SHADER",Self::Geometry=>"GL_GEOMETRY_SHADER",Self::Fragment=>"GL_FRAGMENT_SHADER",Self::Compute=>"GL_COMPUTE_SHADER"}}}
pub fn stages_for(t:ShaderType)->Vec<Stage>{match t{ShaderType::Compute=>vec![Stage::Compute],ShaderType::Graphics=>vec![Stage::Vertex,Stage::Fragment],ShaderType::GraphicsWithGeometryStage=>vec![Stage::Vertex,Stage::Geometry,Stage::Fragment]}}
#[derive(Clone,Debug,PartialEq)]
pub enum Action{OpenSharedMemory{size:usize},CreateSemaphore(String),InitGhostContext,CreateShader(Stage),CompileShader(Stage),CreateProgram,AttachShader(Stage),LinkProgram,GetProgramBinary{size:usize},ValidateBinary,TouchCacheFile(String),WriteCacheFile(String),DeleteCacheFile(String),SignalEnd,LostParent}
pub fn hash_source(src:&str)->u64{ // FNV-1a stand-in for the upstream string hash.
    let mut h=0xcbf29ce484222325u64;for b in src.bytes(){h^=b as u64;h=h.wrapping_mul(0x100000001b3);}h}
pub fn hash_str_for_sources(sources:&[&str])->String{let mut s="_".to_string();for src in sources{s+=&format!("{}_",hash_source(src));}s}
#[derive(Clone,Debug,Default)]
pub struct SubprocessShader{pub stages:Vec<Stage>,pub linked:bool,pub binary:Vec<u8>,pub format:u32,pub actions:Vec<Action>}
impl SubprocessShader{
    pub fn compile(&mut self,shader_type:ShaderType,sources:&[&str])->Result<(),String>{
        let stages=stages_for(shader_type);
        if sources.len()!=stages.len(){return Err("stage/source count mismatch".into());}
        for (stage,src) in stages.iter().zip(sources){
            self.actions.push(Action::CreateShader(*stage));
            if src.trim().is_empty(){self.format=0;self.binary.clear();return Err(format!("empty {} source",stage.gl_enum_name()));}
            self.actions.push(Action::CompileShader(*stage));self.stages.push(*stage);}
        self.actions.push(Action::CreateProgram);
        for s in &self.stages{self.actions.push(Action::AttachShader(*s));}
        self.actions.push(Action::LinkProgram);self.linked=true;
        // Modelled program binary: concatenated sources, driver format tag.
        self.binary=sources.join("\0").into_bytes();self.format=1;
        if self.binary.len()>SHARED_MEMORY_SIZE-8{self.binary.clear();self.format=0;return Err("program binary too large for shared memory".into());}
        self.actions.push(Action::GetProgramBinary{size:self.binary.len()});Ok(())}
}
pub fn validate_binary(format:u32,data:&[u8])->bool{format!=0&&!data.is_empty()&&data.len()<=SHARED_MEMORY_SIZE-8}
#[derive(Clone,Debug,Default)]
pub struct CompilationSubprocess{pub name:String,pub cache:HashMap<String,(u32,Vec<u8>,u64)>,pub actions:Vec<Action>,pub clock:u64}
impl CompilationSubprocess{
    pub fn new(name:&str)->Self{let mut s=Self{name:name.into(),..Self::default()};
        s.actions.push(Action::OpenSharedMemory{size:SHARED_MEMORY_SIZE});
        for suffix in ["_START","_END","_CLOSE"]{s.actions.push(Action::CreateSemaphore(format!("{}{}",name,suffix)));}
        s.actions.push(Action::InitGhostContext);s}
    pub fn run_once(&mut self,shader_type:ShaderType,sources:&[&str])->Result<(u32,Vec<u8>),String>{
        self.clock+=1;let hash=hash_str_for_sources(sources);
        if let Some((fmt,data,_))=self.cache.get(&hash).cloned(){
            self.actions.push(Action::TouchCacheFile(hash.clone()));
            if validate_binary(fmt,&data){self.actions.push(Action::ValidateBinary);self.actions.push(Action::SignalEnd);return Ok((fmt,data));}
            self.cache.remove(&hash);self.actions.push(Action::DeleteCacheFile(hash.clone()));}
        let mut shader=SubprocessShader::default();
        shader.compile(shader_type,sources)?;
        self.actions.extend(shader.actions);
        self.cache.insert(hash.clone(),(shader.format,shader.binary.clone(),self.clock));
        self.actions.push(Action::WriteCacheFile(hash));self.actions.push(Action::SignalEnd);
        Ok((shader.format,shader.binary))}
    pub fn cache_dir(&self,cache_base:&str)->String{format!("{}/gl-shader-cache/",cache_base.trim_end_matches('/'))}
    pub fn clear_old(&mut self,max_age:u64)->Vec<String>{
        let old:Vec<String>=self.cache.iter().filter(|(_,(_,_,t))|self.clock.saturating_sub(*t)>max_age).map(|(k,_)|k.clone()).collect();
        for k in &old{self.cache.remove(k);self.actions.push(Action::DeleteCacheFile(k.clone()));}old}
}
#[cfg(test)]mod tests{use super::*;
#[test]fn compile_and_cache(){let mut p=CompilationSubprocess::new("sub");let a=p.run_once(ShaderType::Graphics,&["v","f"]).unwrap();let b=p.run_once(ShaderType::Graphics,&["v","f"]).unwrap();assert_eq!(a,b);assert_eq!(p.cache.len(),1);}
#[test]fn geometry_stages(){assert_eq!(stages_for(ShaderType::GraphicsWithGeometryStage).len(),3);}
#[test]fn empty_source_fails(){let mut p=CompilationSubprocess::new("s");assert!(p.run_once(ShaderType::Compute,&[""]).is_err());}}
