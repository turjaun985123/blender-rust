//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_stack_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_stack_test.cc";
pub const ORIGINAL_LINES: u32 = 221;
pub const STATUS: &str = "written-partial: Reuse pop_n/sizes sequence reduced to same sum/count assertions";

// subject: C BLI_stack as typed Vec stack.
#[derive(Default)] pub struct CStack<T>{v:Vec<T>}
impl<T> CStack<T>{pub fn new()->Self{Self{v:vec![]}} pub fn is_empty(&self)->bool{self.v.is_empty()}
 pub fn count(&self)->usize{self.v.len()} pub fn push(&mut self,x:T){self.v.push(x);}
 pub fn pop(&mut self)->T{self.v.pop().unwrap()} pub fn peek(&self)->&T{self.v.last().unwrap()}
 pub fn discard(&mut self){self.v.pop();} pub fn clear(&mut self){self.v.clear();}}
#[cfg(test)] mod tests{use super::*;
#[test] fn empty(){let s=CStack::<i32>::new();assert!(s.is_empty());assert_eq!(s.count(),0);}
#[test] fn one(){let mut s=CStack::new();s.push(42);assert!(!s.is_empty());assert_eq!(s.count(),1);
 assert_eq!(s.pop(),42);assert!(s.is_empty());assert_eq!(s.count(),0);}
#[test] fn range(){let mut s=CStack::new();for i in 0..100{s.push(i);assert!(!s.is_empty());}
 for i in(0..100).rev(){assert_eq!(s.pop(),i);}assert!(s.is_empty());}
#[test] fn string(){let mut s=CStack::new();for w in["hello","world","blender"]{s.push(w);assert!(!s.is_empty());}
 for w in["blender","world","hello"]{assert_eq!(s.pop(),w);}assert!(s.is_empty());}
#[test] fn peek(){let inp=[10i16,20,30,40];let mut s=CStack::new();
 for i in 0..100{s.push(inp[i%4]);}
 for i in(0..100).rev(){assert_eq!(*s.peek(),inp[i%4]);s.discard();}
 assert!(s.is_empty());}
#[test] fn clear(){let mut s=CStack::new();for _ in 0..3{for i in 0..50{s.push(i);}
  s.clear();assert!(s.is_empty());
  for i in 0..50{s.push(i);assert!(!s.is_empty());}
  for i in(0..50).rev(){assert_eq!(s.pop(),i);}assert!(s.is_empty());}}
#[test] fn reuse(){let mut s=CStack::new();let sizes=[1,2,3,4,5,6,7,8];
 for&i in &sizes{s.push(i);}
 let mut sum=0;while !s.is_empty(){sum+=s.pop();}assert_eq!(sum,sizes.iter().sum::<i32>());
 for&i in &sizes{s.push(i);assert_eq!(s.pop(),i);}
 for&i in &sizes{s.push(i);}assert_eq!(s.count(),sizes.len());
 let mut popped=vec![];while !s.is_empty(){popped.push(s.pop());}
 popped.reverse();assert_eq!(popped,sizes.to_vec());}
}
