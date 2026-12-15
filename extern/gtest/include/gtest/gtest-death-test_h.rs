//! Port of upstream Blender file `extern/gtest/include/gtest/gtest-death-test.h` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 345 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/gtest-death-test.h";
pub const ORIGINAL_LINES: u32 = 345;
pub const STATUS: &str = "written-partial: fork/exec death-test execution and EXPECT_DEATH macro statement plumbing not ported; exit-status predicates ported";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DeathTestStyle { Fast, Threadsafe }
impl DeathTestStyle{pub fn parse(s:&str)->Option<Self>{match s{"fast"=>Some(Self::Fast),"threadsafe"=>Some(Self::Threadsafe),_=>None}}
 pub fn as_str(&self)->&'static str{match self{Self::Fast=>"fast",Self::Threadsafe=>"threadsafe"}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct ExitedWithCode(pub i32);
impl ExitedWithCode{pub fn matches(&self,exit_code:Option<i32>)->bool{exit_code==Some(self.0)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct KilledBySignal(pub i32);
impl KilledBySignal{pub fn matches(&self,signal:Option<i32>)->bool{signal==Some(self.0)}}
/// Wait-status decoding (POSIX): exited iff low 7 bits zero; signal in low 7.
pub fn exited_unsuccessfully(wait_status:i32)->bool{
 let exited=(wait_status&0x7f)==0; let code=(wait_status>>8)&0xff;
 !exited || code!=0}
pub fn exit_code_of(wait_status:i32)->Option<i32>{
 if (wait_status&0x7f)==0{Some((wait_status>>8)&0xff)}else{None}}
pub fn signal_of(wait_status:i32)->Option<i32>{
 let sig=wait_status&0x7f; if sig!=0 && sig!=0x7f{Some(sig)}else{None}}
pub fn stderr_matches(stderr:&str,needle:&str)->bool{stderr.contains(needle)}
#[derive(Clone,Debug)] pub struct DeathTestExpectation{pub style:DeathTestStyle,pub stderr_needle:String,pub expect_success:bool}
impl DeathTestExpectation{
 pub fn death(needle:&str)->Self{Self{style:DeathTestStyle::Fast,stderr_needle:needle.into(),expect_success:false}}
 pub fn check(&self,wait_status:i32,stderr:&str)->bool{
   let died=exited_unsuccessfully(wait_status);
   if self.expect_success{!died}else{died && stderr_matches(stderr,&self.stderr_needle)}}}
#[cfg(test)] mod tests{use super::*;#[test]fn death(){
 assert!(exited_unsuccessfully(1<<8));assert!(!exited_unsuccessfully(0));
 assert_eq!(exit_code_of(3<<8),Some(3));assert_eq!(signal_of(9),Some(9));
 assert!(DeathTestExpectation::death("boom").check(1<<8,"x boom y"));}}

pub fn default_death_test_style()->DeathTestStyle{DeathTestStyle::Fast}
#[derive(Clone,Debug)] pub struct ExitPredicate{pub code:Option<i32>,pub signal:Option<i32>}
impl ExitPredicate{
 pub fn exited_with(code:i32)->Self{Self{code:Some(code),signal:None}}
 pub fn killed_by(signal:i32)->Self{Self{code:None,signal:Some(signal)}}
 pub fn matches(&self,wait_status:i32)->bool{
  if let Some(c)=self.code{return exit_code_of(wait_status)==Some(c);}
  if let Some(s)=self.signal{return signal_of(wait_status)==Some(s);}
  exited_unsuccessfully(wait_status)}}
