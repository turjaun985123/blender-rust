//! Rust conversion of upstream Blender file `intern/cycles/util/random_access_iterator_mixin.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/random_access_iterator_mixin.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 133;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Index-based random-access iterator over a borrowed slice, providing the
/// arithmetic the C++ CRTP mixin synthesises.
#[derive(Clone,Copy,Debug)] pub struct RandomAccessIter<'a,T>{data:&'a [T],index:isize}
impl<'a,T> RandomAccessIter<'a,T>{
 pub fn new(data:&'a [T],index:isize)->Self{Self{data,index}}
 pub fn index(&self)->isize{self.index}
 pub fn get(&self)->Option<&'a T>{if self.index<0{None}else{self.data.get(self.index as usize)}}
 pub fn advance(&mut self,n:isize){self.index+=n;}
 pub fn distance(&self,other:&Self)->isize{self.index-other.index}}
impl<'a,T> Iterator for RandomAccessIter<'a,T>{type Item=&'a T;
 fn next(&mut self)->Option<Self::Item>{let v=self.get();if v.is_some(){self.index+=1;}v}}
impl<'a,T> DoubleEndedIterator for RandomAccessIter<'a,T>{
 fn next_back(&mut self)->Option<Self::Item>{self.index-=1;self.get()}}
impl<'a,T> std::ops::Add<isize> for RandomAccessIter<'a,T>{type Output=Self;
 fn add(mut self,n:isize)->Self{self.index+=n;self}}
impl<'a,T> std::ops::Sub<isize> for RandomAccessIter<'a,T>{type Output=Self;
 fn sub(mut self,n:isize)->Self{self.index-=n;self}}
impl<'a,T> PartialEq for RandomAccessIter<'a,T>{fn eq(&self,o:&Self)->bool{self.index==o.index&&std::ptr::eq(self.data,o.data)}}
impl<'a,T> PartialOrd for RandomAccessIter<'a,T>{fn partial_cmp(&self,o:&Self)->Option<std::cmp::Ordering>{self.index.partial_cmp(&o.index)}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let d=[10,20,30];
 let it=RandomAccessIter::new(&d,0)+2;assert_eq!(it.get(),Some(&30));
 assert_eq!(it.distance(&RandomAccessIter::new(&d,0)),2);}}
