//! Port of upstream Blender file `extern/gtest/include/gtest/gtest_prod.h` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 60 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/gtest_prod.h";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written";

//! FRIEND_TEST / GTEST_ALLOW_UNINSTANTIATED_PARAMETERIZED_TEST analogues:
//! in Rust, test access is via pub(crate)/#[cfg(test)] visibility, so these
//! record the intended friend declarations as data.
#[derive(Clone,Debug,PartialEq,Eq)] pub struct FriendTest{pub test_case_name:&'static str,pub test_name:&'static str}
pub const fn friend_test(case:&'static str,name:&'static str)->FriendTest{FriendTest{test_case_name:case,test_name:name}}
impl FriendTest{pub fn full_name(&self)->String{format!("{}.{}",self.test_case_name,self.test_name)}}
#[derive(Clone,Debug)] pub struct AllowUninstantiated{pub test_suite_name:&'static str}
pub const fn allow_uninstantiated(suite:&'static str)->AllowUninstantiated{AllowUninstantiated{test_suite_name:suite}}
#[cfg(test)] mod tests{use super::*;#[test]fn prod(){assert_eq!(friend_test("Foo","Bar").full_name(),"Foo.Bar");}}
