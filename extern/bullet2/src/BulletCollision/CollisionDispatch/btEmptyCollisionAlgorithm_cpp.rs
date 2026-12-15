//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btEmptyCollisionAlgorithm.cpp` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btEmptyCollisionAlgorithm.cpp";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written";

/// The .cpp only defines the constructor/destructor and the three no-op
/// overrides; they are ported here as free functions mirroring each symbol.
pub fn empty_process_collision(){}
pub fn empty_calculate_time_of_impact()->f32{1.0}
pub fn empty_get_all_contact_manifolds()->Vec<usize>{Vec::new()}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct EmptyCollisionAlgorithmImpl;
impl EmptyCollisionAlgorithmImpl{
 pub fn new()->Self{Self}
 pub fn process_collision(&mut self){empty_process_collision()}
 pub fn calculate_time_of_impact(&self)->f32{empty_calculate_time_of_impact()}
 pub fn all_contact_manifolds(&self)->Vec<usize>{empty_get_all_contact_manifolds()}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn symbols(){assert_eq!(empty_calculate_time_of_impact(),1.0);assert!(empty_get_all_contact_manifolds().is_empty());}}
