//! Rust conversion of upstream Blender file `intern/cycles/util/unique_ptr_vector.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/unique_ptr_vector.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 269;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Vector of uniquely-owned elements, possibly null (Option<Box<T>>).
#[derive(Clone,Debug,Default)] pub struct UniquePtrVector<T>{data:Vec<Option<Box<T>>>}
impl<T> UniquePtrVector<T>{
 pub fn new()->Self{Self{data:Vec::new()}}
 pub fn get(&self,i:usize)->Option<&T>{self.data[i].as_deref()}
 pub fn get_mut(&mut self,i:usize)->Option<&mut T>{self.data[i].as_deref_mut()}
 pub fn steal(&mut self,i:usize)->Option<Box<T>>{self.data[i].take()}
 pub fn back(&self)->Option<&T>{self.data.last().and_then(|o|o.as_deref())}
 pub fn push_back(&mut self,value:Option<Box<T>>){self.data.push(value);}
 pub fn push(&mut self,value:T){self.data.push(Some(Box::new(value)));}
 pub fn replace(&mut self,i:usize,value:Option<Box<T>>){self.data[i]=value;}
 pub fn resize(&mut self,new_size:usize){self.data.resize_with(new_size,||None);}
 pub fn empty(&self)->bool{self.data.is_empty()}
 pub fn size(&self)->usize{self.data.len()}
 pub fn len(&self)->usize{self.data.len()}
 pub fn clear(&mut self){self.data.clear();}
 pub fn free_memory(&mut self){self.data.clear();self.data.shrink_to_fit();}
 pub fn reserve(&mut self,n:usize){self.data.reserve(n);}
 pub fn iter(&self)->impl Iterator<Item=Option<&T>>{self.data.iter().map(|o|o.as_deref())}
 pub fn iter_present(&self)->impl Iterator<Item=&T>{self.data.iter().filter_map(|o|o.as_deref())}}
impl<T> std::ops::Index<usize> for UniquePtrVector<T>{type Output=Option<Box<T>>;
 fn index(&self,i:usize)->&Self::Output{&self.data[i]}}
impl<T> IntoIterator for UniquePtrVector<T>{type Item=Option<Box<T>>;
 type IntoIter=std::vec::IntoIter<Option<Box<T>>>;
 fn into_iter(self)->Self::IntoIter{self.data.into_iter()}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){
 let mut v=UniquePtrVector::new();v.push(1);v.push_back(None);v.push(3);
 assert_eq!(v.size(),3);assert_eq!(v.get(0),Some(&1));assert_eq!(v.get(1),None);
 assert_eq!(v.steal(2).map(|b|*b),Some(3));assert_eq!(v.iter_present().count(),1);}}
