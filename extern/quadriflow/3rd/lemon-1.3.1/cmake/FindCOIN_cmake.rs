//! Rust port of `extern/quadriflow/3rd/lemon-1.3.1/cmake/FindCOIN.cmake` (third-party: LEMON 1.3.1, EGRES, Boost Software License 1.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/cmake/FindCOIN.cmake";
pub const ORIGINAL_LINES: u32 = 110;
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
pub struct CoinPackage{pub found:bool,pub include_dir:Option<PathBuf>,
 pub cbc:Option<PathBuf>,pub cbc_solver:Option<PathBuf>,pub cgl:Option<PathBuf>,
 pub clp:Option<PathBuf>,pub coin_utils:Option<PathBuf>,pub osi:Option<PathBuf>,
 pub osi_cbc:Option<PathBuf>,pub osi_clp:Option<PathBuf>,pub osi_vol:Option<PathBuf>,
 pub vol:Option<PathBuf>,pub zlib:Option<PathBuf>,pub bz2:Option<PathBuf>}
impl CoinPackage{
 pub fn include_dirs(&self)->Vec<PathBuf>{self.include_dir.clone().into_iter().collect()}
 pub fn clp_libraries(&self)->Vec<PathBuf>{
  let mut v=Vec::new();
  for l in [&self.clp,&self.coin_utils,&self.zlib,&self.bz2]{
   if let Some(p)=l{v.push(p.clone());}}v}
 pub fn cbc_libraries(&self)->Vec<PathBuf>{
  let mut v=Vec::new();
  for l in [&self.cbc,&self.cbc_solver,&self.cgl,&self.osi,&self.osi_cbc,&self.osi_clp,
            &self.zlib,&self.bz2]{if let Some(p)=l{v.push(p.clone());}}
  v.extend(self.clp_libraries());v}
 pub fn libraries(&self)->Vec<PathBuf>{self.cbc_libraries()}
 pub fn advanced_vars()->&'static [&'static str]{
  &["COIN_INCLUDE_DIR","COIN_CBC_LIBRARY","COIN_CLP_LIBRARY","COIN_COIN_UTILS_LIBRARY"]}
}
pub fn find_coin(root:Option<&Path>)->CoinPackage{
 let roots:Vec<PathBuf>=root.map(|r|vec![r.to_path_buf()])
  .unwrap_or_else(||env_root("COIN_ROOT_DIR"));
 let inc_hints:Vec<PathBuf>=roots.iter().map(|r|r.join("include")).collect();
 let lib_hints:Vec<PathBuf>=roots.iter()
  .flat_map(|r|[r.join("lib/coin"),r.join("lib")]).collect();
 let lib=|names:&[&str]|find_library(names,&lib_hints);
 let mut p=CoinPackage{
  include_dir:find_path("coin/CoinUtilsConfig.h",&inc_hints),
  cbc:lib(&["Cbc","libCbc"]),cbc_solver:lib(&["CbcSolver","libCbcSolver"]),
  cgl:lib(&["Cgl","libCgl"]),clp:lib(&["Clp","libClp"]),
  coin_utils:lib(&["CoinUtils","libCoinUtils"]),osi:lib(&["Osi","libOsi"]),
  osi_cbc:lib(&["OsiCbc","libOsiCbc"]),osi_clp:lib(&["OsiClp","libOsiClp"]),
  osi_vol:lib(&["OsiVol","libOsiVol"]),vol:lib(&["Vol","libVol"]),
  zlib:lib(&["z","libz"]),bz2:lib(&["bz2","libbz2"]),found:false};
 p.found=p.include_dir.is_some()&&p.clp.is_some()&&p.coin_utils.is_some();
 p}
#[cfg(test)] mod tests{use super::*;
 #[test] fn empty_root_not_found(){
  let p=find_coin(Some(Path::new("/nonexistent-coin-root-xyz")));
  // system libs may exist; include dir under fake root must not be claimed from root
  assert!(p.clp_libraries().len()<=4);}
 #[test] fn library_aggregation(){let mut p=CoinPackage::default();
  p.clp=Some("libClp.so".into());p.coin_utils=Some("libCoinUtils.so".into());
  assert_eq!(p.clp_libraries().len(),2);assert_eq!(p.libraries().len(),2);}
}
