//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_storage_buffer.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal/OpenGL calls are
//! recorded as actions instead of being issued. No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_storage_buffer.hh";
pub const ORIGINAL_LINES: u32 = 98;
pub const STATUS: &str = "written";

pub const MTL_STORAGE_BUF_TYPE_DEFAULT:u32=0;
pub const MTL_STORAGE_BUF_TYPE_UNIFORMBUF:u32=1;
pub const MTL_STORAGE_BUF_TYPE_VERTBUF:u32=2;
pub const MTL_STORAGE_BUF_TYPE_INDEXBUF:u32=3;
pub const MTL_STORAGE_BUF_TYPE_TEXTURE:u32=4;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum StorageSource{Default,UniformBuf,VertBuf,IndexBuf,Texture}
impl StorageSource{pub fn code(self)->u32{match self{Self::Default=>0,Self::UniformBuf=>1,Self::VertBuf=>2,Self::IndexBuf=>3,Self::Texture=>4}}
pub fn from_code(c:u32)->Option<Self>{Some(match c{0=>Self::Default,1=>Self::UniformBuf,2=>Self::VertBuf,3=>Self::IndexBuf,4=>Self::Texture,_=>return None})}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Usage{Static,Dynamic,Stream}
#[derive(Clone,Debug,PartialEq)]
pub enum Action{Alloc{size:usize},Update{len:usize},Bind{slot:i32},Unbind,Clear(u32),CopySub{dst:u32,src:u32,len:u32},Read{len:usize},AsyncFlushToHost}
#[derive(Clone,Debug)]
pub struct MtlStorageBuf{
    pub name:String,pub size:usize,pub usage:Usage,pub source:StorageSource,
    pub wrapped_handle:Option<u64>,pub has_data:bool,pub data:Vec<u8>,
    pub bound_slot:Option<i32>,pub host_read_signal_value:u64,pub actions:Vec<Action>,
}
impl MtlStorageBuf{
    pub fn new(size:usize,usage:Usage,name:&str)->Self{Self{name:name.into(),size,usage,source:StorageSource::Default,wrapped_handle:None,has_data:false,data:vec![0;size],bound_slot:None,host_read_signal_value:0,actions:vec![]}}
    pub fn wrap(source:StorageSource,handle:u64,size:usize)->Self{let mut s=Self::new(size,Usage::Dynamic,"wrapped");s.source=source;s.wrapped_handle=Some(handle);s.has_data=true;s}
    pub fn wrap_uniform(h:u64,size:usize)->Self{Self::wrap(StorageSource::UniformBuf,h,size)}
    pub fn wrap_vert(h:u64,size:usize)->Self{Self::wrap(StorageSource::VertBuf,h,size)}
    pub fn wrap_index(h:u64,size:usize)->Self{Self::wrap(StorageSource::IndexBuf,h,size)}
    pub fn wrap_texture(h:u64,size:usize)->Self{Self::wrap(StorageSource::Texture,h,size)}
    pub fn immediate(size:usize)->Self{Self::new(size,Usage::Stream,"Immediate")}
    pub fn init(&mut self){if !self.has_data{self.actions.push(Action::Alloc{size:self.size});}}
    pub fn update(&mut self,data:&[u8]){let n=data.len().min(self.size);self.data[..n].copy_from_slice(&data[..n]);self.has_data=true;self.actions.push(Action::Update{len:n});}
    pub fn bind(&mut self,slot:i32){self.init();self.bound_slot=Some(slot);self.actions.push(Action::Bind{slot});}
    pub fn unbind(&mut self){self.bound_slot=None;self.actions.push(Action::Unbind);}
    pub fn clear(&mut self,v:u32){for c in self.data.chunks_mut(4){c.copy_from_slice(&v.to_le_bytes()[..c.len()]);}self.has_data=true;self.actions.push(Action::Clear(v));}
    pub fn copy_sub(&mut self,src:&[u8],dst:u32,src_off:u32,len:u32)->Result<(),String>{
        let (d,s,l)=(dst as usize,src_off as usize,len as usize);
        if d+l>self.size||s+l>src.len(){return Err("copy_sub out of bounds".into());}
        self.data[d..d+l].copy_from_slice(&src[s..s+l]);self.has_data=true;self.actions.push(Action::CopySub{dst,src:src_off,len});Ok(())}
    pub fn read(&mut self,out:&mut[u8]){let n=out.len().min(self.size);out[..n].copy_from_slice(&self.data[..n]);self.actions.push(Action::Read{len:n});}
    pub fn async_flush_to_host(&mut self){self.host_read_signal_value+=1;self.actions.push(Action::AsyncFlushToHost);}
    pub fn sync_as_indirect_buffer(&mut self){/* No-op upstream. */}
    pub fn get_metal_buffer(&self)->Option<u64>{self.wrapped_handle.or(if self.has_data{Some(1)}else{None})}
    pub fn get_size(&self)->usize{self.size}
    pub fn get_name(&self)->&str{&self.name}
}
#[cfg(test)]mod tests{use super::*;#[test]fn clear_and_read(){let mut b=MtlStorageBuf::new(8,Usage::Dynamic,"s");b.clear(0x11223344);let mut o=[0u8;4];b.read(&mut o);assert_eq!(o,[0x44,0x33,0x22,0x11]);}
#[test]fn source_codes(){assert_eq!(StorageSource::from_code(4),Some(StorageSource::Texture));assert_eq!(MTL_STORAGE_BUF_TYPE_TEXTURE,4);}}
