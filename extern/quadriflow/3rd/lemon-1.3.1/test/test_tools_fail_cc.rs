//! check(false) must fail: the failing behaviour is the expected behaviour.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/test_tools_fail.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/test_tools_fail.cc";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";
/// Port of the check() macro semantics: false yields an error carrying
/// file/line/message instead of aborting (so it is testable).
pub fn check(rc:bool,msg:&str)->Result<(),String>{
 if rc{Ok(())}else{Err(format!("test_tools_fail.cc: error: {msg}"))}}
pub fn run()->Result<(),String>{
 check(false,"Don't panic. Failing is the right behaviour here.")}
pub fn main()->i32{match run(){Ok(())=>0,Err(e)=>{eprintln!("{e}");1}}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn fails_as_expected(){assert!(run().is_err());assert_eq!(main(),1);}}
