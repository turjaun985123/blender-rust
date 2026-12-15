//! Rust port of `extern/quadriflow/3rd/lemon-1.3.1/cmake/FindGLPK.cmake` (third-party: LEMON 1.3.1, EGRES, Boost Software License 1.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/cmake/FindGLPK.cmake";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written";

use std::path::{Path,PathBuf};
pub fn find_path(relative:&str,hints:&[PathBuf])->Option<PathBuf>{
 for h in hints{let c=h.join(relative);if c.exists(){return Some(h.clone());}}
 for base in ["/usr/include","/usr/local/include","/opt/local/include"]{
  let c=Path::new(base).join(relative);if c.exists(){return Some(PathBuf::from(base));}}
 None}
pub fn find_library(names:&[&str],hints:&[PathBuf])->Option<PathBuf>{
 let mut dirs:Vec<PathBuf>=hints.to_vec();
 for d in ["/usr/lib","/usr/local/lib","/usr/lib/x86_64-linux-gnu","/lib"]{dirs.push(PathBuf::from(d));}
 for dir in &dirs{for name in names{
  for cand in [format!("lib{name}.so"),format!("lib{name}.a"),format!("{name}.lib"),format!("lib{name}.dylib")]{
   let p=dir.join(&cand);if p.exists(){return Some(p);}}}}
 None}
pub fn env_root(var:&str)->Vec<PathBuf>{
 std::env::var_os(var).map(|v|vec![PathBuf::from(v)]).unwrap_or_default()}

#[derive(Clone,Debug,Default)]
pub struct GlpkPackage{pub found:bool,pub include_dir:Option<PathBuf>,
 pub library:Option<PathBuf>,pub version:Option<(u32,u32)>,pub proper_version:bool}
impl GlpkPackage{
 pub fn include_dirs(&self)->Vec<PathBuf>{self.include_dir.clone().into_iter().collect()}
 pub fn libraries(&self)->Vec<PathBuf>{self.library.clone().into_iter().collect()}
 pub fn version_string(&self)->Option<String>{self.version.map(|(a,b)|format!("{a}.{b}"))}
}
pub fn parse_glpk_version(header:&str)->Option<(u32,u32)>{
 let grab=|key:&str|->Option<u32>{
  for line in header.lines(){
   if line.contains(key){
    return line.split_whitespace().last()?.parse().ok();}}
  None};
 Some((grab("GLP_MAJOR_VERSION")?,grab("GLP_MINOR_VERSION")?))}
pub fn version_satisfies(found:(u32,u32),requested:Option<(u32,u32)>)->bool{
 match requested{None=>true,
  Some((maj,min))=>found.0*100+found.1>=maj*100+min}}
pub fn find_glpk(requested:Option<(u32,u32)>)->GlpkPackage{
 let include_dir=find_path("glpk.h",&[]);
 let library=find_library(&["glpk"],&[]);
 let version=include_dir.as_ref()
  .and_then(|d|std::fs::read_to_string(d.join("glpk.h")).ok())
  .and_then(|h|parse_glpk_version(&h));
 let proper=version.map_or(requested.is_none(),|v|version_satisfies(v,requested));
 let found=include_dir.is_some()&&library.is_some()&&proper;
 GlpkPackage{found,include_dir,library,version,proper_version:proper}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn parse_version(){let h="#define GLP_MAJOR_VERSION 4\n#define GLP_MINOR_VERSION 65\n";
  assert_eq!(parse_glpk_version(h),Some((4,65)));}
 #[test] fn version_check(){assert!(version_satisfies((4,65),Some((4,33))));
  assert!(!version_satisfies((4,20),Some((4,33))));assert!(version_satisfies((1,0),None));}
}
