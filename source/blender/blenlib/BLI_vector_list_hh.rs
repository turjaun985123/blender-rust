// Rust port of upstream Blender file `source/blender/blenlib/BLI_vector_list.hh` (commit 7d892b4e).
// Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_vector_list.hh";
pub const ORIGINAL_LINES: u32 = 303;
pub const STATUS: &str = "written";

/// Append-only list in geometrically growing chunks (CapacityStart doubling
/// to CapacityMax, then linear), keeping element addresses stable in spirit.
pub struct VectorList<T, const CAPACITY_START: usize = 32, const CAPACITY_MAX: usize = 4096> {
  vectors: Vec<Vec<T>>, capacities: Vec<usize>, used_vectors: usize, size: usize }
impl<T, const CS: usize, const CM: usize> VectorList<T, CS, CM> {
  pub fn new() -> Self { assert!(CS.is_power_of_two() && CM.is_power_of_two() && CS <= CM);
    let mut s = Self { vectors: Vec::new(), capacities: Vec::new(), used_vectors: 0, size: 0 };
    s.append_vector(); s.used_vectors = 1; s }
  fn append_vector(&mut self) {
    let cap = self.next_vector_capacity();
    let mut v = Vec::new(); v.reserve(cap); self.vectors.push(v);
    self.capacities.push(cap); }
  fn next_vector_capacity(&self) -> usize {
    // Intended chunk capacities, tracked explicitly: `Vec::capacity()`
    // may exceed the requested reserve (e.g. reserve(2) for i32 yields
    // capacity 4), and `global_index_to_index_pair` assumes the exact
    // geometric sequence CS, 2*CS, ..., CM, CM, ...
    if self.capacities.is_empty() { CS }
    else { (self.capacities.last().unwrap() * 2).min(CM) } }
  fn ensure_space_for_one(&mut self) -> &mut Vec<T> {
    if self.vectors[self.used_vectors - 1].len() == self.capacities[self.used_vectors - 1] {
      if self.used_vectors == self.vectors.len() { self.append_vector(); }
      self.used_vectors += 1; }
    &mut self.vectors[self.used_vectors - 1] }
  pub fn append(&mut self, value: T) {
    self.ensure_space_for_one().push(value); self.size += 1; }
  pub fn first(&self) -> &T { assert!(self.size > 0); &self.vectors[0][0] }
  pub fn last(&self) -> &T { assert!(self.size > 0);
    self.vectors[self.used_vectors - 1].last().unwrap() }
  pub fn size(&self) -> usize { self.size }
  pub fn is_empty(&self) -> bool { self.size == 0 }
  pub fn clear(&mut self) { for v in &mut self.vectors { v.clear(); }
    self.used_vectors = 1; self.size = 0; }
  pub fn clear_and_shrink(&mut self) { self.vectors.clear(); self.capacities.clear();
    self.append_vector(); self.used_vectors = 1; self.size = 0; }
  fn global_index_to_index_pair(&self, index: usize) -> (usize, usize) {
    assert!(index < self.size);
    let log2 = |v: usize| 31 - (v as u32).leading_zeros() as usize;
    let geometric_sum = |i: usize| CS * ((2 << i) - 1);
    let geometric_steps = log2(CM) - log2(CS) + 1;
    let geometric_total = geometric_sum(geometric_steps - 1);
    if index < geometric_total {
      let a = log2(index / CS + 1);
      let b = if a > 0 { index - geometric_sum(a - 1) } else { index };
      (a, b)
    } else {
      let linear = index - geometric_total;
      (geometric_steps + linear / CM, linear % CM) } }
  pub fn get(&self, index: usize) -> &T {
    let (a, b) = self.global_index_to_index_pair(index); &self.vectors[a][b] }
  pub fn get_mut(&mut self, index: usize) -> &mut T {
    let (a, b) = self.global_index_to_index_pair(index); &mut self.vectors[a][b] }
  pub fn iter(&self) -> impl Iterator<Item = &T> {
    self.vectors[..self.used_vectors].iter().flat_map(|v| v.iter()) }
  pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
    let used = self.used_vectors;
    self.vectors[..used].iter_mut().flat_map(|v| v.iter_mut()) }
}
impl<T, const CS: usize, const CM: usize> Default for VectorList<T, CS, CM> {
  fn default() -> Self { Self::new() } }
impl<T, const CS: usize, const CM: usize> std::ops::Index<usize> for VectorList<T, CS, CM> {
  type Output = T; fn index(&self, i: usize) -> &T { self.get(i) } }
impl<T, const CS: usize, const CM: usize> std::ops::IndexMut<usize> for VectorList<T, CS, CM> {
  fn index_mut(&mut self, i: usize) -> &mut T { self.get_mut(i) } }
#[cfg(test)] mod tests { use super::*;
 #[test] fn list() { let mut l = VectorList::<i32, 2, 8>::new();
   for i in 0..100 { l.append(i); }
   assert_eq!(l.size(), 100); assert_eq!(l[0], 0); assert_eq!(l[99], 99);
   assert_eq!(l.iter().sum::<i32>(), 4950); l.clear(); assert!(l.is_empty()); } }
