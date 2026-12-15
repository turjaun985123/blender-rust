//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btActivatingCollisionAlgorithm.cpp` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btActivatingCollisionAlgorithm.cpp";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default)]
pub struct BtCollisionAlgorithmConstructionInfo{
  pub dispatcher:i64,pub manifold:Option<i64>}
#[derive(Clone,Copy,Debug)]
pub struct BtManifoldContact{pub point_a:[f32;3],pub point_b:[f32;3],
  pub normal:[f32;3],pub depth:f32}

/// Implementation: constructors activate both bodies (original calls
/// body->activate() when the wrapper pair is supplied).
pub struct BtActivatingCollisionAlgorithmImpl{
  pub construction_info:BtCollisionAlgorithmConstructionInfo,
  pub activated:Vec<i64>}
impl BtActivatingCollisionAlgorithmImpl{
 pub fn new(ci:BtCollisionAlgorithmConstructionInfo)->Self{
   Self{construction_info:ci,activated:Vec::new()}}
 pub fn with_bodies(ci:BtCollisionAlgorithmConstructionInfo,
     body0:Option<i64>,body1:Option<i64>)->Self{
   let mut activated=Vec::new();
   if let Some(b)=body0{activated.push(b);}
   if let Some(b)=body1{activated.push(b);}
   Self{construction_info:ci,activated}}
 pub fn process_collision(&mut self,contacts:&[BtManifoldContact])->usize{
   // Base class itself adds no contacts; derived classes do.
   let _=contacts;0}
 pub fn calculate_time_of_impact(&self)->f32{1.0}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn activates(){let a=BtActivatingCollisionAlgorithmImpl::with_bodies(
   BtCollisionAlgorithmConstructionInfo::default(),Some(1),Some(2));
   assert_eq!(a.activated,vec![1,2]);}}
