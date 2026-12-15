//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_work_in_flight.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_work_in_flight.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 33;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Debug)] pub struct VkWorkInFlight{pub max_in_flight:u32,pub in_flight:u32,
  pub total_begun:u64,pub total_ended:u64}
impl VkWorkInFlight{
  pub fn new(max_in_flight:u32)->Self{Self{max_in_flight,in_flight:0,
    total_begun:0,total_ended:0}}
  pub fn reset(&mut self){self.in_flight=0;}
  pub fn begin_work(&mut self){self.in_flight+=1;self.total_begun+=1;}
  pub fn end_work(&mut self){self.in_flight=self.in_flight.saturating_sub(1);
    self.total_ended+=1;}
  pub fn is_full(&self)->bool{self.max_in_flight>0&&self.in_flight>=self.max_in_flight} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn counts(){let mut w=VkWorkInFlight::new(2);
  w.begin_work();w.begin_work();assert!(w.is_full());
  w.end_work();assert!(!w.is_full());w.reset();assert_eq!(w.in_flight,0);}}
