//! Scoped pointer tests: destruction on reset/drop counted via a tag type.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/base/scoped_ptr_test.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/base/scoped_ptr_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 79;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::cell::Cell;
use std::rc::Rc;
pub struct FreeMe{pub frees:Rc<Cell<i32>>,pub tag:i32}
impl Drop for FreeMe{fn drop(&mut self){self.frees.set(self.frees.get()+1);}}
pub struct ScopedPtr<T>{inner:Option<Box<T>>}
impl<T> ScopedPtr<T>{
 pub fn new(v:T)->Self{Self{inner:Some(Box::new(v))}}
 pub fn reset(&mut self,v:Option<T>){self.inner=v.map(Box::new);}
 pub fn get(&self)->Option<&T>{self.inner.as_deref()}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn frees_on_reset_and_drop(){let frees=Rc::new(Cell::new(0));
  {let mut p=ScopedPtr::new(FreeMe{frees:frees.clone(),tag:123});
   assert_eq!(p.get().unwrap().tag,123);
   p.reset(Some(FreeMe{frees:frees.clone(),tag:7}));
   assert_eq!(frees.get(),1);}
  assert_eq!(frees.get(),2);}
 #[test] fn array_frees_all(){let frees=Rc::new(Cell::new(0));
  {let _v:Vec<FreeMe>=(0..3).map(|i|FreeMe{frees:frees.clone(),tag:i}).collect();}
  assert_eq!(frees.get(),3);}}
