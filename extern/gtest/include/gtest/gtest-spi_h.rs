//! Port of upstream Blender file `extern/gtest/include/gtest/gtest-spi.h` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 250 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/gtest-spi.h";
pub const ORIGINAL_LINES: u32 = 250;
pub const STATUS: &str = "written-partial: EXPECT_FATAL_FAILURE statement-capture machinery simplified to result capture over closures";

#[derive(Clone,Debug,PartialEq,Eq)] pub struct TestPartResult{
 pub failed:bool,pub file:String,pub line:i32,pub message:String }
#[derive(Clone,Debug,Default)] pub struct ScopedFakeTestPartResultReporter{
 pub results:Vec<TestPartResult> }
impl ScopedFakeTestPartResultReporter{
 pub fn new()->Self{Self::default()}
 pub fn report(&mut self,r:TestPartResult){self.results.push(r);}
 pub fn fatal_failures(&self)->Vec<&TestPartResult>{
   self.results.iter().filter(|r|r.failed).collect()}
 pub fn has_fatal_failure_containing(&self,needle:&str)->bool{
   self.results.iter().any(|r|r.failed && r.message.contains(needle))}
 pub fn has_nonfatal_failure_containing(&self,needle:&str)->bool{
   self.results.iter().any(|r|!r.failed && r.message.contains(needle))}}
/// EXPECT_FATAL_FAILURE analogue: run, collect, check substring.
pub fn expect_fatal_failure<F:FnOnce(&mut ScopedFakeTestPartResultReporter)>(
   f:F,needle:&str)->bool{
 let mut rep=ScopedFakeTestPartResultReporter::new(); f(&mut rep);
 rep.has_fatal_failure_containing(needle)}
pub fn expect_nonfatal_failure<F:FnOnce(&mut ScopedFakeTestPartResultReporter)>(
   f:F,needle:&str)->bool{
 let mut rep=ScopedFakeTestPartResultReporter::new(); f(&mut rep);
 rep.has_nonfatal_failure_containing(needle)}
#[cfg(test)] mod tests{use super::*;#[test]fn spi(){
 assert!(expect_fatal_failure(|r|r.report(TestPartResult{failed:true,file:"f".into(),line:1,message:"boom".into()}),"boom"));
 assert!(!expect_fatal_failure(|_|{},"boom"));}}
