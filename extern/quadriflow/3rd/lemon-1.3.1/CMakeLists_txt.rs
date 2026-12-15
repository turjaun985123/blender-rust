//! Rust port of `extern/quadriflow/3rd/lemon-1.3.1/CMakeLists.txt` (third-party: LEMON 1.3.1, EGRES, Boost Software License 1.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 373;
pub const STATUS: &str = "written-partial: CPack packaging, Doxygen/doc and compiler-flag probing bodies unported";

/// Top-level LEMON build configuration logic.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Solver{Glpk,Cplex,Clp,Cbc,Soplex}
#[derive(Clone,Debug)]
pub struct LemonConfig{
 pub version:String,pub build_type:String,pub module_path:String,
 pub enable_glpk:bool,pub enable_ilog:bool,pub enable_coin:bool,pub enable_soplex:bool,
 pub have_glpk:bool,pub have_cplex:bool,pub have_clp:bool,pub have_cbc:bool,pub have_soplex:bool,
 pub default_lp:Option<Solver>,pub default_mip:Option<Solver>,
 pub build_demo:bool,pub build_tools:bool,pub build_test:bool,pub build_doc:bool,
 pub have_doxygen:bool,pub have_ghostscript:bool,pub long_long_size:usize,
}
impl Default for LemonConfig{
 fn default()->Self{Self{version:"1.3.1".into(),build_type:"Release".into(),
  module_path:"cmake".into(),enable_glpk:true,enable_ilog:true,enable_coin:true,
  enable_soplex:true,have_glpk:false,have_cplex:false,have_clp:false,have_cbc:false,
  have_soplex:false,default_lp:None,default_mip:None,build_demo:true,build_tools:true,
  build_test:true,build_doc:false,have_doxygen:false,have_ghostscript:false,
  long_long_size:8}}}
impl LemonConfig{
 pub fn cmake_minimum()->(u32,u32){(3,10)}
 pub fn project_version(&self)->&str{&self.version}
 pub fn have_lp(&self)->bool{self.have_glpk||self.have_cplex||self.have_clp||self.have_soplex}
 pub fn have_mip(&self)->bool{self.have_glpk||self.have_cplex||self.have_cbc}
 /// Solver preference order used when picking defaults.
 pub fn resolve_defaults(&mut self){
  if self.default_lp.is_none(){
   self.default_lp=[(self.have_cplex,Solver::Cplex),(self.have_glpk,Solver::Glpk),
    (self.have_clp,Solver::Clp),(self.have_soplex,Solver::Soplex)]
    .into_iter().find(|(h,_)|*h).map(|(_,s)|s);}
  if self.default_mip.is_none(){
   self.default_mip=[(self.have_cplex,Solver::Cplex),(self.have_cbc,Solver::Cbc),
    (self.have_glpk,Solver::Glpk)].into_iter().find(|(h,_)|*h).map(|(_,s)|s);}}
 pub fn subdirectories(&self)->Vec<&'static str>{
  let mut v=vec!["lemon","contrib"];
  if self.build_demo{v.push("demo");}
  if self.build_tools{v.push("tools");}
  if self.build_doc&&self.have_doxygen{v.push("doc");}
  if self.build_test{v.push("test");}
  v}
 pub fn configurations(&self)->Vec<&'static str>{
  vec!["Debug","Release","RelWithDebInfo","MinSizeRel","Maintainer"]}
 pub fn warning_flags(&self,gnu:bool,msvc:bool)->&'static str{
  if gnu{"-Wall -Wextra"}else if msvc{"/W4"}else{""}}
 pub fn config_h_defines(&self)->Vec<String>{
  let mut v=vec![format!("#define LEMON_VERSION \"{}\"",self.version)];
  for (name,on) in [("LEMON_HAVE_GLPK",self.have_glpk),("LEMON_HAVE_CPLEX",self.have_cplex),
   ("LEMON_HAVE_CLP",self.have_clp),("LEMON_HAVE_CBC",self.have_cbc),
   ("LEMON_HAVE_SOPLEX",self.have_soplex),("LEMON_HAVE_LP",self.have_lp()),
   ("LEMON_HAVE_MIP",self.have_mip())]{
   if on{v.push(format!("#define {name} 1"));}else{v.push(format!("/* #undef {name} */"));}}
  v}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults_pick_cplex(){let mut c=LemonConfig::default();
  c.have_glpk=true;c.have_cplex=true;c.resolve_defaults();
  assert_eq!(c.default_lp,Some(Solver::Cplex));assert!(c.have_mip());
  assert!(c.subdirectories().contains(&"lemon"));}
 #[test] fn no_solver_no_lp(){let c=LemonConfig::default();assert!(!c.have_lp());
  assert!(c.config_h_defines().iter().any(|d|d.contains("undef LEMON_HAVE_LP")));}
}
