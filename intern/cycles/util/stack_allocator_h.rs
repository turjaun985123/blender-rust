//! Rust conversion of upstream Blender file `intern/cycles/util/stack_allocator.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/stack_allocator.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 147;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: allocator-API integration with containers; bump allocation modelled";

/// Fixed-capacity bump allocator: allocations come from an inline buffer,
/// falling back to the heap once it is exhausted (upstream behaviour).
pub struct StackAllocator<const SIZE:usize,T>{
 stack:Vec<Option<T>>,heap:Vec<T>,stack_used:usize}
impl<const SIZE:usize,T> Default for StackAllocator<SIZE,T>{fn default()->Self{Self::new()}}
impl<const SIZE:usize,T> StackAllocator<SIZE,T>{
 pub fn new()->Self{Self{stack:Vec::new(),heap:Vec::new(),stack_used:0}}
 pub fn capacity_stack(&self)->usize{SIZE}
 pub fn push(&mut self,v:T){if self.stack_used<SIZE{self.stack.push(Some(v));self.stack_used+=1;}
  else{self.heap.push(v);}}
 pub fn len(&self)->usize{self.stack.len()+self.heap.len()}
 pub fn is_empty(&self)->bool{self.len()==0}
 pub fn clear(&mut self){self.stack.clear();self.heap.clear();self.stack_used=0;}
 pub fn into_vec(mut self)->Vec<T>{let mut out:Vec<T>=self.stack.drain(..).flatten().collect();
  out.append(&mut self.heap);out}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let mut a=StackAllocator::<2,i32>::new();
 a.push(1);a.push(2);a.push(3);assert_eq!(a.into_vec(),vec![1,2,3]);}}
