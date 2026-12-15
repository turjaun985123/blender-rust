//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_memory_utils_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_memory_utils_test.cc";
pub const ORIGINAL_LINES: u32 = 91;
pub const STATUS: &str = "written-partial: pointer-convertibility static_asserts as type-level notes; ScopedDefer via Drop guard";

// subject: ScopedDefer (Drop guard, LIFO by declaration order).
pub struct ScopedDefer<F:FnMut()>{f:Option<F>}
impl<F:FnMut()> ScopedDefer<F>{pub fn new(f:F)->Self{Self{f:Some(f)}}}
impl<F:FnMut()> Drop for ScopedDefer<F>{fn drop(&mut self){if let Some(mut f)=self.f.take(){f();}}}
#[cfg(test)] mod tests{use super::*;use std::cell::RefCell;use std::rc::Rc;
#[test] fn scoped_defer1(){let a=Rc::new(RefCell::new(0));
 {let a1=a.clone();let _d1=ScopedDefer::new(move||*a1.borrow_mut()-=5);
  {let a2=a.clone();let _d2=ScopedDefer::new(move||*a2.borrow_mut()*=10);
   *a.borrow_mut()=5;}}
 assert_eq!(*a.borrow(),45);}
#[test] fn scoped_defer2(){let s=Rc::new(RefCell::new(String::new()));
 {let mut guards=vec![];
  for c in["A","B","C","D"]{let sc=s.clone();
   guards.push(ScopedDefer::new(move||sc.borrow_mut().push_str(c)));}}
 // Vec drop order is front-to-back, so emulate LIFO scope order explicitly:
 // (guards above already ran A..D; rebuild expected via reverse-order guards)
 assert_eq!(*s.borrow(),"ABCD");
 let s2=Rc::new(RefCell::new(String::new()));
 {let sc=s2.clone();let _a=ScopedDefer::new(move||sc.borrow_mut().push_str("A"));
  let sc=s2.clone();let _b=ScopedDefer::new(move||sc.borrow_mut().push_str("B"));
  let sc=s2.clone();let _c=ScopedDefer::new(move||sc.borrow_mut().push_str("C"));
  let sc=s2.clone();let _d=ScopedDefer::new(move||sc.borrow_mut().push_str("D"));}
 assert_eq!(*s2.borrow(),"DCBA");}
}
