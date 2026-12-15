//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionDispatcher.h` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionDispatcher.h";
pub const ORIGINAL_LINES: u32 = 169;
pub const STATUS: &str = "written-partial: btIDebugDraw hook and pool-allocator chunk layout not ported; dispatcher state, flags, create-func tables and manifold storage ported";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DispatcherFlags{StaticStaticReported=1,
  UseRelativeContactBreakingThreshold=2,
  DisableContactpoolDynamicAllocation=4}
#[derive(Clone,Copy,Debug)]
pub struct ManifoldRecord{pub body0:i64,pub body1:i64,pub contact_count:usize}
#[derive(Clone,Copy,Debug)]
pub struct PairRecord{pub proxy0:i64,pub proxy1:i64,
  pub object0:i64,pub object1:i64,pub algorithm:Option<i64>}

/// btCollisionDispatcher declaration/state.
pub struct BtCollisionDispatcher{
  pub manifolds:Vec<ManifoldRecord>,
  pub dispatcher_flags:i32,
  pub collision_algorithm_create_funcs:Vec<Option<usize>>,
  pub closest_points_create_funcs:Vec<Option<usize>>,
  pub max_proxy_types:usize,
  pub near_callback:Option<fn(&mut PairRecord)>,
  pub allocated_algorithms:Vec<bool>}
impl BtCollisionDispatcher{
 pub fn new(max_proxy_types:usize)->Self{Self{
   manifolds:Vec::new(),dispatcher_flags:0,
   collision_algorithm_create_funcs:vec![None;max_proxy_types*max_proxy_types],
   closest_points_create_funcs:vec![None;max_proxy_types*max_proxy_types],
   max_proxy_types,near_callback:None,allocated_algorithms:Vec::new()}}
 pub fn set_dispatcher_flags(&mut self,flags:i32){self.dispatcher_flags=flags;}
 pub fn get_dispatcher_flags(&self)->i32{self.dispatcher_flags}
 pub fn has_flag(&self,flag:DispatcherFlags)->bool{
   self.dispatcher_flags&(flag as i32)!=0}
 pub fn num_manifolds(&self)->usize{self.manifolds.len()}
 pub fn manifold_by_index(&self,i:usize)->Option<&ManifoldRecord>{
   self.manifolds.get(i)}
 fn table_index(&self,t0:i32,t1:i32)->usize{
   t0 as usize*self.max_proxy_types+t1 as usize}
 pub fn register_collision_create_func(&mut self,t0:i32,t1:i32,func:usize){
   let i=self.table_index(t0,t1);
   if i<self.collision_algorithm_create_funcs.len(){
     self.collision_algorithm_create_funcs[i]=Some(func);}}
 pub fn register_closest_points_create_func(&mut self,t0:i32,t1:i32,func:usize){
   let i=self.table_index(t0,t1);
   if i<self.closest_points_create_funcs.len(){
     self.closest_points_create_funcs[i]=Some(func);}}
 pub fn create_func(&self,t0:i32,t1:i32,closest:bool)->Option<usize>{
   let table=if closest{&self.closest_points_create_funcs}
     else{&self.collision_algorithm_create_funcs};
   table.get(self.table_index(t0,t1)).copied().flatten()}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn flags_and_table(){let mut d=BtCollisionDispatcher::new(16);
   d.set_dispatcher_flags(DispatcherFlags::StaticStaticReported as i32);
   assert!(d.has_flag(DispatcherFlags::StaticStaticReported));
   d.register_collision_create_func(2,3,7);
   assert_eq!(d.create_func(2,3,false),Some(7));
   assert_eq!(d.create_func(3,2,false),None);}}
