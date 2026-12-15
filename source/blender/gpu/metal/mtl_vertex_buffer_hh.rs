// Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_vertex_buffer.hh` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal/OpenGL calls are
// recorded as actions instead of being issued. No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_vertex_buffer.hh";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum VertAttrType{Float,Float2,Float3,Float4,UChar,UChar2,UChar3,UChar4,Char,Char2,Char3,Char4,Int,Int2,Int3,Int4,UInt,UInt2,UInt3,UInt4,UShort,UShort2,UShort3,UShort4,Short,Short2,Short3,Short4,Invalid}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MtlVertexFormat{Invalid,Float,Float2,Float3,Float4,UChar,UChar2,UChar3,UChar4,Char,Char2,Char3,Char4,Int,Int2,Int3,Int4,UInt,UInt2,UInt3,UInt4,UShort,UShort2,UShort3,UShort4,Short,Short2,Short3,Short4}
pub fn gpu_vertex_format_to_metal(t:VertAttrType)->MtlVertexFormat{use VertAttrType as V;use MtlVertexFormat as F;match t{
    V::Float=>F::Float,V::Float2=>F::Float2,V::Float3=>F::Float3,V::Float4=>F::Float4,
    V::UChar=>F::UChar,V::UChar2=>F::UChar2,V::UChar3=>F::UChar3,V::UChar4=>F::UChar4,
    V::Char=>F::Char,V::Char2=>F::Char2,V::Char3=>F::Char3,V::Char4=>F::Char4,
    V::Int=>F::Int,V::Int2=>F::Int2,V::Int3=>F::Int3,V::Int4=>F::Int4,
    V::UInt=>F::UInt,V::UInt2=>F::UInt2,V::UInt3=>F::UInt3,V::UInt4=>F::UInt4,
    V::UShort=>F::UShort,V::UShort2=>F::UShort2,V::UShort3=>F::UShort3,V::UShort4=>F::UShort4,
    V::Short=>F::Short,V::Short2=>F::Short2,V::Short3=>F::Short3,V::Short4=>F::Short4,
    V::Invalid=>F::Invalid}}
pub fn gpu_type_to_metal_vertex_format(components:u32,base:&str)->MtlVertexFormat{
    let t=match(base,components){("float",1)=>VertAttrType::Float,("float",2)=>VertAttrType::Float2,("float",3)=>VertAttrType::Float3,("float",4)=>VertAttrType::Float4,
    ("int",1)=>VertAttrType::Int,("int",2)=>VertAttrType::Int2,("int",3)=>VertAttrType::Int3,("int",4)=>VertAttrType::Int4,
    ("uint",1)=>VertAttrType::UInt,("uint",2)=>VertAttrType::UInt2,("uint",3)=>VertAttrType::UInt3,("uint",4)=>VertAttrType::UInt4,
    _=>VertAttrType::Invalid};gpu_vertex_format_to_metal(t)}
#[derive(Clone,Debug,PartialEq)]
pub enum Action{Acquire{size:usize},Release,Upload{len:usize},Bind,UpdateSub{start:u32,len:u32},CopySub{ranges:usize},BindAsSsbo{slot:u32},BindAsTexture{slot:u32},Read{len:usize},WrapHandle(u64),FlagUsed}
#[derive(Clone,Debug,Default)]
pub struct MtlVertBuf{pub vbo:Option<u64>,pub buffer_texture:Option<u64>,pub is_wrapper:bool,pub alloc_size:u64,pub contents_in_flight:bool,pub ssbo_wrapper:bool,pub data:Vec<u8>,pub used:bool,pub actions:Vec<Action>}
impl MtlVertBuf{
    pub fn new()->Self{Self::default()}
    pub fn get_metal_buffer(&self)->Option<u64>{self.vbo}
    pub fn acquire_data(&mut self,size:usize){self.data.resize(size,0);self.alloc_size=size as u64;self.vbo=Some(1);self.actions.push(Action::Acquire{size});}
    pub fn release_data(&mut self){if !self.is_wrapper{self.vbo=None;}self.data.clear();self.actions.push(Action::Release);}
    pub fn upload_data(&mut self)->bool{if self.data.is_empty(){return false;}self.contents_in_flight=true;self.actions.push(Action::Upload{len:self.data.len()});true}
    pub fn bind(&mut self){self.actions.push(Action::Bind);}
    pub fn flag_used(&mut self){self.used=true;self.actions.push(Action::FlagUsed);}
    pub fn update_sub(&mut self,start:u32,data:&[u8])->bool{let s=start as usize;if s+data.len()>self.data.len(){return false;}self.data[s..s+data.len()].copy_from_slice(data);self.actions.push(Action::UpdateSub{start,len:data.len() as u32});true}
    pub fn copy_sub(&mut self,src:&[u8],ranges:&[(u32,u32,u32)])->Result<(),String>{
        for&(dst,soff,len) in ranges{if dst as usize+len as usize>self.data.len()||soff as usize+len as usize>src.len(){return Err("copy_sub out of bounds".into());}}
        for&(dst,soff,len) in ranges{self.data[dst as usize..(dst+len)as usize].copy_from_slice(&src[soff as usize..(soff+len)as usize]);}
        self.actions.push(Action::CopySub{ranges:ranges.len()});Ok(())}
    pub fn read(&mut self,out:&mut[u8])->bool{let n=out.len().min(self.data.len());out[..n].copy_from_slice(&self.data[..n]);self.actions.push(Action::Read{len:n});true}
    pub fn wrap_handle(&mut self,handle:u64){self.vbo=Some(handle);self.is_wrapper=true;self.actions.push(Action::WrapHandle(handle));}
    pub fn bind_as_ssbo(&mut self,slot:u32){self.ssbo_wrapper=true;self.actions.push(Action::BindAsSsbo{slot});}
    pub fn bind_as_texture(&mut self,slot:u32){if self.buffer_texture.is_none(){self.buffer_texture=Some(3);}self.actions.push(Action::BindAsTexture{slot});}
}
#[cfg(test)]mod tests{use super::*;#[test]fn formats(){assert_eq!(gpu_vertex_format_to_metal(VertAttrType::Float3),MtlVertexFormat::Float3);assert_eq!(gpu_type_to_metal_vertex_format(2,"uint"),MtlVertexFormat::UInt2);}
#[test]fn wrapper_not_freed(){let mut v=MtlVertBuf::new();v.wrap_handle(42);v.release_data();assert_eq!(v.get_metal_buffer(),Some(42));}}
