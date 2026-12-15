//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_work_in_flight.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_work_in_flight.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 48;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: fence wait/submission modelled as completion counter";

#[derive(Clone,Debug)] pub struct WorkInFlight{pub max_in_flight:u32,pub fences:Vec<bool>,
  pub current:usize,pub waits:u64,pub submissions:u64}
impl WorkInFlight{
  pub fn new(max_in_flight:u32)->Self{Self{max_in_flight,
    fences:vec![true;max_in_flight.max(1)as usize],current:0,waits:0,submissions:0}}
  pub fn reset(&mut self){for f in &mut self.fences{*f=true;}self.current=0;}
  pub fn begin_work(&mut self){
    // Wait for the fence of the slot we are about to reuse.
    if !self.fences[self.current]{self.waits+=1;self.fences[self.current]=true;}
    self.fences[self.current]=false;}
  pub fn end_work(&mut self){self.submissions+=1;
    self.current=(self.current+1)%self.fences.len();}
  pub fn complete_oldest(&mut self){
    for f in &mut self.fences{if !*f{*f=true;return;}}}
  pub fn in_flight(&self)->usize{self.fences.iter().filter(|f|!**f).count()} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn fence_ring(){let mut w=WorkInFlight::new(2);
  w.begin_work();w.end_work();w.begin_work();w.end_work();
  assert_eq!(w.in_flight(),2);
  w.begin_work();assert_eq!(w.waits,1);w.end_work();
  w.reset();assert_eq!(w.in_flight(),0);}}
