//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btActivatingCollisionAlgorithm.h` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btActivatingCollisionAlgorithm.h";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default)]
pub struct BtCollisionAlgorithmConstructionInfo{
  pub dispatcher:i64,pub manifold:Option<i64>}
#[derive(Clone,Copy,Debug)]
pub struct BtManifoldContact{pub point_a:[f32;3],pub point_b:[f32;3],
  pub normal:[f32;3],pub depth:f32}

/// btActivatingCollisionAlgorithm: base that wakes bodies on contact.
pub struct BtActivatingCollisionAlgorithm{
  pub construction_info:BtCollisionAlgorithmConstructionInfo,
  pub body0:i64,pub body1:i64}
impl BtActivatingCollisionAlgorithm{
 pub fn new(ci:BtCollisionAlgorithmConstructionInfo)->Self{
   Self{construction_info:ci,body0:0,body1:0}}
 pub fn with_bodies(ci:BtCollisionAlgorithmConstructionInfo,b0:i64,b1:i64)->Self{
   Self{construction_info:ci,body0:b0,body1:b1}}
 /// Bodies that must be activated when this algorithm runs.
 pub fn bodies_to_activate(&self)->[i64;2]{[self.body0,self.body1]}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn bodies(){let a=BtActivatingCollisionAlgorithm::with_bodies(
   BtCollisionAlgorithmConstructionInfo::default(),3,4);
   assert_eq!(a.bodies_to_activate(),[3,4]);}}
