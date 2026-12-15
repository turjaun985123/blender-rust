//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_work_in_flight.mm` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal/OpenGL calls are
//! recorded as actions instead of being issued. No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_work_in_flight.mm";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written-partial: native MTLSharedEvent creation/wait recorded as actions";

#[derive(Clone,Debug,PartialEq)]
pub enum Action{CreateSharedEvent,EncodeSignal{value:u64},WaitUntil{value:u64},Reset}
#[derive(Clone,Debug)]
pub struct MtlWorkInFlight{pub max_in_flight:usize,pub work_index:usize,pub async_timeline_values:Vec<u64>,pub current_signal_value:u64,pub actions:Vec<Action>}
impl MtlWorkInFlight{
    pub fn new(max_in_flight:usize)->Self{let n=max_in_flight.max(1);Self{max_in_flight:n,work_index:0,async_timeline_values:vec![0;n],current_signal_value:0,actions:vec![Action::CreateSharedEvent]}}
    pub fn reset(&mut self){self.work_index=0;self.current_signal_value=0;self.async_timeline_values.iter_mut().for_each(|v|*v=0);self.actions.push(Action::Reset);}
    /// Wait for the oldest in-flight slot before reusing it.
    pub fn begin_work(&mut self){let pending=self.async_timeline_values[self.work_index];if pending>0{self.actions.push(Action::WaitUntil{value:pending});}}
    /// Signal completion of this slot and advance the ring.
    pub fn end_work(&mut self){self.current_signal_value+=1;self.async_timeline_values[self.work_index]=self.current_signal_value;self.actions.push(Action::EncodeSignal{value:self.current_signal_value});self.work_index=(self.work_index+1)%self.max_in_flight;}
    pub fn in_flight_count(&self)->usize{self.async_timeline_values.iter().filter(|v|**v>0).count()}
}
#[cfg(test)]mod tests{use super::*;#[test]fn waits_on_reuse(){let mut w=MtlWorkInFlight::new(1);w.begin_work();w.end_work();w.begin_work();assert!(w.actions.contains(&Action::WaitUntil{value:1}));w.reset();assert_eq!(w.in_flight_count(),0);}}
