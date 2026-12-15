//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_texture_pool.cc`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_texture_pool.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 627;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: vkCreateImage/VMA suballocation modelled; cache ageing and segment splitting implemented";

use std::collections::HashMap;
pub fn ceil_to_multiple(v:u64,m:u64)->u64{if m==0{v}else{(v+m-1)/m*m}}
pub fn max_mip_levels(w:u32,h:u32,d:u32)->u32{
  let m=w.max(h).max(d).max(1);32-m.leading_zeros()}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)] pub struct ImageInfo{
  pub image_type:u32,pub format:u32,pub width:u32,pub height:u32,pub depth:u32,
  pub mip_levels:u32,pub layers:u32,pub samples:u32,pub usage:u32,pub tiling:u32}
impl ImageInfo{pub fn memory_requirements(&self,bytes_per_texel:u64)->(u64,u64){
    // (size, alignment) stand-in for vkGetImageMemoryRequirements.
    let mut size=0u64;
    for mip in 0..self.mip_levels.max(1){
      let w=(self.width>>mip).max(1)as u64;let h=(self.height>>mip).max(1)as u64;
      let d=(self.depth>>mip).max(1)as u64;
      size+=w*h*d*self.layers.max(1)as u64*bytes_per_texel*self.samples.max(1)as u64;}
    (ceil_to_multiple(size,256),256)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct Segment{pub allocation:u64,pub offset:u64,pub size:u64}
#[derive(Clone,Debug)] pub struct CachedImage{pub image:u64,pub allocation:u64,
  pub segment:Segment,pub unused_cycles:u32,pub views:Vec<u64>,pub name:String}
#[derive(Default)] pub struct TexturePool{cache:HashMap<ImageInfo,Vec<CachedImage>>,
  allocations:Vec<(u64,u64,Vec<Segment>)>,next_handle:u64,pub discard:Vec<u64>,
  pub users:HashMap<u64,i32>,pub total_allocated:u64}
impl TexturePool{
  pub fn new()->Self{Self{next_handle:1,..Default::default()}}
  fn alloc_handle(&mut self)->u64{let h=self.next_handle;self.next_handle+=1;h}
  fn acquire_segment(&mut self,size:u64,alignment:u64)->Segment{
    for(allocation,_,segments)in &mut self.allocations{
      for i in 0..segments.len(){let seg=segments[i];
        let aligned=ceil_to_multiple(seg.offset,alignment);
        let waste=aligned-seg.offset;
        if seg.size>=waste+size{segments.remove(i);
          if seg.size>waste+size{segments.push(Segment{allocation:*allocation,
            offset:aligned+size,size:seg.size-waste-size});}
          if waste>0{segments.push(Segment{allocation:*allocation,
            offset:seg.offset,size:waste});}
          return Segment{allocation:*allocation,offset:aligned,size};}}}
    let allocation=self.alloc_handle();
    let block=ceil_to_multiple(size.max(16*1024*1024),256);
    self.total_allocated+=block;
    self.allocations.push((allocation,block,vec![Segment{allocation,
      offset:size,size:block-size}]));
    Segment{allocation,offset:0,size} }
  pub fn acquire_texture(&mut self,info:ImageInfo,bytes_per_texel:u64,name:&str)->CachedImage{
    if let Some(v)=self.cache.get_mut(&info){if let Some(mut h)=v.pop(){
      h.unused_cycles=0;h.name=name.into();return h;}}
    let(size,alignment)=info.memory_requirements(bytes_per_texel);
    let segment=self.acquire_segment(size,alignment);
    CachedImage{image:self.alloc_handle(),allocation:segment.allocation,segment,
      unused_cycles:0,views:vec![],name:name.into()} }
  pub fn release_texture(&mut self,info:ImageInfo,image:CachedImage){
    self.cache.entry(info).or_default().push(image);}
  pub fn reset(&mut self,force_free:bool){
    let mut keep:HashMap<ImageInfo,Vec<CachedImage>>=HashMap::new();
    for(info,v)in self.cache.drain(){for mut h in v{
      h.unused_cycles+=1;
      if force_free||h.unused_cycles>2{
        self.discard.push(h.image);
        // Return segment to its allocation free list.
        for(allocation,_,segments)in &mut self.allocations{
          if *allocation==h.allocation{segments.push(h.segment);}}
      }else{keep.entry(info).or_default().push(h);}}}
    self.cache=keep;
    if force_free{for(allocation,_,_)in self.allocations.drain(..){
      self.discard.push(allocation);}self.total_allocated=0;}}
  pub fn offset_users_count(&mut self,texture:u64,offset:i32){
    *self.users.entry(texture).or_insert(0)+=offset;}
  pub fn cached_count(&self)->usize{self.cache.values().map(|v|v.len()).sum()}
  pub fn log_usage(&self)->String{format!(
    "TexturePool cached={} allocations={} total={}MiB",self.cached_count(),
    self.allocations.len(),self.total_allocated/(1024*1024))} }
#[cfg(test)] mod tests{use super::*;
 fn info()->ImageInfo{ImageInfo{width:64,height:64,depth:1,mip_levels:1,layers:1,
   samples:1,format:44,..Default::default()}}
 #[test] fn acquire_release_reuse(){let mut p=TexturePool::new();
  let t=p.acquire_texture(info(),4,"a");let img=t.image;
  p.release_texture(info(),t);assert_eq!(p.cached_count(),1);
  let t2=p.acquire_texture(info(),4,"b");assert_eq!(t2.image,img);}
 #[test] fn ageing_evicts(){let mut p=TexturePool::new();
  let t=p.acquire_texture(info(),4,"a");p.release_texture(info(),t);
  p.reset(false);p.reset(false);assert_eq!(p.cached_count(),1);
  p.reset(false);assert_eq!(p.cached_count(),0);assert!(!p.discard.is_empty());}
 #[test] fn mip_math(){assert_eq!(max_mip_levels(256,128,1),9);
  assert_eq!(ceil_to_multiple(100,256),256);}}
