//! Rust port of Bullet Physics `extern/bullet2/src/BulletCollision/CollisionDispatch/btGhostObject.cpp` as vendored in Blender.
//! Bullet is (c) Erwin Coumans and contributors, zlib licence; this is an
//! independent reimplementation of its public types and behaviour, with no
//! copied C/C++ text. Self-contained: sibling modules are not wired yet.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/CollisionDispatch/btGhostObject.cpp";
pub const ORIGINAL_LINES: u32 = 166;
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

/// btGhostObject::convexSweepTest / rayTest iterate the overlapping objects
/// and test each; here the iteration + filter core with a caller predicate
/// standing in for the per-object sweep.
pub fn sweep_overlapping<F:FnMut(u32)->bool>(ghost:&GhostObject,mut test:F)->Vec<u32>{
 ghost.overlapping_objects.iter().copied().filter(|o|test(*o)).collect()}
/// checkCollideWithOverride: ghosts skip collision response against objects
/// when ignore_collision_check is set; otherwise the filter decides.
pub fn check_collide_with(ghost:&GhostObject,other_group:i32,other_mask:i32,own_group:i32,own_mask:i32)->bool{
 if ghost.ignore_collision_check{return false;}
 (own_group&other_mask)!=0&&(other_group&own_mask)!=0}
#[cfg(test)]mod tests{use super::*;
 #[test]fn sweep_and_filter(){let mut g=GhostObject::new();g.add_overlapping_object_internal(1);g.add_overlapping_object_internal(2);
  assert_eq!(sweep_overlapping(&g,|o|o==2),vec![2]);
  assert!(check_collide_with(&g,1,-1,1,-1));g.set_ignore_collision_check(true);
  assert!(!check_collide_with(&g,1,-1,1,-1));}}
