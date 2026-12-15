//! Rust port of `extern/quadriflow/3rd/lemon-1.3.1/cmake/FindILOG.cmake` (third-party: LEMON 1.3.1, EGRES, Boost Software License 1.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/cmake/FindILOG.cmake";
pub const ORIGINAL_LINES: u32 = 102;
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

pub const STUDIO_SUFFIXES:&[&str]=&["CPLEX_Studio126","CPLEX_Studio125","CPLEX_Studio124",
 "CPLEX_Studio123","CPLEX_Studio122","CPLEX_Studio121","CPLEX_Studio12"];
pub fn msvc_suffix(msvc_version:u32)->Option<&'static str>{
 match msvc_version{1400=>Some("x86_windows_vs2005"),1500=>Some("x86_windows_vs2008"),
  1600=>Some("x86_windows_vs2010"),_=>None}}
#[derive(Clone,Debug,Default)]
pub struct IlogPackage{pub found:bool,pub root_dir:Option<PathBuf>,
 pub cplex_include_dir:Option<PathBuf>,pub concert_include_dir:Option<PathBuf>,
 pub cplex_library:Option<PathBuf>,pub concert_library:Option<PathBuf>}
impl IlogPackage{
 pub fn include_dirs(&self)->Vec<PathBuf>{
  [&self.cplex_include_dir,&self.concert_include_dir].into_iter().flatten().cloned().collect()}
 pub fn libraries(&self,unix:bool)->Vec<String>{
  let mut v:Vec<String>=[&self.cplex_library,&self.concert_library].into_iter()
   .flatten().map(|p|p.display().to_string()).collect();
  if unix{v.push("m".into());v.push("pthread".into());}v}
 pub fn advanced_vars()->&'static [&'static str]{
  &["ILOG_CPLEX_LIBRARY","ILOG_CPLEX_INCLUDE_DIR","ILOG_CPLEX_DLL",
    "ILOG_CONCERT_LIBRARY","ILOG_CONCERT_INCLUDE_DIR","ILOG_CONCERT_DLL"]}
}
pub fn root_candidates()->Vec<PathBuf>{
 let mut v:Vec<PathBuf>=["/opt/ibm/ILOG","/usr/local/ibm/ILOG","/usr/local/ILOG",
  "/usr/local/ilog","C:/Program Files/IBM/ILOG"].iter().map(PathBuf::from).collect();
 if let Some(home)=std::env::var_os("HOME"){
  for s in ["ILOG",".local/ILOG","ibm/ILOG",".local/ibm/ILOG"]{
   v.push(PathBuf::from(&home).join(s));}}
 v}
pub fn find_ilog_root(candidates:&[PathBuf])->Option<PathBuf>{
 for base in candidates{
  if base.join("cplex").exists(){return Some(base.clone());}
  for s in STUDIO_SUFFIXES{let c=base.join(s);
   if c.join("cplex").exists(){return Some(c);}}}
 None}
pub fn find_ilog()->IlogPackage{
 let root=find_ilog_root(&root_candidates());
 let (mut cplex_inc,mut concert_inc,mut cplex_lib,mut concert_lib)=(None,None,None,None);
 if let Some(r)=&root{
  cplex_inc=find_path("ilcplex/cplex.h",&[r.join("cplex/include")]);
  concert_inc=find_path("ilconcert/ilobasic.h",&[r.join("concert/include")]);
  let lib_hints=vec![r.join("cplex/lib"),r.join("concert/lib")];
  cplex_lib=find_library(&["cplex"],&lib_hints);
  concert_lib=find_library(&["concert"],&lib_hints);}
 let found=cplex_lib.is_some()&&cplex_inc.is_some();
 IlogPackage{found,root_dir:root,cplex_include_dir:cplex_inc,
  concert_include_dir:concert_inc,cplex_library:cplex_lib,concert_library:concert_lib}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn msvc_map(){assert_eq!(msvc_suffix(1600),Some("x86_windows_vs2010"));
  assert_eq!(msvc_suffix(9999),None);}
 #[test] fn root_missing(){assert!(find_ilog_root(&[PathBuf::from("/nonexistent-ilog-xyz")]).is_none());}
 #[test] fn unix_libs(){let mut p=IlogPackage::default();
  p.cplex_library=Some("libcplex.a".into());
  assert_eq!(p.libraries(true),vec!["libcplex.a","m","pthread"]);}
}
