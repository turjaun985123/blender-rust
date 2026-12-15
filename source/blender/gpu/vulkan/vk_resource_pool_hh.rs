//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_resource_pool.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_resource_pool.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 159;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::Mutex;
pub type TimelineValue=u64; pub type ResourceHandle=u64;
#[derive(Clone,Debug,Default)] pub struct TimelineResources<T>{items:Vec<(TimelineValue,T)>}
impl<T> TimelineResources<T>{
  pub fn append_timeline(&mut self,timeline:TimelineValue,item:T){self.items.push((timeline,item));}
  pub fn update_timeline(&mut self,timeline:TimelineValue){for p in &mut self.items{p.0=timeline;}}
  pub fn len(&self)->usize{self.items.len()} pub fn is_empty(&self)->bool{self.items.is_empty()}
  pub fn remove_old<F:FnMut(T)>(&mut self,current:TimelineValue,mut deleter:F)->usize{
    let mut keep=0; while keep<self.items.len() && self.items[keep].0<=current{keep+=1;}
    for(_,item)in self.items.drain(..keep){deleter(item);} keep }
  pub fn drain_all(&mut self)->Vec<T>{self.items.drain(..).map(|p|p.1).collect()}
  pub fn extend_from(&mut self,other:&mut Self,timeline:TimelineValue){
    for(_,item)in other.items.drain(..){self.items.push((timeline,item));}} }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DiscardKind{SwapchainImage,Image,Buffer,Allocation,
  ImageView,BufferView,ShaderModule,Pipeline,PipelineLayout,AccelerationStructure,DescriptorPool}
#[derive(Default)] pub struct VkDiscardPool{
  pub swapchain_images:TimelineResources<ResourceHandle>,
  pub images:TimelineResources<(ResourceHandle,u64)>, pub buffers:TimelineResources<(ResourceHandle,u64)>,
  pub allocations:TimelineResources<u64>, pub image_views:TimelineResources<u64>,
  pub buffer_views:TimelineResources<u64>, pub shader_modules:TimelineResources<u64>,
  pub pipelines:TimelineResources<u64>, pub pipeline_layouts:TimelineResources<u64>,
  pub acceleration_structures:TimelineResources<u64>, pub descriptor_pools:TimelineResources<u64>,
  pub mutex:Mutex<()>, pub timeline:TimelineValue }
impl VkDiscardPool{
  pub fn new()->Self{Self{timeline:u64::MAX,..Default::default()}}
  pub fn set_timeline(&mut self,t:TimelineValue){self.timeline=t;}
  pub fn discard_swapchain_image(&mut self,h:ResourceHandle){let t=self.timeline;self.swapchain_images.append_timeline(t,h);}
  pub fn discard_image_view(&mut self,v:u64){let t=self.timeline;self.image_views.append_timeline(t,v);}
  pub fn discard_allocation(&mut self,a:u64){let t=self.timeline;self.allocations.append_timeline(t,a);}
  pub fn discard_shader_module(&mut self,m:u64){let t=self.timeline;self.shader_modules.append_timeline(t,m);}
  pub fn discard_pipeline(&mut self,p:u64){let t=self.timeline;self.pipelines.append_timeline(t,p);}
  pub fn discard_pipeline_layout(&mut self,p:u64){let t=self.timeline;self.pipeline_layouts.append_timeline(t,p);}
  pub fn discard_descriptor_pool_for_reuse(&mut self,p:u64){let t=self.timeline;self.descriptor_pools.append_timeline(t,p);}
  pub fn discard_acceleration_structure(&mut self,a:u64){let t=self.timeline;self.acceleration_structures.append_timeline(t,a);}
  pub fn total_pending(&self)->usize{self.swapchain_images.len()+self.images.len()+self.buffers.len()
    +self.allocations.len()+self.image_views.len()+self.buffer_views.len()+self.shader_modules.len()
    +self.pipelines.len()+self.pipeline_layouts.len()+self.acceleration_structures.len()+self.descriptor_pools.len()}
  pub fn move_data(&mut self,src:&mut VkDiscardPool,timeline:TimelineValue){
    self.swapchain_images.extend_from(&mut src.swapchain_images,timeline);
    self.images.extend_from(&mut src.images,timeline); self.buffers.extend_from(&mut src.buffers,timeline);
    self.allocations.extend_from(&mut src.allocations,timeline);
    self.image_views.extend_from(&mut src.image_views,timeline);
    self.buffer_views.extend_from(&mut src.buffer_views,timeline);
    self.shader_modules.extend_from(&mut src.shader_modules,timeline);
    self.pipelines.extend_from(&mut src.pipelines,timeline);
    self.pipeline_layouts.extend_from(&mut src.pipeline_layouts,timeline);
    self.acceleration_structures.extend_from(&mut src.acceleration_structures,timeline);
    self.descriptor_pools.extend_from(&mut src.descriptor_pools,timeline); }
  pub fn destroy_discarded(&mut self,current:TimelineValue)->Vec<(DiscardKind,u64)>{
    let mut out=Vec::new();
    self.swapchain_images.remove_old(current,|v|out.push((DiscardKind::SwapchainImage,v)));
    self.images.remove_old(current,|v|out.push((DiscardKind::Image,v.0)));
    self.buffers.remove_old(current,|v|out.push((DiscardKind::Buffer,v.0)));
    self.allocations.remove_old(current,|v|out.push((DiscardKind::Allocation,v)));
    self.image_views.remove_old(current,|v|out.push((DiscardKind::ImageView,v)));
    self.buffer_views.remove_old(current,|v|out.push((DiscardKind::BufferView,v)));
    self.shader_modules.remove_old(current,|v|out.push((DiscardKind::ShaderModule,v)));
    self.pipelines.remove_old(current,|v|out.push((DiscardKind::Pipeline,v)));
    self.pipeline_layouts.remove_old(current,|v|out.push((DiscardKind::PipelineLayout,v)));
    self.acceleration_structures.remove_old(current,|v|out.push((DiscardKind::AccelerationStructure,v)));
    self.descriptor_pools.remove_old(current,|v|out.push((DiscardKind::DescriptorPool,v)));
    out }
  pub fn deinit(&mut self)->Vec<(DiscardKind,u64)>{self.destroy_discarded(u64::MAX)} }
impl std::fmt::Display for VkDiscardPool{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
  write!(f,"VKDiscardPool pending={} timeline={}",self.total_pending(),self.timeline)}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn timeline_sweep(){let mut p=VkDiscardPool::new();p.set_timeline(5);p.discard_pipeline(11);
  p.set_timeline(9);p.discard_shader_module(22);
  assert_eq!(p.destroy_discarded(5).len(),1);assert_eq!(p.total_pending(),1);
  assert_eq!(p.deinit().len(),1);}
 #[test] fn move_retimelines(){let mut a=VkDiscardPool::new();a.set_timeline(1);a.discard_allocation(7);
  let mut b=VkDiscardPool::new();b.move_data(&mut a,100);assert_eq!(a.total_pending(),0);
  assert!(b.destroy_discarded(50).is_empty());assert_eq!(b.destroy_discarded(100).len(),1);}}
