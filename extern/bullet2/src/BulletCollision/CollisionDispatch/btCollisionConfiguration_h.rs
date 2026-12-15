//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionConfiguration.h` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionConfiguration.h";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written";

/// btPoolAllocator: fixed-size block pool (manifold/algorithm pools).
pub struct BtPoolAllocator{pub element_size:usize,pub max_elements:usize,
  free_list:Vec<usize>,pub allocated:usize}
impl BtPoolAllocator{
 pub fn new(element_size:usize,max_elements:usize)->Self{
   Self{element_size,max_elements,
     free_list:(0..max_elements).rev().collect(),allocated:0}}
 pub fn allocate(&mut self)->Option<usize>{
   let slot=self.free_list.pop()?;self.allocated+=1;Some(slot)}
 pub fn free(&mut self,slot:usize){self.free_list.push(slot);
   self.allocated=self.allocated.saturating_sub(1);}
 pub fn valid_count(&self)->usize{self.allocated}
}
/// btCollisionConfiguration interface.
pub trait BtCollisionConfiguration{
  fn persistent_manifold_pool(&mut self)->&mut BtPoolAllocator;
  fn collision_algorithm_pool(&mut self)->&mut BtPoolAllocator;
  fn collision_algorithm_create_func(&self,proxy_type0:i32,proxy_type1:i32)
    ->Option<usize>;
  fn closest_points_algorithm_create_func(&self,proxy_type0:i32,proxy_type1:i32)
    ->Option<usize>;
}
/// Default configuration with two pools and a create-func table.
pub struct DefaultCollisionConfiguration{
  pub manifold_pool:BtPoolAllocator,pub algorithm_pool:BtPoolAllocator,
  pub create_funcs:Vec<Option<usize>>,pub closest_funcs:Vec<Option<usize>>,
  pub max_proxy_types:usize}
impl DefaultCollisionConfiguration{
 pub fn new(max_proxy_types:usize)->Self{
   Self{manifold_pool:BtPoolAllocator::new(256,4096),
     algorithm_pool:BtPoolAllocator::new(256,4096),
     create_funcs:vec![None;max_proxy_types*max_proxy_types],
     closest_funcs:vec![None;max_proxy_types*max_proxy_types],
     max_proxy_types}}
 pub fn register_create_func(&mut self,t0:i32,t1:i32,func:usize){
   let i=t0 as usize*self.max_proxy_types+t1 as usize;
   if i<self.create_funcs.len(){self.create_funcs[i]=Some(func);}}
}
impl BtCollisionConfiguration for DefaultCollisionConfiguration{
 fn persistent_manifold_pool(&mut self)->&mut BtPoolAllocator{&mut self.manifold_pool}
 fn collision_algorithm_pool(&mut self)->&mut BtPoolAllocator{&mut self.algorithm_pool}
 fn collision_algorithm_create_func(&self,t0:i32,t1:i32)->Option<usize>{
   self.create_funcs.get(t0 as usize*self.max_proxy_types+t1 as usize).copied().flatten()}
 fn closest_points_algorithm_create_func(&self,t0:i32,t1:i32)->Option<usize>{
   self.closest_funcs.get(t0 as usize*self.max_proxy_types+t1 as usize).copied().flatten()}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn pool(){let mut p=BtPoolAllocator::new(64,2);
   assert!(p.allocate().is_some());assert!(p.allocate().is_some());
   assert!(p.allocate().is_none());p.free(0);assert!(p.allocate().is_some());}}
