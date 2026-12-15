//! Rust port of `extern/quadriflow/3rd/lemon-1.3.1/cmake/FindGhostscript.cmake` (third-party: LEMON 1.3.1, EGRES, Boost Software License 1.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/cmake/FindGhostscript.cmake";
pub const ORIGINAL_LINES: u32 = 10;
pub const STATUS: &str = "written";

use std::path::PathBuf;
pub const NAMES:&[&str]=&["gs","gswin32c"];
pub const PATH_SUFFIXES:&[&str]=&["gs8.61/bin","gs8.62/bin","gs8.63/bin","gs8.64/bin","gs8.65/bin"];
#[derive(Clone,Debug,Default)]
pub struct GhostscriptPackage{pub found:bool,pub executable:Option<PathBuf>}
pub fn candidate_dirs()->Vec<PathBuf>{
 let mut v:Vec<PathBuf>=std::env::var_os("PATH")
  .map(|p|std::env::split_paths(&p).collect()).unwrap_or_default();
 if let Some(pf)=std::env::var_os("ProgramFiles"){
  for s in PATH_SUFFIXES{v.push(PathBuf::from(&pf).join("gs").join(s));}}
 v}
pub fn find_ghostscript_in(dirs:&[PathBuf])->GhostscriptPackage{
 for dir in dirs{for name in NAMES{
  for cand in [dir.join(name),dir.join(format!("{name}.exe"))]{
   if cand.is_file(){return GhostscriptPackage{found:true,executable:Some(cand)};}}}}
 GhostscriptPackage::default()}
pub fn find_ghostscript()->GhostscriptPackage{find_ghostscript_in(&candidate_dirs())}
#[cfg(test)] mod tests{use super::*;
 #[test] fn not_found_in_empty(){let p=find_ghostscript_in(&[PathBuf::from("/nonexistent-gs-xyz")]);
  assert!(!p.found);assert!(p.executable.is_none());}
 #[test] fn names(){assert_eq!(NAMES[0],"gs");assert_eq!(PATH_SUFFIXES.len(),5);}
}
