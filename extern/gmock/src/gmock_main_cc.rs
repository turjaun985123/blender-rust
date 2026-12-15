//! Port of upstream Blender file `extern/gmock/src/gmock_main.cc` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 73 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gmock/src/gmock_main.cc";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written";

//! gmock_main: InitGoogleMock + RUN_ALL_TESTS entry point analogue.
#[derive(Clone,Debug,Default)] pub struct MainConfig{pub verbose:String,pub filter:String}
pub fn parse_main_args(args:&[String])->MainConfig{
 let mut c=MainConfig::default();
 for a in args{
  if let Some(v)=a.strip_prefix("--gmock_verbose="){c.verbose=v.into();}
  if let Some(v)=a.strip_prefix("--gtest_filter="){c.filter=v.into();} }
 c}
/// Returns process exit code: 0 iff all `results` passed.
pub fn run_all_tests(results:&[bool])->i32{if results.iter().all(|&r|r){0}else{1}}
pub fn main_exit_code(args:&[String],results:&[bool])->i32{let _=parse_main_args(args);run_all_tests(results)}
#[cfg(test)] mod tests{use super::*;#[test]fn main_code(){assert_eq!(run_all_tests(&[true,true]),0);assert_eq!(run_all_tests(&[true,false]),1);}}
