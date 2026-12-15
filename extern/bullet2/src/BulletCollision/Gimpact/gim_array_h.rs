//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/gim_array.h` (Blender upstream 7d892b4e).
//! License: GIMPACT tri-license LGPL/zlib/BSD (Francisco Leon Najera, 2006). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/gim_array.h";
pub const ORIGINAL_LINES: u32 = 318;
pub const STATUS: &str = "written-partial: allocator-policy template parameters and raw reserve growth not ported; gim_array container semantics ported";
/// gim_array<T>: growable array with explicit reserve/capacity control.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct GimArray<T>{data:Vec<T>}
impl<T> GimArray<T>{pub fn new()->Self{Self{data:Vec::new()}}
 pub fn with_capacity(cap:usize)->Self{Self{data:Vec::with_capacity(cap)}}
 pub fn size(&self)->usize{self.data.len()}
 pub fn capacity(&self)->usize{self.data.capacity()}
 pub fn is_empty(&self)->bool{self.data.is_empty()}
 pub fn reserve(&mut self,cap:usize){
  if cap>self.data.capacity(){self.data.reserve(cap-self.data.len());}}
 pub fn push_back(&mut self,v:T){self.data.push(v);}
 pub fn pop_back(&mut self)->Option<T>{self.data.pop()}
 pub fn clear(&mut self){self.data.clear();}
 pub fn erase(&mut self,index:usize)->Option<T>{
  if index<self.data.len(){Some(self.data.remove(index))}else{None}}
 pub fn insert(&mut self,index:usize,v:T){
  let i=index.min(self.data.len());self.data.insert(i,v);}
 pub fn get(&self,index:usize)->Option<&T>{self.data.get(index)}
 pub fn get_mut(&mut self,index:usize)->Option<&mut T>{self.data.get_mut(index)}
 pub fn as_slice(&self)->&[T]{&self.data}
 pub fn iter(&self)->std::slice::Iter<'_,T>{self.data.iter()}}
impl<T:Clone> GimArray<T>{
 pub fn resize(&mut self,new_size:usize,fill:T){self.data.resize(new_size,fill);}
 pub fn append(&mut self,other:&[T]){self.data.extend_from_slice(other);}}
impl<T:PartialEq> GimArray<T>{
 pub fn find(&self,v:&T)->Option<usize>{self.data.iter().position(|x|x==v)}
 pub fn contains(&self,v:&T)->bool{self.find(v).is_some()}}
impl<T:Ord> GimArray<T>{pub fn sort(&mut self){self.data.sort();}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn array_ops(){let mut a=GimArray::new();a.reserve(8);
  a.push_back(3);a.push_back(1);a.sort();
  assert_eq!(a.as_slice(),&[1,3]);assert_eq!(a.erase(0),Some(1));}}
