//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_bit_vector_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_bit_vector_test.cc";
pub const ORIGINAL_LINES: u32 = 189;
pub const STATUS: &str = "written";

// subject: BitVector (Vec<bool>-backed, inline/large not observable).
#[derive(Clone,Default,Debug,PartialEq)] pub struct BitVector{v:Vec<bool>}
impl BitVector{pub fn new()->Self{Self::default()} pub fn with_size(n:usize)->Self{Self{v:vec![false;n]}}
 pub fn with_size_fill(n:usize,x:bool)->Self{Self{v:vec![x;n]}}
 pub fn size(&self)->usize{self.v.len()} pub fn append(&mut self,x:bool){self.v.push(x);}}
impl std::ops::Index<usize> for BitVector{type Output=bool;fn index(&self,i:usize)->&bool{&self.v[i]}}
impl std::ops::IndexMut<usize> for BitVector{fn index_mut(&mut self,i:usize)->&mut bool{&mut self.v[i]}}
#[cfg(test)] mod tests{use super::*;
#[test] fn default_constructor(){let b=BitVector::new();assert_eq!(b.size(),0);}
#[test] fn copy_constructor_inline(){let a=BitVector::with_size_fill(10,true);let b=a.clone();
 assert_eq!(b.size(),10);assert!(b.v.iter().all(|x|*x));}
#[test] fn copy_constructor_large(){let a=BitVector::with_size_fill(10000,true);let b=a.clone();
 assert_eq!(b.size(),10000);assert!(b.v.iter().all(|x|*x));}
#[test] fn move_constructor_inline(){let mut a=BitVector::with_size_fill(10,true);
 let b=BitVector{v:std::mem::take(&mut a.v)};assert_eq!(a.size(),0);assert_eq!(b.size(),10);}
#[test] fn move_constructor_large(){let mut a=BitVector::with_size_fill(10000,true);
 let b=BitVector{v:std::mem::take(&mut a.v)};assert_eq!(a.size(),0);assert_eq!(b.size(),10000);}
#[test] fn size_constructor(){let b=BitVector::with_size(100);assert_eq!(b.size(),100);
 assert!(b.v.iter().all(|x|!*x));}
#[test] fn size_fill_constructor(){let b=BitVector::with_size_fill(100,true);
 assert_eq!(b.size(),100);assert!(b.v.iter().all(|x|*x));}
#[test] fn index_access(){let mut b=BitVector::with_size(10);b[3]=true;b[7]=true;
 for i in 0..10{assert_eq!(b[i],i==3||i==7);}}
#[test] fn iterator(){let mut b=BitVector::new();for i in 0..100{b.append(i%3==0);}
 for(i,&x)in b.v.iter().enumerate(){assert_eq!(x,i%3==0);}}
#[test] fn append(){let mut b=BitVector::new();b.append(true);b.append(false);b.append(true);
 assert_eq!(b.size(),3);assert_eq!(b.v,vec![true,false,true]);}
#[test] fn append_many(){let mut b=BitVector::new();for i in 0..10000{b.append(i%2==0);}
 assert_eq!(b.size(),10000);for i in 0..10000{assert_eq!(b[i],i%2==0);}}
}
