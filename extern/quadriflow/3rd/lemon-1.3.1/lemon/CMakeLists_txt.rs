//! Rust port of `extern/quadriflow/3rd/lemon-1.3.1/lemon/CMakeLists.txt` (third-party: LEMON 1.3.1, EGRES, Boost Software License 1.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 90;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default)]
pub struct SolverSupport{pub glpk:bool,pub cplex:bool,pub clp:bool,pub cbc:bool,pub soplex:bool}
pub const BASE_SOURCES:&[&str]=&["arg_parser.cc","base.cc","color.cc","lp_base.cc",
 "lp_skeleton.cc","random.cc","bits/windows.cc"];
pub fn lemon_sources(s:&SolverSupport)->Vec<&'static str>{
 let mut v:Vec<&'static str>=BASE_SOURCES.to_vec();
 if s.glpk{v.push("glpk.cc");}
 if s.cplex{v.push("cplex.cc");}
 if s.clp{v.push("clp.cc");}
 if s.cbc{v.push("cbc.cc");}
 if s.soplex{v.push("soplex.cc");}
 v}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct LibraryTarget{pub name:String,pub output_name:String,pub version:String,
 pub soversion:String,pub sources:Vec<String>,pub include_dirs:Vec<String>,
 pub link_libraries:Vec<String>}
pub fn library_target(version:&str,unix:bool,s:&SolverSupport,
                      solver_includes:&[&str],solver_libs:&[&str])->LibraryTarget{
 // UNIX renames output to `emon` so -lemon resolves to libemon via the l prefix trick.
 LibraryTarget{name:"lemon".into(),
  output_name:if unix{"emon".into()}else{"lemon".into()},
  version:version.into(),soversion:version.into(),
  sources:lemon_sources(s).iter().map(|x|x.to_string()).collect(),
  include_dirs:solver_includes.iter().map(|x|x.to_string()).collect(),
  link_libraries:solver_libs.iter().map(|x|x.to_string()).collect()}}
pub fn configure_files()->Vec<(&'static str,&'static str)>{
 vec![("config.h.in","config.h"),("lemon.pc.in","lemon.pc")]}
pub fn install_rules()->Vec<(&'static str,&'static str,&'static str)>{
 vec![("TARGETS lemon","lib","library"),
      ("DIRECTORY . bits concepts *.h","include/lemon","headers"),
      ("FILES config.h","include/lemon","headers"),
      ("FILES lemon.pc","lib/pkgconfig","")]}
pub fn windows_glpk_dlls(s:&SolverSupport)->Vec<&'static str>{
 if s.glpk{vec!["glpk.dll","libltdl3.dll","zlib1.dll"]}else{Vec::new()}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn sources_conditional(){
  assert_eq!(lemon_sources(&SolverSupport::default()).len(),7);
  let all=SolverSupport{glpk:true,cplex:true,clp:true,cbc:true,soplex:true};
  assert_eq!(lemon_sources(&all).len(),12);
  assert_eq!(windows_glpk_dlls(&all).len(),3);}
 #[test] fn unix_output_name(){
  let t=library_target("1.3.1",true,&SolverSupport::default(),&[],&[]);
  assert_eq!(t.output_name,"emon");assert_eq!(t.soversion,"1.3.1");
  assert_eq!(install_rules().len(),4);}
}
