//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_work_in_flight.hh` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal/OpenGL calls are
//! recorded as actions instead of being issued. No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_work_in_flight.hh";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,PartialEq)]
pub enum Action{CreateSharedEvent,Signal{value:u64},Wait{value:u64},Reset}
#[derive(Clone,Debug)]
pub struct MtlWorkInFlight{
    pub max_in_flight:usize,pub gpu_fence:Option<u64>,pub work_index:usize,
    pub async_timeline_values:Vec<u64>,pub current_signal_value:u64,pub actions:Vec<Action>,
}
impl MtlWorkInFlight{
    pub fn new(max_in_flight:usize)->Self{let n=max_in_flight.max(1);Self{max_in_flight:n,gpu_fence:Some(1),work_index:0,async_timeline_values:vec![0;n],current_signal_value:0,actions:vec![Action::CreateSharedEvent]}}
    pub fn reset(&mut self){self.work_index=0;self.current_signal_value=0;self.async_timeline_values.iter_mut().for_each(|v|*v=0);self.actions.push(Action::Reset);}
    pub fn begin_work(&mut self){let v=self.async_timeline_values[self.work_index];if v>0{self.actions.push(Action::Wait{value:v});}}
    pub fn end_work(&mut self){self.current_signal_value+=1;self.async_timeline_values[self.work_index]=self.current_signal_value;self.actions.push(Action::Signal{value:self.current_signal_value});self.work_index=(self.work_index+1)%self.max_in_flight;}
}
#[cfg(test)]mod tests{use super::*;#[test]fn ring_advances(){let mut w=MtlWorkInFlight::new(2);w.begin_work();w.end_work();w.begin_work();w.end_work();assert_eq!(w.work_index,0);assert_eq!(w.async_timeline_values,vec![1,2]);}}
