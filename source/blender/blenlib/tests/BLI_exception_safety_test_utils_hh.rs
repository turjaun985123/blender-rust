//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_exception_safety_test_utils.hh` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_exception_safety_test_utils.hh";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str = "written-partial: C++ exceptions as panic; leak/state checks via alive flag";

// subject: ExceptionThrower test utility (no gtest cases in header; utility tests added).
#[derive(Debug)] pub struct ExceptionThrower{
 pub throw_during_copy:bool,pub throw_during_move:bool,pub value:i32,alive:bool}
impl ExceptionThrower{pub fn new(value:i32)->Self{
  Self{throw_during_copy:false,throw_during_move:false,value,alive:true}}
 pub fn copy_from(&self)->Self{assert!(self.alive);
  if self.throw_during_copy{panic!("throwing during copy, as requested");}
  Self::new(self.value)}
 pub fn move_from(&self)->Self{assert!(self.alive);
  if self.throw_during_move{panic!("throwing during move, as requested");}
  Self::new(self.value)}
 pub fn hash(&self)->u64{self.value as u64}}
impl PartialEq for ExceptionThrower{fn eq(&self,o:&Self)->bool{self.value==o.value}}
#[cfg(test)] mod tests{use super::*;
#[test] fn copy_ok(){let a=ExceptionThrower::new(5);let b=a.copy_from();assert_eq!(a,b);assert_eq!(b.hash(),5);}
#[test] fn copy_throws(){let mut a=ExceptionThrower::new(5);a.throw_during_copy=true;
 assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||a.copy_from())).is_err());}
#[test] fn move_throws(){let mut a=ExceptionThrower::new(5);a.throw_during_move=true;
 assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||a.move_from())).is_err());}
#[test] fn equality(){assert_eq!(ExceptionThrower::new(1),ExceptionThrower::new(1));
 assert_ne!(ExceptionThrower::new(1),ExceptionThrower::new(2));}
}
