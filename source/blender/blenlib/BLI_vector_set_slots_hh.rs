//! Rust port of upstream Blender file `source/blender/blenlib/BLI_vector_set_slots.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_vector_set_slots.hh";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written";

use std::marker::PhantomData;
/// Slot storing only the key index; empty = -1, removed = -2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SimpleVectorSetSlot<Key, IndexT = i64> {
  state: IndexT, _key: PhantomData<Key> }
pub const SLOT_EMPTY: i64 = -1;
pub const SLOT_REMOVED: i64 = -2;
impl<Key> SimpleVectorSetSlot<Key, i64> {
  pub fn new() -> Self { Self { state: SLOT_EMPTY, _key: PhantomData } }
  pub fn is_occupied(&self) -> bool { self.state >= 0 }
  pub fn is_empty(&self) -> bool { self.state == SLOT_EMPTY }
  pub fn is_removed(&self) -> bool { self.state == SLOT_REMOVED }
  pub fn index(&self) -> i64 { assert!(self.is_occupied()); self.state }
  pub fn contains<ForwardKey>(&self, key: &ForwardKey,
      is_equal: impl Fn(&ForwardKey, &Key) -> bool, _hash: u64, keys: &[Key]) -> bool {
    if self.state >= 0 { is_equal(key, &keys[self.state as usize]) } else { false } }
  pub fn occupy(&mut self, index: i64, _hash: u64) {
    assert!(!self.is_occupied()); self.state = index; }
  pub fn update_index(&mut self, index: i64) {
    assert!(self.is_occupied()); self.state = index; }
  pub fn remove(&mut self) { assert!(self.is_occupied()); self.state = SLOT_REMOVED; }
  pub fn has_index(&self, index: i64) -> bool { self.state == index }
  pub fn get_hash(&self, key: &Key, hash: impl Fn(&Key) -> u64) -> u64 {
    assert!(self.is_occupied()); hash(key) }
}
impl<Key> Default for SimpleVectorSetSlot<Key, i64> { fn default() -> Self { Self::new() } }
pub type DefaultVectorSetSlot<Key> = SimpleVectorSetSlot<Key, i64>;
#[cfg(test)] mod tests { use super::*;
 #[test] fn slot() { let mut s = SimpleVectorSetSlot::<i32>::new();
   assert!(s.is_empty()); s.occupy(3, 0); assert_eq!(s.index(), 3);
   assert!(s.contains(&9, |a, b| a == b, 0, &[0,0,0,9]));
   s.remove(); assert!(s.is_removed()); } }
