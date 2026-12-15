//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btGhostObject.h` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btGhostObject.h";
pub const ORIGINAL_LINES: u32 = 162;
pub const STATUS: &str = "written";

/// btGhostObject core: a collision object that only tracks overlaps.
/// Overlapping objects are kept in insertion order, de-duplicated, exactly
/// like btAlignedObjectArray<btCollisionObject*> m_overlappingObjects.
#[derive(Clone,Debug,Default)]
pub struct GhostObject{
 pub overlapping_objects:Vec<u32>,
 pub ignore_collision_check:bool,
}
impl GhostObject{
 pub fn new()->Self{Self::default()}
 pub fn num_overlapping_objects(&self)->usize{self.overlapping_objects.len()}
 pub fn overlapping_object(&self,index:usize)->Option<u32>{self.overlapping_objects.get(index).copied()}
 pub fn add_overlapping_object_internal(&mut self,other:u32){
   if !self.overlapping_objects.contains(&other){self.overlapping_objects.push(other);}}
 pub fn remove_overlapping_object_internal(&mut self,other:u32){
   if let Some(i)=self.overlapping_objects.iter().position(|o|*o==other){
     // upstream swap-removes via remove() on the aligned array
     self.overlapping_objects.swap_remove(i);}}
 pub fn set_ignore_collision_check(&mut self,ignore:bool){self.ignore_collision_check=ignore;}
 pub fn get_ignore_collision_check(&self)->bool{self.ignore_collision_check}
}
/// btGhostPairCallback logic: on pair add/remove, notify every ghost involved.
/// Returns the (ghost, other, added) notifications to apply.
pub fn ghost_pair_notifications(ghosts:&[u32],a:u32,b:u32,added:bool)->Vec<(u32,u32,bool)>{
 let mut out=Vec::new();
 if ghosts.contains(&a){out.push((a,b,added));}
 if ghosts.contains(&b){out.push((b,a,added));}
 out}

/// btPairCachingGhostObject: ghost that also caches its broadphase pairs.
#[derive(Clone,Debug,Default)]
pub struct PairCachingGhostObject{
 pub ghost:GhostObject,
 pub cached_pairs:Vec<(u32,u32)>, // (other object, manifold id or u32::MAX)
}
impl PairCachingGhostObject{
 pub fn new()->Self{Self::default()}
 pub fn add_overlapping_object_internal(&mut self,other:u32){
   self.ghost.add_overlapping_object_internal(other);
   if !self.cached_pairs.iter().any(|(o,_)|*o==other){self.cached_pairs.push((other,u32::MAX));}}
 pub fn remove_overlapping_object_internal(&mut self,other:u32){
   self.ghost.remove_overlapping_object_internal(other);
   self.cached_pairs.retain(|(o,_)|*o!=other);}
 pub fn num_overlapping_objects(&self)->usize{self.ghost.num_overlapping_objects()}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn overlap_tracking(){let mut g=PairCachingGhostObject::new();
  g.add_overlapping_object_internal(5);g.add_overlapping_object_internal(5);g.add_overlapping_object_internal(6);
  assert_eq!(g.num_overlapping_objects(),2);
  g.remove_overlapping_object_internal(5);assert_eq!(g.num_overlapping_objects(),1);
  assert_eq!(ghost_pair_notifications(&[1],1,2,true),vec![(1,2,true)]);}}
