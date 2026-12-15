//! Rust conversion of upstream Blender file `intern/cycles/util/vector.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/vector.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 41;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GuardedAllocator memory tracking; plain Vec wrapper";

/// Vec wrapper with explicit free_memory (upstream uses a guarded allocator).
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct Vector<T>{inner:Vec<T>}
impl<T> Vector<T>{
 pub fn new()->Self{Self{inner:Vec::new()}}
 pub fn with_capacity(n:usize)->Self{Self{inner:Vec::with_capacity(n)}}
 pub fn push_back(&mut self,v:T){self.inner.push(v);}
 pub fn pop_back(&mut self)->Option<T>{self.inner.pop()}
 pub fn size(&self)->usize{self.inner.len()}
 pub fn len(&self)->usize{self.inner.len()}
 pub fn empty(&self)->bool{self.inner.is_empty()}
 pub fn clear(&mut self){self.inner.clear();}
 pub fn free_memory(&mut self){self.inner.clear();self.inner.shrink_to_fit();}
 pub fn resize(&mut self,n:usize)where T:Clone+Default{self.inner.resize(n,T::default());}
 pub fn reserve(&mut self,n:usize){self.inner.reserve(n);}
 pub fn as_slice(&self)->&[T]{&self.inner}
 pub fn into_std_vec(self)->Vec<T>{self.inner}}
impl<T> From<Vec<T>> for Vector<T>{fn from(v:Vec<T>)->Self{Self{inner:v}}}
impl<T> std::ops::Deref for Vector<T>{type Target=[T];fn deref(&self)->&[T]{&self.inner}}
impl<T> std::ops::DerefMut for Vector<T>{fn deref_mut(&mut self)->&mut [T]{&mut self.inner}}
impl<T> IntoIterator for Vector<T>{type Item=T;type IntoIter=std::vec::IntoIter<T>;
 fn into_iter(self)->Self::IntoIter{self.inner.into_iter()}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let mut v=Vector::new();
 v.push_back(1);v.push_back(2);assert_eq!(v.size(),2);v.free_memory();assert!(v.empty());}}
