//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_texture_pool.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_texture_pool.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 196;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: VMA allocation handles are stand-ins";

use std::collections::HashMap;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)] pub struct VkMemorySegment{
  pub allocation:u64,pub offset:u64,pub size:u64}
impl VkMemorySegment{pub fn hash(&self)->u64{
    let mut h=self.allocation.wrapping_mul(0x9e37_79b1);
    h^=self.offset.wrapping_mul(0x85eb_ca6b);h^=self.size;h}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)] pub struct VkImageInfo{
  pub image_type:u32,pub format:u32,pub width:u32,pub height:u32,pub depth:u32,
  pub mip_levels:u32,pub array_layers:u32,pub samples:u32,pub usage:u32}
impl VkImageInfo{pub fn hash(&self)->u64{
    let mut h=0xcbf2_9ce4_8422_2325u64;
    for v in [self.image_type,self.format,self.width,self.height,self.depth,
      self.mip_levels,self.array_layers,self.samples,self.usage]{
      h^=v as u64;h=h.wrapping_mul(0x0000_0100_0000_01b3);}h}
  pub fn texel_count(&self)->u64{self.width as u64*self.height as u64
    *self.depth.max(1)as u64*self.array_layers.max(1)as u64}}
#[derive(Clone,Debug,Default)] pub struct ImageHandle{pub image:u64,pub resource:u64,
  pub allocation:u64,pub segment:Option<VkMemorySegment>,pub unused_cycles:u32,
  pub views:Vec<u64>}
#[derive(Default)] pub struct VkImageCache{cache:HashMap<VkImageInfo,Vec<ImageHandle>>}
impl VkImageCache{
  pub fn get_or_create<F:FnOnce()->ImageHandle>(&mut self,info:&VkImageInfo,create:F)->ImageHandle{
    if let Some(v)=self.cache.get_mut(info){if let Some(mut h)=v.pop(){
      h.unused_cycles=0;return h;}}
    create() }
  pub fn store(&mut self,info:VkImageInfo,handle:ImageHandle){
    self.cache.entry(info).or_default().push(handle);}
  pub fn take_image_views(&mut self,info:&VkImageInfo)->Vec<u64>{
    self.cache.get_mut(info).and_then(|v|v.last_mut())
      .map(|h|std::mem::take(&mut h.views)).unwrap_or_default()}
  pub fn store_image_views(&mut self,info:&VkImageInfo,views:Vec<u64>){
    if let Some(h)=self.cache.get_mut(info).and_then(|v|v.last_mut()){h.views=views;}}
  pub fn reset(&mut self,force:bool)->Vec<ImageHandle>{
    let mut removed=vec![];
    self.cache.retain(|_,v|{v.retain(|h|{
      if force||h.unused_cycles>2{removed.push(h.clone());false}else{true}});!v.is_empty()});
    removed }
  pub fn tick_unused(&mut self){for v in self.cache.values_mut(){
    for h in v{h.unused_cycles+=1;}}}
  pub fn reset_unused_cycles_count(&mut self,info:&VkImageInfo){
    if let Some(v)=self.cache.get_mut(info){for h in v{h.unused_cycles=0;}}}
  pub fn discard_all_of(&mut self,allocation:u64)->Vec<ImageHandle>{
    let mut removed=vec![];
    self.cache.retain(|_,v|{v.retain(|h|{
      if h.allocation==allocation{removed.push(h.clone());false}else{true}});!v.is_empty()});
    removed }
  pub fn cached_count(&self)->usize{self.cache.values().map(|v|v.len()).sum()} }
#[derive(Clone,Debug,Default)] pub struct AllocationHandle{pub allocation:u64,pub size:u64,
  pub free_segments:Vec<VkMemorySegment>}
impl AllocationHandle{
  pub fn alloc(&mut self,allocation:u64,size:u64){self.allocation=allocation;self.size=size;
    self.free_segments=vec![VkMemorySegment{allocation,offset:0,size}];}
  pub fn acquire(&mut self,required_size:u64,alignment:u64)->Option<VkMemorySegment>{
    for i in 0..self.free_segments.len(){
      let seg=self.free_segments[i];
      let aligned=(seg.offset+alignment-1)/alignment.max(1)*alignment.max(1);
      let waste=aligned-seg.offset;
      if seg.size>=waste+required_size{
        self.free_segments.remove(i);
        if seg.size>waste+required_size{
          self.free_segments.push(VkMemorySegment{allocation:seg.allocation,
            offset:aligned+required_size,size:seg.size-waste-required_size});}
        if waste>0{self.free_segments.push(VkMemorySegment{
          allocation:seg.allocation,offset:seg.offset,size:waste});}
        return Some(VkMemorySegment{allocation:seg.allocation,
          offset:aligned,size:required_size});}}
    None }
  pub fn release(&mut self,segment:VkMemorySegment){self.free_segments.push(segment);
    self.free_segments.sort_by_key(|s|s.offset);
    // Coalesce adjacent segments.
    let mut merged:Vec<VkMemorySegment>=vec![];
    for s in self.free_segments.drain(..){
      if let Some(last)=merged.last_mut(){
        if last.allocation==s.allocation&&last.offset+last.size==s.offset{
          last.size+=s.size;continue;}}
      merged.push(s);}
    self.free_segments=merged;}
  pub fn free(&mut self){self.allocation=0;self.size=0;self.free_segments.clear();} }
#[derive(Clone,Debug,Default)] pub struct LogUsageData{pub total_allocation_size:u64,
  pub texture_count:usize,pub cached_count:usize}
#[derive(Default)] pub struct VkTexturePool{pub cache:VkImageCache,
  pub allocations:Vec<AllocationHandle>,pub users:HashMap<u64,i32>}
impl VkTexturePool{
  pub fn new()->Self{Self::default()}
  pub fn offset_users_count(&mut self,texture:u64,offset:i32){
    *self.users.entry(texture).or_insert(0)+=offset;}
  pub fn users_count(&self,texture:u64)->i32{self.users.get(&texture).copied().unwrap_or(0)}
  pub fn log_usage_data(&self)->LogUsageData{LogUsageData{
    total_allocation_size:self.allocations.iter().map(|a|a.size).sum(),
    texture_count:self.users.len(),cached_count:self.cache.cached_count()}} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn segment_alloc_coalesce(){let mut a=AllocationHandle::default();
  a.alloc(1,1024);let s1=a.acquire(100,16).unwrap();assert_eq!(s1.offset,0);
  let s2=a.acquire(100,16).unwrap();assert_eq!(s2.offset,112);
  a.release(s1);a.release(s2);
  assert_eq!(a.free_segments.len(),1);assert_eq!(a.free_segments[0].size,1024);}
 #[test] fn image_cache_reuse(){let mut c=VkImageCache::default();
  let info=VkImageInfo{width:64,height:64,..Default::default()};
  let h=c.get_or_create(&info,||ImageHandle{image:9,..Default::default()});
  assert_eq!(h.image,9);c.store(info,h);
  let h2=c.get_or_create(&info,||ImageHandle{image:10,..Default::default()});
  assert_eq!(h2.image,9);assert_eq!(c.cached_count(),0);}}
