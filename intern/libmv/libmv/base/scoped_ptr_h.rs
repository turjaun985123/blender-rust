//! scoped_ptr/scoped_array: unique ownership, reset, indexing (Box/Vec stand-ins).
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/base/scoped_ptr.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/base/scoped_ptr.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 107;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Debug)] pub struct ScopedPtr<T>{inner:Option<Box<T>>}
impl<T> ScopedPtr<T>{
 pub fn new(value:T)->Self{Self{inner:Some(Box::new(value))}}
 pub fn null()->Self{Self{inner:None}}
 pub fn get(&self)->Option<&T>{self.inner.as_deref()}
 pub fn get_mut(&mut self)->Option<&mut T>{self.inner.as_deref_mut()}
 pub fn reset(&mut self,value:Option<T>)->Option<T>{
  let old=self.inner.take().map(|b|*b);self.inner=value.map(Box::new);old}
 pub fn release(&mut self)->Option<T>{self.inner.take().map(|b|*b)}
 pub fn is_null(&self)->bool{self.inner.is_none()}
}
impl<T:PartialEq> PartialEq for ScopedPtr<T>{
 fn eq(&self,other:&Self)->bool{self.get()==other.get()}}
#[derive(Debug)] pub struct ScopedArray<T>{inner:Vec<T>}
impl<T> ScopedArray<T>{
 pub fn new(values:Vec<T>)->Self{Self{inner:values}}
 pub fn len(&self)->usize{self.inner.len()}
 pub fn is_empty(&self)->bool{self.inner.is_empty()}
 pub fn get(&self,i:usize)->Option<&T>{self.inner.get(i)}
 pub fn reset(&mut self,values:Vec<T>)->Vec<T>{
  std::mem::replace(&mut self.inner,values)}
 pub fn as_slice(&self)->&[T]{&self.inner}
}
impl<T> std::ops::Index<usize> for ScopedArray<T>{
 type Output=T;fn index(&self,i:usize)->&T{&self.inner[i]}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn scoped(){let mut p=ScopedPtr::new(5);assert_eq!(p.get(),Some(&5));
  assert_eq!(p.reset(Some(6)),Some(5));assert_eq!(p.release(),Some(6));
  assert!(p.is_null());
  let mut a=ScopedArray::new(vec![1,2,3]);assert_eq!(a[1],2);
  assert_eq!(a.reset(vec![9]),vec![1,2,3]);assert_eq!(a.len(),1);}}
