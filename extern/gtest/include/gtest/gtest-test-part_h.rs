//! Port of upstream Blender file `extern/gtest/include/gtest/gtest-test-part.h` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 192 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/gtest-test-part.h";
pub const ORIGINAL_LINES: u32 = 192;
pub const STATUS: &str = "written-partial: TestPartResult stream output and summary formatting simplified";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum TestPartResultType { Success, NonFatalFailure, FatalFailure, Skip }
impl TestPartResultType{pub fn failed(&self)->bool{matches!(self,Self::NonFatalFailure|Self::FatalFailure)}
 pub fn skipped(&self)->bool{*self==Self::Skip}}
#[derive(Clone,Debug)] pub struct TestPartResult{
 pub result_type:TestPartResultType,pub file_name:String,pub line_number:i32,
 pub summary:String,pub message:String }
impl TestPartResult{
 pub fn new(t:TestPartResultType,file:&str,line:i32,msg:&str)->Self{
  Self{result_type:t,file_name:file.into(),line_number:line,
   summary:msg.lines().next().unwrap_or("").into(),message:msg.into()}}
 pub fn failed(&self)->bool{self.result_type.failed()}
 pub fn skipped(&self)->bool{self.result_type.skipped()}
 pub fn type_name(&self)->&'static str{match self.result_type{
  TestPartResultType::Success=>"Success",TestPartResultType::NonFatalFailure=>"Non-fatal failure",
  TestPartResultType::FatalFailure=>"Fatal failure",TestPartResultType::Skip=>"Skip"}}
 pub fn to_string(&self)->String{format!("{}:{}: {}: {}",self.file_name,self.line_number,self.type_name(),self.message)}}
#[cfg(test)] mod tests{use super::*;#[test]fn part(){
 let r=TestPartResult::new(TestPartResultType::FatalFailure,"a.cc",9,"bad\nmore");
 assert!(r.failed());assert_eq!(r.summary,"bad");}}
