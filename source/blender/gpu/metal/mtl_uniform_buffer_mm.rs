//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_uniform_buffer.mm` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal/OpenGL calls are
//! recorded as actions instead of being issued. No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_uniform_buffer.mm";
pub const ORIGINAL_LINES: u32 = 186;
pub const STATUS: &str = "written-partial: native MTLBuffer allocation/binding recorded as actions";

#[derive(Clone,Debug,PartialEq)]
pub enum Action{Alloc{size:usize},Upload{len:usize},Bind{slot:i32,label:String},BindAsSsbo{slot:i32},Unbind,ClearToZero{size:usize}}
#[derive(Clone,Debug)]
pub struct MtlUniformBuf{pub name:String,pub size:usize,pub data:Vec<u8>,pub allocated:bool,pub ssbo_wrapper:bool,pub bound_slot:Option<i32>,pub max_slot:i32,pub actions:Vec<Action>}
impl MtlUniformBuf{
    pub fn new(size:usize,name:&str)->Self{Self{name:name.into(),size,data:vec![0;size],allocated:false,ssbo_wrapper:false,bound_slot:None,max_slot:30,actions:vec![]}}
    fn ensure(&mut self){if !self.allocated{self.allocated=true;self.actions.push(Action::Alloc{size:self.size});}}
    pub fn update(&mut self,data:&[u8]){self.ensure();let n=data.len().min(self.size);self.data[..n].copy_from_slice(&data[..n]);self.actions.push(Action::Upload{len:n});}
    pub fn clear_to_zero(&mut self){self.ensure();self.data.iter_mut().for_each(|b|*b=0);self.actions.push(Action::ClearToZero{size:self.size});}
    pub fn bind(&mut self,slot:i32)->Result<(),String>{
        if slot<0||slot>self.max_slot{return Err(format!("Failed to bind UBO {}. uniform location {} invalid.",self.name,slot));}
        self.ensure();self.bound_slot=Some(slot);self.actions.push(Action::Bind{slot,label:format!("UBO {} {}",slot,self.name)});Ok(())}
    pub fn bind_as_ssbo(&mut self,slot:i32)->Result<(),String>{
        if slot<0||slot>self.max_slot{return Err(format!("Failed to bind UBO {} as SSBO. uniform location {} invalid.",self.name,slot));}
        self.ensure();self.ssbo_wrapper=true;self.bound_slot=Some(slot);self.actions.push(Action::BindAsSsbo{slot});Ok(())}
    pub fn unbind(&mut self){self.bound_slot=None;self.actions.push(Action::Unbind);}
    pub fn get_metal_buffer(&mut self)->u64{self.ensure();1}
    pub fn get_size(&self)->usize{self.size}
}
#[cfg(test)]mod tests{use super::*;#[test]fn invalid_slot(){let mut u=MtlUniformBuf::new(16,"u");assert!(u.bind(-1).is_err());assert!(u.bind(0).is_ok());}}
