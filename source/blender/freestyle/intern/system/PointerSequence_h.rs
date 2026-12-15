//! Rust port of `source/blender/freestyle/intern/system/PointerSequence.h` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/system/PointerSequence.h";
pub const ORIGINAL_LINES: u32 = 80;
pub const STATUS: &str = "written-partial: owning pointers as Vec<usize> indices";
#[derive(Clone,Debug,Default)] pub struct PointerSequence{items:Vec<usize>}
impl PointerSequence{pub fn push(&mut self,id:usize){self.items.push(id);}pub fn len(&self)->usize{self.items.len()}pub fn is_empty(&self)->bool{self.items.is_empty()}pub fn clear(&mut self){self.items.clear();}pub fn iter(&self)->std::slice::Iter<'_,usize>{self.items.iter()}pub fn get(&self,i:usize)->Option<usize>{self.items.get(i).copied()}}
#[cfg(test)] mod tests{use super::*;#[test] fn p(){let mut s=PointerSequence::default();s.push(3);assert_eq!(s.get(0),Some(3));}}
