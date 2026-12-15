//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btDispatcher.h` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btDispatcher.h";
pub const ORIGINAL_LINES: u32 = 110;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DispatchFunc{Discrete=1,Continuous=2}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EbtDispatcherQueryType{ContactPointAlgorithms=1,ClosestPointAlgorithms=2}
/// btDispatcherInfo with the original constructor defaults.
#[derive(Clone,Debug)]
pub struct BtDispatcherInfo{pub time_step:f32,pub step_count:i32,
  pub dispatch_func:DispatchFunc,pub time_of_impact:f32,
  pub use_continuous:bool,pub enable_sat_convex:bool,pub enable_spu:bool,
  pub use_epa:bool,pub allowed_ccd_penetration:f32,
  pub use_convex_conservative_distance_util:bool,
  pub convex_conservative_distance_threshold:f32,
  pub deterministic_overlapping_pairs:bool}
impl Default for BtDispatcherInfo{fn default()->Self{Self{
  time_step:0.0,step_count:0,dispatch_func:DispatchFunc::Discrete,
  time_of_impact:1.0,use_continuous:true,enable_sat_convex:false,
  enable_spu:true,use_epa:true,allowed_ccd_penetration:0.04,
  use_convex_conservative_distance_util:false,
  convex_conservative_distance_threshold:0.0,
  deterministic_overlapping_pairs:false}}}
/// btDispatcher interface. Object/manifold/algorithm handles are ids here;
/// concrete types live in their own modules (integration dedupes).
pub trait BtDispatcher{
  fn find_algorithm(&mut self,body0:i64,body1:i64,shared_manifold:Option<i64>,
    query:EbtDispatcherQueryType)->Option<i64>;
  fn get_new_manifold(&mut self,body0:i64,body1:i64)->i64;
  fn release_manifold(&mut self,manifold:i64);
  fn clear_manifold(&mut self,manifold:i64);
  fn needs_collision(&self,body0:i64,body1:i64)->bool;
  fn needs_response(&self,body0:i64,body1:i64)->bool;
  fn dispatch_all_collision_pairs(&mut self,pair_cache:i64,info:&BtDispatcherInfo);
  fn allocate_collision_algorithm(&mut self,size:usize)->i64;
  fn free_collision_algorithm(&mut self,algorithm:i64);
  fn num_manifolds(&self)->usize;
  fn manifold_by_index(&self,index:usize)->Option<i64>;
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn defaults(){let d=BtDispatcherInfo::default();
   assert_eq!(d.dispatch_func,DispatchFunc::Discrete);
   assert!((d.allowed_ccd_penetration-0.04).abs()<1e-9);}}
