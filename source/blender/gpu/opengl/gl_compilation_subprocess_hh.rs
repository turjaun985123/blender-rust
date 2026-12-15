// Rust conversion of upstream Blender `source/blender/gpu/opengl/gl_compilation_subprocess.hh` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal/OpenGL calls are
// recorded as actions instead of being issued. No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_compilation_subprocess.hh";
pub const ORIGINAL_LINES: u32 = 53;
pub const STATUS: &str = "written";

pub const COMPILATION_SUBPROCESS_SHARED_MEMORY_SIZE:usize=1024*1024*5; /* 5 MiB */
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShaderType{Compute=0,Graphics=1,GraphicsWithGeometryStage=2}
impl ShaderType{pub fn from_code(c:u32)->Option<Self>{match c{0=>Some(Self::Compute),1=>Some(Self::Graphics),2=>Some(Self::GraphicsWithGeometryStage),_=>None}}
pub fn stage_count(self)->usize{match self{Self::Compute=>1,Self::Graphics=>2,Self::GraphicsWithGeometryStage=>3}}}
/// Layout mirror of the shared-memory source header: type tag followed by
/// NUL-separated stage sources in execution order (vert > geom > frag).
#[derive(Clone,Debug)]
pub struct ShaderSourceHeader{pub shader_type:ShaderType,pub sources:Vec<u8>}
impl ShaderSourceHeader{
    pub fn capacity()->usize{COMPILATION_SUBPROCESS_SHARED_MEMORY_SIZE-4}
    pub fn pack(shader_type:ShaderType,stages:&[&str])->Result<Self,String>{
        if stages.len()!=shader_type.stage_count(){return Err("stage count mismatch".into());}
        let mut buf=Vec::new();for s in stages{buf.extend_from_slice(s.as_bytes());buf.push(0);}
        if buf.len()>Self::capacity(){return Err("shader sources exceed shared memory".into());}
        Ok(Self{shader_type,sources:buf})}
    pub fn unpack(&self)->Vec<String>{self.sources.split(|b|*b==0).filter(|s|!s.is_empty()).map(|s|String::from_utf8_lossy(s).into_owned()).collect()}
    pub fn total_size(&self)->usize{COMPILATION_SUBPROCESS_SHARED_MEMORY_SIZE}
}
/// Layout mirror of the binary header; size/format are 0 on compile failure.
#[derive(Clone,Debug,Default)]
pub struct ShaderBinaryHeader{pub size:i32,pub format:u32,pub data:Vec<u8>}
impl ShaderBinaryHeader{
    pub fn capacity()->usize{COMPILATION_SUBPROCESS_SHARED_MEMORY_SIZE-8}
    pub fn failed()->Self{Self{size:0,format:0,data:vec![]}}
    pub fn new(format:u32,data:Vec<u8>)->Result<Self,String>{
        if data.len()>Self::capacity(){return Err("program binary exceeds shared memory".into());}
        Ok(Self{size:data.len() as i32,format,data})}
    pub fn is_valid(&self)->bool{self.size>0&&self.format!=0&&self.size as usize<=self.data.len()}
    pub fn total_size(&self)->usize{COMPILATION_SUBPROCESS_SHARED_MEMORY_SIZE}
}
pub fn gl_shader_cache_dir_get(cache_base:&str)->String{
    let sep=if cache_base.ends_with('/')||cache_base.ends_with('\\'){""}else{"/"};
    format!("{}{}gl-shader-cache/",cache_base,sep)}
pub fn gl_shader_cache_dir_clear_old(entries:&[(String,u64)],now:u64,max_age:u64)->Vec<String>{
    entries.iter().filter(|(_,mtime)|now.saturating_sub(*mtime)>max_age).map(|(n,_)|n.clone()).collect()}
#[cfg(test)]mod tests{use super::*;
#[test]fn pack_unpack(){let h=ShaderSourceHeader::pack(ShaderType::Graphics,&["vert","frag"]).unwrap();assert_eq!(h.unpack(),vec!["vert","frag"]);assert_eq!(h.total_size(),5*1024*1024);}
#[test]fn binary_validity(){assert!(!ShaderBinaryHeader::failed().is_valid());assert!(ShaderBinaryHeader::new(7,vec![1,2]).unwrap().is_valid());}}
