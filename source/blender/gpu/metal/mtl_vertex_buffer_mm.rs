//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_vertex_buffer.mm` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal/OpenGL calls are
//! recorded as actions instead of being issued. No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_vertex_buffer.mm";
pub const ORIGINAL_LINES: u32 = 590;
pub const STATUS: &str = "written-partial: native MTLBuffer allocation, blit copies and buffer-texture creation recorded as actions";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MtlVertexFormat{Invalid,Float,Float2,Float3,Float4,UChar,UChar2,UChar3,UChar4,Char,Char2,Char3,Char4,Int,Int2,Int3,Int4,UInt,UInt2,UInt3,UInt4,UShort,UShort2,UShort3,UShort4,Short,Short2,Short3,Short4}
/// Map a (base type, component count, normalized) attribute description.
/// Packed/normalized forms without a direct Metal equivalent are Invalid,
/// matching the upstream fall-through.
pub fn gpu_vertex_format_to_metal(base:&str,components:u32)->MtlVertexFormat{
    use MtlVertexFormat::*;
    match(base,components){
        ("float",1)=>Float,("float",2)=>Float2,("float",3)=>Float3,("float",4)=>Float4,
        ("uchar",1)=>UChar,("uchar",2)=>UChar2,("uchar",3)=>UChar3,("uchar",4)=>UChar4,
        ("char",1)=>Char,("char",2)=>Char2,("char",3)=>Char3,("char",4)=>Char4,
        ("int",1)=>Int,("int",2)=>Int2,("int",3)=>Int3,("int",4)=>Int4,
        ("uint",1)=>UInt,("uint",2)=>UInt2,("uint",3)=>UInt3,("uint",4)=>UInt4,
        ("ushort",1)=>UShort,("ushort",2)=>UShort2,("ushort",3)=>UShort3,("ushort",4)=>UShort4,
        ("short",1)=>Short,("short",2)=>Short2,("short",3)=>Short3,("short",4)=>Short4,
        _=>Invalid}}
pub fn gpu_type_to_metal_vertex_format(type_name:&str)->MtlVertexFormat{
    match type_name{"float"=>MtlVertexFormat::Float,"vec2"=>MtlVertexFormat::Float2,"vec3"=>MtlVertexFormat::Float3,"vec4"=>MtlVertexFormat::Float4,
    "int"=>MtlVertexFormat::Int,"ivec2"=>MtlVertexFormat::Int2,"ivec3"=>MtlVertexFormat::Int3,"ivec4"=>MtlVertexFormat::Int4,
    "uint"=>MtlVertexFormat::UInt,"uvec2"=>MtlVertexFormat::UInt2,"uvec3"=>MtlVertexFormat::UInt3,"uvec4"=>MtlVertexFormat::UInt4,
    _=>MtlVertexFormat::Invalid}}
#[derive(Clone,Debug,PartialEq)]
pub enum Action{Alloc{size:usize},Upload{len:usize,label:String},Bind,UpdateSub{start:u32,len:u32},CopyViaBlit{ranges:usize},BindAsSsbo{slot:u32},BindAsTexture{slot:u32,name:String},Readback{len:usize},WrapHandle(u64),FlagUsed,Release}
#[derive(Clone,Debug,Default)]
pub struct MtlVertBuf{pub data:Vec<u8>,pub required_size:usize,pub alloc_size:u64,pub is_wrapper:bool,pub handle:Option<u64>,pub contents_in_flight:bool,pub used:bool,pub ssbo_wrapper:bool,pub buffer_texture:bool,pub actions:Vec<Action>}
impl MtlVertBuf{
    pub fn new()->Self{Self::default()}
    pub fn acquire_data(&mut self,size:usize)->Result<(),String>{
        if size==0{return Err("Vertex buffer required_size = 0".into());}
        self.required_size=size;self.data.resize(size,0);self.alloc_size=size as u64;self.handle=Some(1);
        self.actions.push(Action::Alloc{size});Ok(())}
    pub fn release_data(&mut self){if !self.is_wrapper{self.handle=None;}self.data.clear();self.actions.push(Action::Release);}
    pub fn upload_data(&mut self)->bool{if self.data.is_empty(){return false;}self.contents_in_flight=true;self.actions.push(Action::Upload{len:self.data.len(),label:"VBO".into()});true}
    pub fn bind(&mut self){self.flag_used();self.actions.push(Action::Bind);}
    pub fn flag_used(&mut self){self.used=true;self.actions.push(Action::FlagUsed);}
    pub fn update_sub(&mut self,start:u32,data:&[u8])->Result<bool,String>{
        if !self.used{return Err("GPU_vertbuf_use() not called on this buffer".into());}
        let s=start as usize;if s+data.len()>self.data.len(){return Err("Out of bound write to vertex buffer".into());}
        self.data[s..s+data.len()].copy_from_slice(data);self.actions.push(Action::UpdateSub{start,len:data.len() as u32});Ok(true)}
    pub fn copy_sub(&mut self,src:&MtlVertBuf,ranges:&[(u32,u32,u32)])->Result<(),String>{
        if !self.used{return Err("GPU_vertbuf_use() not called on this buffer".into());}
        if !src.used{return Err("GPU_vertbuf_use() not called on the source buffer".into());}
        for&(dst,soff,len) in ranges{
            if soff as usize+len as usize>src.data.len(){return Err("Copy source range exceeds the source vertex buffer bounds".into());}
            if dst as usize+len as usize>self.data.len(){return Err("Copy destination range exceeds the vertex buffer bounds".into());}}
        for&(dst,soff,len) in ranges{self.data[dst as usize..(dst+len)as usize].copy_from_slice(&src.data[soff as usize..(soff+len)as usize]);}
        self.actions.push(Action::CopyViaBlit{ranges:ranges.len()});Ok(())}
    pub fn bind_as_ssbo(&mut self,slot:u32){self.ssbo_wrapper=true;self.actions.push(Action::BindAsSsbo{slot});}
    pub fn bind_as_texture(&mut self,slot:u32){self.buffer_texture=true;self.actions.push(Action::BindAsTexture{slot,name:"vertbuf_as_texture".into()});}
    pub fn read(&mut self,out:&mut[u8])->bool{let n=out.len().min(self.data.len());out[..n].copy_from_slice(&self.data[..n]);self.actions.push(Action::Readback{len:n});true}
    pub fn wrap_handle(&mut self,handle:u64){self.handle=Some(handle);self.is_wrapper=true;self.actions.push(Action::WrapHandle(handle));}
}
#[cfg(test)]mod tests{use super::*;
#[test]fn zero_size_rejected(){let mut v=MtlVertBuf::new();assert!(v.acquire_data(0).is_err());}
#[test]fn copy_requires_use(){let mut a=MtlVertBuf::new();a.acquire_data(4).unwrap();let mut b=MtlVertBuf::new();b.acquire_data(4).unwrap();assert!(b.copy_sub(&a,&[(0,0,4)]).is_err());a.flag_used();b.flag_used();assert!(b.copy_sub(&a,&[(0,0,4)]).is_ok());}
#[test]fn format_table(){assert_eq!(gpu_vertex_format_to_metal("ushort",3),MtlVertexFormat::UShort3);assert_eq!(gpu_vertex_format_to_metal("double",1),MtlVertexFormat::Invalid);}}
