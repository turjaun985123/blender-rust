//! Vector tests: construction/destruction counts, find semantics.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/base/vector_test.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/base/vector_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 207;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::cell::Cell;use std::rc::Rc;
#[derive(Clone)] pub struct Foo{pub value:i32,pub constructs:Rc<Cell<i32>>,
 pub destructs:Rc<Cell<i32>>}
impl Foo{pub fn new(value:i32,c:Rc<Cell<i32>>,d:Rc<Cell<i32>>)->Self{
 c.set(c.get()+1);Self{value,constructs:c,destructs:d}}}
impl Drop for Foo{fn drop(&mut self){self.destructs.set(self.destructs.get()+1);}}
pub fn find_index(values:&[i32],needle:i32)->Option<usize>{
 values.iter().position(|v|*v==needle)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn find_semantics(){let a=[1,5,3];
  assert_eq!(find_index(&a,1),Some(0));assert_eq!(find_index(&a,5),Some(1));
  assert_eq!(find_index(&a,3),Some(2));assert_eq!(find_index(&a,0),None);
  assert_eq!(find_index(&a,52),None);}
 #[test] fn construct_destruct_balance(){let c=Rc::new(Cell::new(0));
  let d=Rc::new(Cell::new(0));
  {let v:Vec<Foo>=(0..4).map(|i|Foo::new(i,c.clone(),d.clone())).collect();
   assert_eq!(c.get(),4);assert_eq!(v[2].value,2);}
  assert_eq!(d.get(),4);}
 #[test] fn growth_preserves(){let mut v:Vec<i32>=Vec::new();
  for i in 0..100{v.push(i);}assert_eq!(v.len(),100);assert_eq!(v[99],99);
  v.retain(|x|x%2==0);assert_eq!(v.len(),50);}}
