//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_uniform_buffer.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal/OpenGL calls are
//! recorded as actions instead of being issued. No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_uniform_buffer.hh";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,PartialEq)]
pub enum Action{Alloc{size:usize},Upload{len:usize},Bind{slot:i32},BindAsSsbo{slot:i32},Unbind,ClearToZero}
#[derive(Clone,Debug)]
pub struct MtlUniformBuf{pub name:String,pub size:usize,pub data:Vec<u8>,pub metal_buffer:Option<u64>,pub ssbo_wrapper:Option<u64>,pub bound_slot:Option<i32>,pub actions:Vec<Action>}
impl MtlUniformBuf{
    pub fn new(size:usize,name:&str)->Self{Self{name:name.into(),size,data:vec![0;size],metal_buffer:None,ssbo_wrapper:None,bound_slot:None,actions:vec![]}}
    fn ensure(&mut self){if self.metal_buffer.is_none(){self.metal_buffer=Some(1);self.actions.push(Action::Alloc{size:self.size});}}
    pub fn update(&mut self,data:&[u8]){self.ensure();let n=data.len().min(self.size);self.data[..n].copy_from_slice(&data[..n]);self.actions.push(Action::Upload{len:n});}
    pub fn bind(&mut self,slot:i32){self.ensure();self.bound_slot=Some(slot);self.actions.push(Action::Bind{slot});}
    pub fn bind_as_ssbo(&mut self,slot:i32){self.ensure();if self.ssbo_wrapper.is_none(){self.ssbo_wrapper=Some(2);}self.bound_slot=Some(slot);self.actions.push(Action::BindAsSsbo{slot});}
    pub fn unbind(&mut self){self.bound_slot=None;self.actions.push(Action::Unbind);}
    pub fn clear_to_zero(&mut self){self.ensure();self.data.iter_mut().for_each(|b|*b=0);self.actions.push(Action::ClearToZero);}
    pub fn get_metal_buffer(&mut self)->Option<u64>{self.ensure();self.metal_buffer}
    pub fn get_size(&self)->usize{self.size}
    pub fn get_name(&self)->&str{&self.name}
}
#[cfg(test)]mod tests{use super::*;#[test]fn update_clear(){let mut u=MtlUniformBuf::new(4,"ubo");u.update(&[1,2,3,4]);u.clear_to_zero();assert_eq!(u.data,vec![0;4]);u.bind_as_ssbo(3);assert!(u.ssbo_wrapper.is_some());}}
