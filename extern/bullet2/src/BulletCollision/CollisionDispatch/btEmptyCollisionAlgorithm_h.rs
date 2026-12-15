//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btEmptyCollisionAlgorithm.h` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btEmptyCollisionAlgorithm.h";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written";

/// btEmptyCollisionAlgorithm: the no-op algorithm registered for shape pairs
/// that never collide (empty shapes, concave-vs-concave, ...).
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct EmptyCollisionAlgorithm;
impl EmptyCollisionAlgorithm{
 pub fn new()->Self{Self}
 /// processCollision: deliberately does nothing, reports no manifolds.
 pub fn process_collision(&mut self){}
 pub fn calculate_time_of_impact(&self)->f32{1.0} // never impacts
 pub fn all_contact_manifolds(&self)->Vec<usize>{Vec::new()}
 pub fn create()->Self{Self}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn no_op(){let mut a=EmptyCollisionAlgorithm::create();a.process_collision();
  assert_eq!(a.calculate_time_of_impact(),1.0);assert!(a.all_contact_manifolds().is_empty());}}
