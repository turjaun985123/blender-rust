//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionCreateFunc.h` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btCollisionCreateFunc.h";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default)]
pub struct BtCollisionAlgorithmConstructionInfo{
  pub dispatcher:i64,pub manifold:Option<i64>}
/// btCollisionAlgorithmCreateFunc: factory with swapped-pair flag.
pub struct BtCollisionAlgorithmCreateFunc{pub swapped:bool}
impl BtCollisionAlgorithmCreateFunc{
 pub fn new()->Self{Self{swapped:false}}
 /// Base implementation returns no algorithm (original returns 0).
 pub fn create_collision_algorithm(&self,
   _ci:&BtCollisionAlgorithmConstructionInfo,_body0:i64,_body1:i64)
   ->Option<i64>{None}
}
impl Default for BtCollisionAlgorithmCreateFunc{fn default()->Self{Self::new()}}
/// Concrete factory wrapping a closure-like function pointer.
pub struct FnCreateFunc{
  pub swapped:bool,
  pub create:fn(&BtCollisionAlgorithmConstructionInfo,i64,i64)->Option<i64>}
impl FnCreateFunc{
 pub fn create_collision_algorithm(&self,
   ci:&BtCollisionAlgorithmConstructionInfo,b0:i64,b1:i64)->Option<i64>{
   if self.swapped{(self.create)(ci,b1,b0)}else{(self.create)(ci,b0,b1)}}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn base_returns_none(){let f=BtCollisionAlgorithmCreateFunc::new();
   assert!(f.create_collision_algorithm(
     &BtCollisionAlgorithmConstructionInfo::default(),1,2).is_none());}}
