//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btOverlappingPairCallback.h` (Bullet Physics, bundled in Blender `extern/bullet2`).
//! Third-party license: zlib license, Copyright (c) 2003-2019 Erwin Coumans
//! (Bullet Continuous Collision Detection and Physics Library). Altered
//! source version: reimplemented in Rust, not the original C++.
//! Self-contained: no cross-file wiring yet (dedupe at integration).

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btOverlappingPairCallback.h";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

/// btOverlappingPairCallback: broadphase -> pair-cache notifications.
/// Proxy ids stand in for btBroadphaseProxy pointers.
pub trait BtOverlappingPairCallback{
  /// Returns pair index, or None if the pair was filtered out.
  fn add_overlapping_pair(&mut self,proxy0:i64,proxy1:i64)->Option<usize>;
  fn remove_overlapping_pair(&mut self,proxy0:i64,proxy1:i64,dispatcher:i64)->bool;
  fn remove_overlapping_pairs_containing_proxy(&mut self,proxy:i64,dispatcher:i64);
}
#[cfg(test)]mod tests{use super::*;
 struct Log(Vec<(i64,i64)>);
 impl BtOverlappingPairCallback for Log{
  fn add_overlapping_pair(&mut self,a:i64,b:i64)->Option<usize>{self.0.push((a,b));Some(self.0.len()-1)}
  fn remove_overlapping_pair(&mut self,_a:i64,_b:i64,_d:i64)->bool{true}
  fn remove_overlapping_pairs_containing_proxy(&mut self,_p:i64,_d:i64){}}
 #[test]fn callback(){let mut l=Log(vec![]);assert_eq!(l.add_overlapping_pair(1,2),Some(0));}}
