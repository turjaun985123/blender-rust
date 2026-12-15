//! OperationListener: progress/cancellation callback interface.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/autotrack/callbacks.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/autotrack/callbacks.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 38;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub trait OperationListener{
 fn progress(&mut self,_fraction:f64,_message:&str){}
 fn is_canceled(&self)->bool{false}
}
#[derive(Default,Debug)] pub struct RecordingListener{
 pub events:Vec<(f64,String)>,pub canceled:bool}
impl OperationListener for RecordingListener{
 fn progress(&mut self,f:f64,m:&str){self.events.push((f.clamp(0.0,1.0),m.to_string()));}
 fn is_canceled(&self)->bool{self.canceled}
}
pub fn run_steps<L:OperationListener>(listener:&mut L,steps:usize,
 mut step:impl FnMut(usize)->bool)->bool{
 for i in 0..steps{
  if listener.is_canceled(){return false;}
  if !step(i){return false;}
  listener.progress((i+1) as f64/steps.max(1) as f64,"step");
 } true }
#[cfg(test)] mod tests{use super::*;
 #[test] fn progress_and_cancel(){let mut l=RecordingListener::default();
  assert!(run_steps(&mut l,4,|_|true));assert_eq!(l.events.len(),4);
  assert_eq!(l.events[3].0,1.0);
  let mut c=RecordingListener{canceled:true,..Default::default()};
  assert!(!run_steps(&mut c,4,|_|true));}}
