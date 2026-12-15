//! check(rc,msg) test utility: reports file:line and aborts on failure.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/test_tools.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/test_tools.h";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written";
/// If `rc` is false, writes `file:line: error: msg` and aborts — the Rust
/// form returns the formatted error; `check_or_abort` mirrors abort().
pub fn check(rc:bool,file:&str,line:u32,msg:&str)->Result<(),String>{
 if rc{Ok(())}else{Err(format!("{file}:{line}: error: {msg}"))}}
pub fn check_or_abort(rc:bool,file:&str,line:u32,msg:&str){
 if let Err(e)=check(rc,file,line,msg){eprintln!("{e}");std::process::abort();}}
#[macro_export]
macro_rules! lemon_check{
 ($rc:expr,$msg:expr)=>{{
  if !($rc){eprintln!("{}:{}: error: {}",file!(),line!(),$msg);
   std::process::abort();}}}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn check_semantics(){
  assert!(check(true,file!(),line!(),"ok").is_ok());
  let e=check(false,"file_name.cc",123,"This is obviously false.").unwrap_err();
  assert_eq!(e,"file_name.cc:123: error: This is obviously false.");}}
