//! Port of upstream Blender file `extern/gtest/include/gtest/gtest-typed-test.h` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 335 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/gtest-typed-test.h";
pub const ORIGINAL_LINES: u32 = 335;
pub const STATUS: &str = "written-partial: TYPED_TEST_SUITE macro type-list registration simplified to name lists";

#[derive(Clone,Debug)] pub struct TypedTestSuite{
 pub suite_name:String,pub type_names:Vec<String>,pub test_names:Vec<String> }
impl TypedTestSuite{
 pub fn new(suite:&str,types:Vec<String>)->Self{
  Self{suite_name:suite.into(),type_names:types,test_names:vec![]}}
 pub fn register_test(&mut self,name:&str){self.test_names.push(name.into());}
 /// Expanded names: Suite/TypeIndex.Test for each type x test.
 pub fn expanded_names(&self)->Vec<String>{
  let mut out=Vec::new();
  for (i,_t) in self.type_names.iter().enumerate(){
   for test in &self.test_names{out.push(format!("{}/{}.{}",self.suite_name,i,test));}}
  out}
 pub fn count(&self)->usize{self.type_names.len()*self.test_names.len()}}
pub fn types(names:&[&str])->Vec<String>{names.iter().map(|s|s.to_string()).collect()}
#[cfg(test)] mod tests{use super::*;#[test]fn typed(){
 let mut s=TypedTestSuite::new("Foo",types(&["int","float"]));
 s.register_test("Bar");s.register_test("Baz");
 assert_eq!(s.count(),4);assert_eq!(s.expanded_names()[0],"Foo/0.Bar");}}
