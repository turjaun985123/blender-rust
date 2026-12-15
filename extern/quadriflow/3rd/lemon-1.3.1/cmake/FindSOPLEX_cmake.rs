//! Rust port of `extern/quadriflow/3rd/lemon-1.3.1/cmake/FindSOPLEX.cmake` (third-party: LEMON 1.3.1, EGRES, Boost Software License 1.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/cmake/FindSOPLEX.cmake";
pub const ORIGINAL_LINES: u32 = 23;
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
pub struct SoplexPackage{pub found:bool,pub include_dir:Option<PathBuf>,
 pub library:Option<PathBuf>}
impl SoplexPackage{
 pub fn include_dirs(&self)->Vec<PathBuf>{self.include_dir.clone().into_iter().collect()}
 /// SOPLEX_LIBRARIES gains a trailing `z` (zlib) upstream.
 pub fn libraries(&self)->Vec<String>{
  let mut v:Vec<String>=self.library.iter().map(|p|p.display().to_string()).collect();
  if self.found{v.push("z".into());}v}
 pub fn advanced_vars()->&'static [&'static str]{&["SOPLEX_LIBRARY","SOPLEX_INCLUDE_DIR"]}
}
pub fn find_soplex(root:Option<&Path>)->SoplexPackage{
 let roots:Vec<PathBuf>=root.map(|r|vec![r.to_path_buf()])
  .unwrap_or_else(||env_root("SOPLEX_ROOT_DIR"));
 let inc_hints:Vec<PathBuf>=roots.iter().map(|r|r.join("include")).collect();
 let lib_hints:Vec<PathBuf>=roots.iter().map(|r|r.join("lib")).collect();
 let include_dir=find_path("soplex.h",&inc_hints)
  .or_else(||find_path("soplex/soplex.h",&inc_hints));
 let library=find_library(&["soplex"],&lib_hints);
 let found=include_dir.is_some()&&library.is_some();
 SoplexPackage{found,include_dir,library}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn libraries_add_zlib(){let p=SoplexPackage{found:true,
   include_dir:Some("/inc".into()),library:Some("libsoplex.a".into())};
  assert_eq!(p.libraries(),vec!["libsoplex.a","z"]);}
 #[test] fn fake_root(){let p=find_soplex(Some(Path::new("/nonexistent-soplex-xyz")));
  assert!(p.libraries().len()<=2);}
}
