//! Port of upstream Blender file `extern/gtest/include/gtest/internal/gtest-death-test-internal.h` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 306 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/internal/gtest-death-test-internal.h";
pub const ORIGINAL_LINES: u32 = 306;
pub const STATUS: &str = "written-partial: DeathTest fork/exec/wait implementation and DefaultDeathTestFactory process plumbing not ported; flag parsing and status logic ported";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DeathTestOutcome { Died, Lived, Returned }
#[derive(Clone,Debug)] pub struct InternalRunDeathTestFlag{
 pub file:String,pub line:i32,pub index:i32,pub write_fd:i32 }
/// ParseInternalRunDeathTestFlag: "file|line|index|fd".
pub fn parse_internal_run_death_test_flag(s:&str)->Option<InternalRunDeathTestFlag>{
 let parts:Vec<&str>=s.split('|').collect();
 if parts.len()!=4{return None;}
 Some(InternalRunDeathTestFlag{file:parts[0].into(),
  line:parts[1].parse().ok()?,index:parts[2].parse().ok()?,write_fd:parts[3].parse().ok()?})}
impl InternalRunDeathTestFlag{
 pub fn to_flag_string(&self)->String{format!("{}|{}|{}|{}",self.file,self.line,self.index,self.write_fd)}}
pub fn exited_unsuccessfully(wait_status:i32)->bool{
 let exited=(wait_status&0x7f)==0; !exited || ((wait_status>>8)&0xff)!=0}
#[derive(Clone,Debug)] pub struct DeathTest{
 pub statement:String,pub matcher_needle:String,pub outcome:Option<DeathTestOutcome>,
 pub status:i32,pub stderr:String }
impl DeathTest{
 pub fn new(statement:&str,needle:&str)->Self{Self{statement:statement.into(),
  matcher_needle:needle.into(),outcome:None,status:0,stderr:String::new()}}
 pub fn passed(&self,expect_death:bool)->bool{
  match self.outcome{Some(DeathTestOutcome::Died)=>
    expect_death && self.stderr.contains(&self.matcher_needle),
   Some(_)=>!expect_death,None=>false}}
 pub fn abort_reason(&self)->String{
  if self.outcome==Some(DeathTestOutcome::Lived){"statement did not die".into()}
  else if !self.stderr.contains(&self.matcher_needle){
   format!("stderr {:?} did not match {:?}",self.stderr,self.matcher_needle)}
  else{String::new()}}}
pub trait DeathTestFactory{fn create(&self,statement:&str,needle:&str)->DeathTest;}
pub struct DefaultDeathTestFactory;
impl DeathTestFactory for DefaultDeathTestFactory{
 fn create(&self,statement:&str,needle:&str)->DeathTest{DeathTest::new(statement,needle)}}
pub fn make_death_test_matcher(needle:&str)->String{needle.to_string()}
#[cfg(test)] mod tests{use super::*;#[test]fn internal(){
 let f=parse_internal_run_death_test_flag("a.cc|10|2|5").unwrap();
 assert_eq!(f.line,10);assert_eq!(f.to_flag_string(),"a.cc|10|2|5");
 let mut d=DefaultDeathTestFactory.create("die()","boom");
 d.outcome=Some(DeathTestOutcome::Died);d.stderr="boom!".into();
 assert!(d.passed(true));}}
