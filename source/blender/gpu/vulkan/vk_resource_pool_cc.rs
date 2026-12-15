//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_resource_pool.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_resource_pool.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 241;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: actual vkDestroy*/VMA frees recorded as destruction log entries";

use std::collections::HashSet;
pub type TimelineValue=u64;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum ResourceKind{SwapchainImage,Image,Buffer,
  Allocation,ImageView,BufferView,ShaderModule,Pipeline,PipelineLayout,AccelerationStructure,DescriptorPool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct Discardable{pub kind:ResourceKind,pub handle:u64,pub allocation:u64}
#[derive(Default)] pub struct DiscardPool{queue:Vec<(TimelineValue,Discardable)>,scheduled:HashSet<(ResourceKind,u64)>,
  pub timeline:TimelineValue,pub destroyed_log:Vec<Discardable>,pub reusable_descriptor_pools:Vec<u64>}
impl DiscardPool{
  pub fn new()->Self{Self{timeline:u64::MAX,..Default::default()}}
  fn push(&mut self,d:Discardable){assert!(self.scheduled.insert((d.kind,d.handle)),
    "resource already scheduled for destruction");self.queue.push((self.timeline,d));}
  pub fn discard(&mut self,kind:ResourceKind,handle:u64){if handle!=0{self.push(Discardable{kind,handle,allocation:0});}}
  pub fn discard_with_allocation(&mut self,kind:ResourceKind,handle:u64,allocation:u64){
    if handle!=0||allocation!=0{self.push(Discardable{kind,handle,allocation});}}
  pub fn discard_resources(&mut self,items:&[Discardable],timeline:TimelineValue){
    let saved=self.timeline;self.timeline=timeline;for d in items{self.push(*d);}self.timeline=saved;}
  pub fn discard_descriptor_pool_for_reuse(&mut self,pool:u64){self.discard(ResourceKind::DescriptorPool,pool);}
  pub fn pending(&self)->usize{self.queue.len()}
  pub fn destroy_discarded(&mut self,current:TimelineValue)->usize{
    let mut n=0;let mut keep=Vec::new();
    for(t,d)in self.queue.drain(..){ if t<=current{ self.scheduled.remove(&(d.kind,d.handle));
      if d.kind==ResourceKind::DescriptorPool{self.reusable_descriptor_pools.push(d.handle);}
      self.destroyed_log.push(d);n+=1; } else {keep.push((t,d));} }
    self.queue=keep;n }
  pub fn move_data(&mut self,src:&mut DiscardPool,timeline:TimelineValue){
    for(_,d)in src.queue.drain(..){src.scheduled.remove(&(d.kind,d.handle));
      assert!(self.scheduled.insert((d.kind,d.handle)));self.queue.push((timeline,d));}}
  pub fn deinit(&mut self){self.destroy_discarded(u64::MAX);}
  pub fn take_reusable_descriptor_pool(&mut self)->Option<u64>{self.reusable_descriptor_pools.pop()} }
pub fn discard_pool_for_context(has_context:bool)->&'static str{if has_context{"context"}else{"device"}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn sweep_and_reuse(){let mut p=DiscardPool::new();p.timeline=3;
  p.discard(ResourceKind::Pipeline,10);p.discard_descriptor_pool_for_reuse(20);
  assert_eq!(p.destroy_discarded(2),0);assert_eq!(p.destroy_discarded(3),2);
  assert_eq!(p.take_reusable_descriptor_pool(),Some(20));}
 #[test] #[should_panic] fn double_discard_asserts(){let mut p=DiscardPool::new();p.timeline=1;
  p.discard(ResourceKind::Image,5);p.discard(ResourceKind::Image,5);}}
