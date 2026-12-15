//! Port of upstream Blender file `extern/gtest/include/gtest/gtest-assertion-result.h` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 237 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/gtest-assertion-result.h";
pub const ORIGINAL_LINES: u32 = 237;
pub const STATUS: &str = "written-partial: AssertionResult stream-operator overloads and negation helper templates simplified";

#[derive(Clone,Debug,PartialEq,Eq)] pub struct AssertionResult{success:bool,message:String}
impl AssertionResult{
 pub fn success()->Self{Self{success:true,message:String::new()}}
 pub fn failure()->Self{Self{success:false,message:String::new()}}
 pub fn new(success:bool)->Self{Self{success,message:String::new()}}
 pub fn with_message(mut self,msg:impl Into<String>)->Self{self.message=msg.into();self}
 pub fn is_success(&self)->bool{self.success}
 pub fn is_failure(&self)->bool{!self.success}
 pub fn message(&self)->&str{&self.message}
 pub fn append_message(&mut self,msg:&str){self.message.push_str(msg);}
}
impl From<bool> for AssertionResult{fn from(b:bool)->Self{Self::new(b)}}
pub fn assertion_success()->AssertionResult{AssertionResult::success()}
pub fn assertion_failure()->AssertionResult{AssertionResult::failure()}
/// operator<< analogue: streaming into a failure adds context.
pub fn stream_into(mut r:AssertionResult,msg:&str)->AssertionResult{r.append_message(msg);r}
#[cfg(test)] mod tests{use super::*;#[test]fn ar(){assert!(assertion_success().is_success());
 assert_eq!(stream_into(assertion_failure(),"why").message(),"why");}}
