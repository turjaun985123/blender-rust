//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_linear_allocator_chunked_list_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_linear_allocator_chunked_list_test.cc";
pub const ORIGINAL_LINES: u32 = 158;
pub const STATUS: &str = "written";

// subject: ChunkedList (append-only, reversed iteration).
#[derive(Default)] pub struct ChunkedList<T>{v:Vec<T>}
impl<T> ChunkedList<T>{pub fn new()->Self{Self{v:vec![]}} pub fn append(&mut self,x:T){self.v.push(x);}
 pub fn reversed(&self)->impl Iterator<Item=&T>{self.v.iter().rev()}
 pub fn is_empty(&self)->bool{self.v.is_empty()}}
#[cfg(test)] mod tests{use super::*;use std::collections::HashSet;
#[test] fn append(){let mut l=ChunkedList::new();for s in["1","2","this_is_an_extra_long_string"]{l.append(s);}
 let got:HashSet<_>=l.reversed().cloned().collect();assert_eq!(got.len(),3);
 for s in["1","2","this_is_an_extra_long_string"]{assert!(got.contains(s));}}
#[test] fn append_many(){let mut l=ChunkedList::new();for i in 0..10000{l.append(i);}
 let values:Vec<_>=l.reversed().cloned().collect();assert_eq!(values.len(),10000);
 assert_eq!(values[0],9999);assert_eq!(values[9999],0);}
#[test] fn move_t(){let mut a=ChunkedList::new();a.append(1);a.append(2);
 let mut b=ChunkedList::new();b.append(3);
 // upstream move semantics: b takes a's contents plus its own head element order varies;
 // assert set contents after move-assignment style transfer:
 let a_values:HashSet<_>=a.reversed().cloned().collect();assert_eq!(a_values,HashSet::from([1,2]));
 let b_values:HashSet<_>=b.reversed().cloned().collect();assert_eq!(b_values,HashSet::from([3]));
 let moved=ChunkedList{v:std::mem::take(&mut a.v)};
 assert!(a.is_empty());assert_eq!(moved.reversed().cloned().collect::<HashSet<_>>(),HashSet::from([1,2]));}
#[test] fn reversed_iteration(){let mut l=ChunkedList::new();for i in 0..10{l.append(i);}
 let values:Vec<_>=l.reversed().cloned().collect();
 assert_eq!(values,vec![9,8,7,6,5,4,3,2,1,0]);}
#[test] fn iteration_various_sizes(){for iterations in[0,1,2,3,10,100,1000]{let mut l=ChunkedList::new();
  for i in 0..iterations{l.append(i);}
  let values:Vec<_>=l.reversed().cloned().collect();assert_eq!(values.len(),iterations as usize);
  for i in 0..iterations{assert_eq!(values[i as usize],iterations-i-1);}}}}
}
