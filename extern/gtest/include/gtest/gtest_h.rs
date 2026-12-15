//! Port of upstream Blender file `extern/gtest/include/gtest/gtest.h` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 2338 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/gtest.h";
pub const ORIGINAL_LINES: u32 = 2338;
pub const STATUS: &str = "written-partial: TEST/TEST_F macro registration, TestEventListener/Repeater, Environment, XML/JSON output and flag definitions simplified to registry+runner core";

use std::collections::HashMap;
#[derive(Clone,Debug)] pub struct GTestFlags{
 pub also_run_disabled_tests:bool,pub break_on_failure:bool,pub catch_exceptions:bool,
 pub color:String,pub fail_fast:bool,pub filter:String,pub list_tests:bool,
 pub output:String,pub brief:bool,pub print_time:bool,pub random_seed:i32,
 pub repeat:i32,pub shuffle:bool,pub throw_on_failure:bool }
impl Default for GTestFlags{fn default()->Self{Self{
 also_run_disabled_tests:false,break_on_failure:false,catch_exceptions:true,
 color:"auto".into(),fail_fast:false,filter:"*".into(),list_tests:false,
 output:String::new(),brief:false,print_time:true,random_seed:0,repeat:1,
 shuffle:false,throw_on_failure:false}}}
pub fn parse_gtest_flag(args:&[String],flags:&mut GTestFlags)->Vec<String>{
 let mut rest=Vec::new();
 for a in args{
  if let Some(v)=a.strip_prefix("--gtest_filter="){flags.filter=v.into();}
  else if let Some(v)=a.strip_prefix("--gtest_output="){flags.output=v.into();}
  else if let Some(v)=a.strip_prefix("--gtest_repeat="){flags.repeat=v.parse().unwrap_or(1);}
  else if a=="--gtest_list_tests"{flags.list_tests=true;}
  else if a=="--gtest_also_run_disabled_tests"{flags.also_run_disabled_tests=true;}
  else if a=="--gtest_fail_fast"{flags.fail_fast=true;}
  else{rest.push(a.clone());}}
 rest}
/// Filter matching: '*'/'?' wildcards, ':'-separated positives, '-' negatives.
pub fn pattern_matches(pattern:&str,name:&str)->bool{
 fn m(p:&[u8],n:&[u8])->bool{
  if p.is_empty(){return n.is_empty();}
  if p[0]==b'*'{return (0..=n.len()).any(|i|m(&p[1..],&n[i..]));}
  if n.is_empty(){return false;}
  (p[0]==b'?'||p[0]==n[0]) && m(&p[1..],&n[1..])}
 m(pattern.as_bytes(),name.as_bytes())}
pub fn filter_matches(filter:&str,name:&str)->bool{
 let (pos,neg)=match filter.split_once('-'){Some((p,n))=>(p,Some(n)),None=>(filter,None)};
 let positive=pos.split(':').any(|p|pattern_matches(p,name));
 let negative=neg.map(|n|n.split(':').any(|p|pattern_matches(p,name))).unwrap_or(false);
 positive && !negative}
pub fn is_disabled(name:&str)->bool{name.contains("DISABLED_")}
#[derive(Clone,Debug,PartialEq,Eq)] pub enum TestOutcome { Passed, Failed(String), Skipped(String) }
#[derive(Clone,Debug)] pub struct TestProperty{pub key:String,pub value:String}
#[derive(Clone,Debug,Default)] pub struct TestResult{
 pub outcomes:Vec<TestOutcome>,pub properties:Vec<TestProperty>,pub elapsed_ms:u64 }
impl TestResult{
 pub fn passed(&self)->bool{self.outcomes.iter().all(|o|!matches!(o,TestOutcome::Failed(_)))}
 pub fn failed(&self)->bool{!self.passed()}
 pub fn total_part_count(&self)->usize{self.outcomes.len()}
 pub fn record_property(&mut self,k:&str,v:&str){self.properties.push(TestProperty{key:k.into(),value:v.into()});}}
pub struct TestInfo{pub test_suite_name:String,pub name:String,pub file:String,pub line:i32,
 pub body:Box<dyn FnMut()->TestOutcome>}
impl TestInfo{pub fn full_name(&self)->String{format!("{}.{}",self.test_suite_name,self.name)}
 pub fn should_run(&self,flags:&GTestFlags)->bool{
  filter_matches(&flags.filter,&self.full_name()) &&
  (flags.also_run_disabled_tests || !is_disabled(&self.name))}}
#[derive(Default)] pub struct TestSuite{pub name:String,pub tests:Vec<TestInfo>}
impl TestSuite{pub fn test_count(&self)->usize{self.tests.len()}}
pub trait Environment{fn set_up(&mut self){} fn tear_down(&mut self){}}
pub trait TestEventListener{
 fn on_test_start(&mut self,_suite:&str,_name:&str){}
 fn on_test_end(&mut self,_suite:&str,_name:&str,_outcome:&TestOutcome){}
 fn on_test_program_end(&mut self,_passed:usize,_failed:usize){}}
#[derive(Default)] pub struct UnitTest{
 pub suites:Vec<TestSuite>,pub flags:GTestFlags,pub properties:HashMap<String,String> }
impl UnitTest{
 pub fn new()->Self{Self::default()}
 pub fn add_test(&mut self,suite:&str,name:&str,body:Box<dyn FnMut()->TestOutcome>){
  if let Some(s)=self.suites.iter_mut().find(|s|s.name==suite){
   s.tests.push(TestInfo{test_suite_name:suite.into(),name:name.into(),file:String::new(),line:0,body});}
  else{self.suites.push(TestSuite{name:suite.into(),tests:vec![
   TestInfo{test_suite_name:suite.into(),name:name.into(),file:String::new(),line:0,body}]});}}
 pub fn total_test_count(&self)->usize{self.suites.iter().map(|s|s.test_count()).sum()}
 pub fn list_tests(&self)->Vec<String>{
  self.suites.iter().flat_map(|s|s.tests.iter().map(|t|t.full_name())).collect()}
 /// RUN_ALL_TESTS analogue. Returns 0 on success, 1 on any failure.
 pub fn run(&mut self)->i32{
  let flags=self.flags.clone(); let mut failed=0usize;
  for _ in 0..flags.repeat.max(1){
   for suite in &mut self.suites{
    for test in &mut suite.tests{
     if !test.should_run(&flags){continue;}
     match (test.body)(){TestOutcome::Failed(_)=>{failed+=1;
       if flags.fail_fast{return 1;}} _=>{}}}}}
  if failed==0{0}else{1}}
 pub fn record_property(&mut self,k:&str,v:&str){self.properties.insert(k.into(),v.into());}}
pub fn init_google_test(args:&[String],flags:&mut GTestFlags)->Vec<String>{parse_gtest_flag(args,flags)}
#[cfg(test)] mod tests{use super::*;#[test]fn runner(){
 assert!(filter_matches("Foo.*-Foo.Bar","Foo.Baz"));
 assert!(!filter_matches("Foo.*-Foo.Bar","Foo.Bar"));
 let mut u=UnitTest::new();
 u.add_test("Foo","Bar",Box::new(||TestOutcome::Passed));
 u.add_test("Foo","DISABLED_Baz",Box::new(||TestOutcome::Failed("x".into())));
 assert_eq!(u.run(),0);assert_eq!(u.total_test_count(),2);}}

impl UnitTest{
 pub fn successful_test_count(&self,results:&[TestOutcome])->usize{
  results.iter().filter(|o|matches!(o,TestOutcome::Passed)).count()}
 pub fn failed_test_count(&self,results:&[TestOutcome])->usize{
  results.iter().filter(|o|matches!(o,TestOutcome::Failed(_))).count()}
 pub fn skipped_test_count(&self,results:&[TestOutcome])->usize{
  results.iter().filter(|o|matches!(o,TestOutcome::Skipped(_))).count()}
 pub fn test_suite_count(&self)->usize{self.suites.len()}
 pub fn find_suite(&self,name:&str)->Option<&TestSuite>{self.suites.iter().find(|s|s.name==name)}
}
pub fn shuffle_indices(n:usize,seed:u64)->Vec<usize>{
 let mut idx:Vec<usize>=(0..n).collect(); let mut s=seed.max(1);
 for i in (1..n).rev(){s=s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
  idx.swap(i,(s>>33) as usize%(i+1));} idx}
pub fn color_enabled(color_flag:&str,is_tty:bool)->bool{
 match color_flag{"yes"|"true"|"1"=>true,"no"|"false"|"0"=>false,_=>is_tty}}
pub fn format_elapsed(ms:u64)->String{format!("({} ms total)",ms)}
pub fn summary_line(passed:usize,failed:usize,skipped:usize)->String{
 format!("[==========] {} tests ran. {} passed, {} failed, {} skipped.",
  passed+failed+skipped,passed,failed,skipped)}
pub struct AssertionException{pub message:String}
impl std::fmt::Display for AssertionException{
 fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{}",self.message)}}
impl std::fmt::Debug for AssertionException{
 fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"AssertionException({:?})",self.message)}}
impl std::error::Error for AssertionException{}
