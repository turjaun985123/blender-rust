//! Rust port of `extern/quadriflow/3rd/lemon-1.3.1/contrib/CMakeLists.txt` (third-party: LEMON 1.3.1, EGRES, Boost Software License 1.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/contrib/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written";

/// Contrib build glue: include/link dirs plus a commented executable template.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ContribSpec{pub include_dirs:Vec<String>,pub link_dirs:Vec<String>,
 pub executables:Vec<(String,Vec<String>)>}
impl ContribSpec{
 pub fn new(project_source:&str,project_binary:&str)->Self{
  Self{include_dirs:vec![project_source.into(),project_binary.into()],
   link_dirs:vec![format!("{project_binary}/lemon")],executables:Vec::new()}}
 /// Uncommenting the template: ADD_EXECUTABLE(myprog myprog-main.cc) + link lemon.
 pub fn add_executable(&mut self,name:&str,sources:&[&str]){
  self.executables.push((name.into(),sources.iter().map(|s|s.to_string()).collect()));}
 pub fn cmake_snippet(&self)->String{
  let mut out=format!("INCLUDE_DIRECTORIES({})\nLINK_DIRECTORIES({})\n",
   self.include_dirs.join(" "),self.link_dirs.join(" "));
  for (name,srcs) in &self.executables{
   out+=&format!("ADD_EXECUTABLE({name} {})\nTARGET_LINK_LIBRARIES({name} lemon)\n",srcs.join(" "));}
  out}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn template(){let mut s=ContribSpec::new("/src","/bin");
  assert!(s.executables.is_empty());
  s.add_executable("myprog",&["myprog-main.cc"]);
  assert!(s.cmake_snippet().contains("TARGET_LINK_LIBRARIES(myprog lemon)"));}
}
