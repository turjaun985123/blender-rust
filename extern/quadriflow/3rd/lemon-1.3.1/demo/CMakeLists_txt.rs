//! Rust port of `extern/quadriflow/3rd/lemon-1.3.1/demo/CMakeLists.txt` (third-party: LEMON 1.3.1, EGRES, Boost Software License 1.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/demo/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written";

pub const DEMOS:&[&str]=&["arg_parser_demo","graph_to_eps_demo","lgf_demo"];
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct DemoTarget{pub name:String,pub source:String,pub link_libraries:Vec<String>}
pub fn demo_targets()->Vec<DemoTarget>{
 DEMOS.iter().map(|d|DemoTarget{name:d.to_string(),source:format!("{d}.cc"),
  link_libraries:vec!["lemon".into()]}).collect()}
pub fn include_dirs(project_source:&str,project_binary:&str)->Vec<String>{
 vec![project_source.into(),project_binary.into()]}
pub fn link_dirs(project_binary:&str)->Vec<String>{vec![format!("{project_binary}/lemon")]}
pub fn cmake_snippet()->String{
 let mut out=format!("SET(DEMOS {})\n",DEMOS.join(" "));
 for t in demo_targets(){
  out+=&format!("ADD_EXECUTABLE({} {})\nTARGET_LINK_LIBRARIES({} {})\n",
   t.name,t.source,t.name,t.link_libraries.join(" "));}
 out}
#[cfg(test)] mod tests{use super::*;
 #[test] fn demos(){let t=demo_targets();assert_eq!(t.len(),3);
  assert_eq!(t[0].source,"arg_parser_demo.cc");
  assert!(cmake_snippet().contains("lgf_demo"));}
}
