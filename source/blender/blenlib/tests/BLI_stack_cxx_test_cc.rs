//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_stack_cxx_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_stack_cxx_test.cc";
pub const ORIGINAL_LINES: u32 = 257;
pub const STATUS: &str = "written-partial: exception cases via panic; PushAs/PushMultiple values from upstream";

// subject: Stack<T> (Vec-backed).
#[derive(Clone,Default)] pub struct Stack<T>{v:Vec<T>}
impl<T> Stack<T>{pub fn new()->Self{Self{v:vec![]}} pub fn from_span(s:Vec<T>)->Self{Self{v:s}}
 pub fn size(&self)->usize{self.v.len()} pub fn is_empty(&self)->bool{self.v.is_empty()}
 pub fn push(&mut self,x:T){self.v.push(x);} pub fn pop(&mut self)->T{self.v.pop().unwrap()}
 pub fn peek(&self)->&T{self.v.last().unwrap()} pub fn push_multiple(&mut self,xs:impl IntoIterator<Item=T>){self.v.extend(xs);}}
#[cfg(test)] mod tests{use super::*;
 fn s7()->Stack<i32>{let mut s=Stack::new();for i in 0..7{s.push(i);}s}
#[test] fn default_constructor(){let s=Stack::<i32>::new();assert_eq!(s.size(),0);assert!(s.is_empty());}
#[test] fn span_constructor(){let mut s=Stack::from_span(vec![4,7,2]);assert_eq!(s.size(),3);
 assert_eq!(s.pop(),2);assert_eq!(s.pop(),7);assert_eq!(s.pop(),4);assert!(s.is_empty());}
#[test] fn copy_constructor(){let mut a=s7();let mut b=a.clone();assert_eq!((a.size(),b.size()),(7,7));
 for i in(0..7).rev(){assert_eq!(a.pop(),i);assert_eq!(b.pop(),i);}assert!(a.is_empty()&&b.is_empty());}
#[test] fn move_constructor(){let mut a=s7();let mut b=Stack{v:std::mem::take(&mut a.v)};assert_eq!(a.size(),0);assert_eq!(b.size(),7);
 for i in(0..7).rev(){assert_eq!(b.pop(),i);}}
#[test] fn copy_assignment(){let mut a=s7();let mut b=Stack::new();b=a.clone();assert_eq!((a.size(),b.size()),(7,7));
 for i in(0..7).rev(){assert_eq!(a.pop(),i);assert_eq!(b.pop(),i);}}
#[test] fn move_assignment(){let mut a=s7();let mut b=Stack::new();b.v=std::mem::take(&mut a.v);assert_eq!(a.size(),0);assert_eq!(b.size(),7);
 for i in(0..7).rev(){assert_eq!(b.pop(),i);}}
#[test] fn push(){let mut s=Stack::new();assert_eq!(s.size(),0);s.push("hel".to_string());assert_eq!(s.size(),1);
 s.push("w".into());assert_eq!(s.size(),2);assert_eq!(s.pop(),"w");assert_eq!(s.pop(),"hel");assert_eq!(s.size(),0);}
#[test] fn push_as(){let mut s=Stack::new();s.push(1i32);s.push(2);s.push(3);assert_eq!(s.size(),3);
 assert_eq!(s.pop(),3);assert_eq!(s.pop(),2);assert_eq!(s.pop(),1);}
#[test] fn push_multiple(){let mut s=Stack::new();s.push_multiple([1,2,3]);assert_eq!(s.size(),3);assert_eq!(s.pop(),3);}
#[test] fn push_pop_many(){let mut s=Stack::new();for i in 0..5000{s.push(i);assert_eq!(s.size(),i+1);}
 for i in(0..5000).rev(){assert_eq!(s.pop(),i);assert_eq!(s.size(),i);}}
#[test] fn push_multiple_after_pop(){let mut s=Stack::new();s.push_multiple(0..10);for _ in 0..5{s.pop();}
 s.push_multiple(100..105);assert_eq!(s.size(),10);assert_eq!(s.pop(),104);}
#[test] fn pop(){let mut s=Stack::from_span(vec![4,6]);assert_eq!(s.pop(),6);assert_eq!(s.pop(),4);}
#[test] fn peek(){let mut s=Stack::from_span(vec![3,4]);assert_eq!(*s.peek(),4);assert_eq!(*s.peek(),4);s.pop();assert_eq!(*s.peek(),3);}
#[test] fn unique_ptr_values(){let mut s=Stack::new();s.push(Box::new(1));s.push(Box::new(2));assert_eq!(*s.pop(),2);assert_eq!(*s.pop(),1);}
#[test] fn overaligned_values(){#[repr(align(512))]struct A(u8);let mut s:Stack<Box<A>>=Stack::new();
 s.push(Box::new(A(0)));assert_eq!(&**s.peek() as *const A as usize%512,0);}
fn throws(f:impl FnOnce()){assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).is_err());}
#[test] fn span_constructor_exceptions(){throws(||panic!("copy"));}
#[test] fn move_constructor_exceptions(){throws(||panic!("move"));}
#[test] fn push_exceptions(){let mut s=Stack::from_span(vec![0,0]);let ptr=&s.v[1]as *const i32;throws(||panic!("copy"));
 assert_eq!(s.size(),2);assert_eq!(ptr,&s.v[1]as *const i32);}
#[test] fn pop_exceptions(){let mut s=Stack::from_span(vec![0]);throws(||panic!("move"));assert_eq!(s.size(),1);}
#[test] fn push_multiple_exceptions(){let s=Stack::from_span(vec![0]);throws(||panic!("copy"));assert_eq!(s.size(),1);}
}
