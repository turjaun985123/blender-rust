// Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_storage_buffer.mm` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal/OpenGL calls are
// recorded as actions instead of being issued. No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_storage_buffer.mm";
pub const ORIGINAL_LINES: u32 = 510;
pub const STATUS: &str = "written-partial: native MTLBuffer allocation, blit-encoder copies/clears and shared-event host sync recorded as actions";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Source{Default,UniformBuf,VertBuf,IndexBuf,Texture}
impl Source{pub fn wrapper_name(self)->&'static str{match self{Self::Default=>"SSBO",Self::UniformBuf=>"UniformBuffer_as_SSBO",Self::VertBuf=>"VertexBuffer_as_SSBO",Self::IndexBuf=>"IndexBuffer_as_SSBO",Self::Texture=>"Texture_as_SSBO"}}}
#[derive(Clone,Debug,PartialEq)]
pub enum Action{Alloc{size:usize,aligned:usize},Upload{len:usize},Bind{slot:i32,name:String},Unbind,ClearViaBlit{value:u32,size:usize},CopyViaBlit{dst:u32,src:u32,len:u32},SignalHostRead{value:u64},WaitHostRead{value:u64},Readback{len:usize}}
pub fn align_up(n:usize,a:usize)->usize{if a==0{n}else{(n+a-1)/a*a}}
/// Metal buffer allocations are page/256-byte friendly in practice; keep the
/// requested size separate from the aligned allocation size.
pub const BUFFER_ALIGNMENT:usize=256;
#[derive(Clone,Debug)]
pub struct MtlStorageBuf{pub name:String,pub size:usize,pub source:Source,pub wrapped:Option<u64>,pub has_data:bool,pub data:Vec<u8>,pub bound_slot:Option<i32>,pub max_bindings:i32,pub host_signal:u64,pub actions:Vec<Action>}
impl MtlStorageBuf{
    pub fn new(size:usize,name:&str)->Self{Self{name:name.into(),size,source:Source::Default,wrapped:None,has_data:false,data:vec![0;size],bound_slot:None,max_bindings:31,host_signal:0,actions:vec![]}}
    pub fn wrap(source:Source,handle:u64,size:usize)->Self{let mut s=Self::new(size,source.wrapper_name());s.source=source;s.wrapped=Some(handle);s.has_data=true;s}
    pub fn init(&mut self){if self.source==Source::Default&&!self.actions.iter().any(|a|matches!(a,Action::Alloc{..})){self.actions.push(Action::Alloc{size:self.size,aligned:align_up(self.size.max(1),BUFFER_ALIGNMENT)});}}
    pub fn update(&mut self,data:&[u8]){self.init();let n=data.len().min(self.size);self.data[..n].copy_from_slice(&data[..n]);self.has_data=true;self.actions.push(Action::Upload{len:n});}
    pub fn bind(&mut self,slot:i32)->Result<(),String>{
        if slot<0||slot>self.max_bindings{return Err(format!("SSBO slot {} above reported limit {}",slot,self.max_bindings));}
        self.init();self.bound_slot=Some(slot);self.actions.push(Action::Bind{slot,name:format!("SSBO {} {}",slot,self.name)});Ok(())}
    pub fn unbind(&mut self){self.bound_slot=None;self.actions.push(Action::Unbind);}
    pub fn clear(&mut self,value:u32){self.init();for c in self.data.chunks_mut(4){c.copy_from_slice(&value.to_le_bytes()[..c.len()]);}self.has_data=true;self.actions.push(Action::ClearViaBlit{value,size:self.size});}
    pub fn copy_sub(&mut self,src_data:&[u8],dst:u32,src:u32,len:u32)->Result<(),String>{
        let(d,s,l)=(dst as usize,src as usize,len as usize);
        if d+l>self.size||s+l>src_data.len(){return Err("copy_sub out of bounds".into());}
        self.init();self.data[d..d+l].copy_from_slice(&src_data[s..s+l]);self.has_data=true;self.actions.push(Action::CopyViaBlit{dst,src,len});Ok(())}
    pub fn async_flush_to_host(&mut self){self.host_signal+=1;self.actions.push(Action::SignalHostRead{value:self.host_signal});}
    pub fn read(&mut self,out:&mut[u8]){self.async_flush_to_host();self.actions.push(Action::WaitHostRead{value:self.host_signal});let n=out.len().min(self.size);out[..n].copy_from_slice(&self.data[..n]);self.actions.push(Action::Readback{len:n});}
    pub fn get_metal_buffer(&mut self)->Option<u64>{self.init();self.wrapped.or(Some(1))}
    pub fn get_size(&self)->usize{self.size}
}
#[cfg(test)]mod tests{use super::*;
#[test]fn slot_limit_enforced(){let mut b=MtlStorageBuf::new(16,"s");assert!(b.bind(31).is_ok());assert!(b.bind(32).is_err());}
#[test]fn alignment(){assert_eq!(align_up(1,256),256);assert_eq!(align_up(257,256),512);}
#[test]fn copy_bounds(){let mut b=MtlStorageBuf::new(4,"s");assert!(b.copy_sub(&[1,2,3,4],2,0,4).is_err());b.copy_sub(&[9,9],2,0,2).unwrap();assert_eq!(&b.data[2..],&[9,9]);}}
