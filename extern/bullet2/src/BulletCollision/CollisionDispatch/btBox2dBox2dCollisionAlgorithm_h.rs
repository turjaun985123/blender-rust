//! Rust port of `extern/bullet2/src/BulletCollision/CollisionDispatch/btBox2dBox2dCollisionAlgorithm.h` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btBox2dBox2dCollisionAlgorithm.h";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default)]
pub struct BtCollisionAlgorithmConstructionInfo{
  pub dispatcher:i64,pub manifold:Option<i64>}
#[derive(Clone,Copy,Debug)]
pub struct BtManifoldContact{pub point_a:[f32;3],pub point_b:[f32;3],
  pub normal:[f32;3],pub depth:f32}

/// BtBox2dBox2dCollisionAlgorithm: owns or borrows a persistent manifold.
pub struct BtBox2dBox2dCollisionAlgorithm{pub own_manifold:bool,pub manifold:Option<i64>,
  pub construction_info:BtCollisionAlgorithmConstructionInfo}
impl BtBox2dBox2dCollisionAlgorithm{
 pub fn new(ci:BtCollisionAlgorithmConstructionInfo)->Self{
   Self{own_manifold:false,manifold:None,construction_info:ci}}
 pub fn with_manifold(manifold:Option<i64>,
     ci:BtCollisionAlgorithmConstructionInfo)->Self{
   Self{own_manifold:manifold.is_none(),manifold,construction_info:ci}}
 pub fn get_all_contact_manifolds(&self,out:&mut Vec<i64>){
   if self.own_manifold{if let Some(m)=self.manifold{out.push(m);}}}
}
/// CreateFunc: factory registered with the dispatcher.
pub struct CreateFunc{pub swapped:bool}
impl CreateFunc{
 pub fn new()->Self{Self{swapped:false}}
 pub fn create_collision_algorithm(&self,
     ci:BtCollisionAlgorithmConstructionInfo)->BtBox2dBox2dCollisionAlgorithm{
   BtBox2dBox2dCollisionAlgorithm::with_manifold(None,ci)}}
impl Default for CreateFunc{fn default()->Self{Self::new()}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn create(){let f=CreateFunc::new();
   let a=f.create_collision_algorithm(BtCollisionAlgorithmConstructionInfo::default());
   assert!(a.own_manifold);}}
