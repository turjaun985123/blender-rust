//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionDispatcherMt.h` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionDispatcherMt.h";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written";

/// btCollisionDispatcherMt declaration: batched manifold updates.
pub struct BtCollisionDispatcherMt{
  pub batch_manifolds:Vec<Vec<usize>>,
  pub batch_updating:bool,pub grain_size:i32}
impl BtCollisionDispatcherMt{
 pub fn new(grain_size:i32)->Self{Self{
   batch_manifolds:Vec::new(),batch_updating:false,
   grain_size:if grain_size>0{grain_size}else{40}}}
 pub fn num_batches(&self,pair_count:usize)->usize{
   pair_count.div_ceil(self.grain_size as usize)}
}
impl Default for BtCollisionDispatcherMt{fn default()->Self{Self::new(40)}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn grain(){assert_eq!(BtCollisionDispatcherMt::default().grain_size,40);
   assert_eq!(BtCollisionDispatcherMt::new(40).num_batches(81),3);}}
