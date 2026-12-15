//! Build rules for the three LEMON tools and their install component.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/tools/CMakeLists.txt` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES); no licence header in original CMake file.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/tools/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written";
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ToolTarget{pub name:&'static str,pub source:&'static str,
 pub link_library:&'static str}
pub const INCLUDE_DIRECTORIES:[&str;2]=
 ["${PROJECT_SOURCE_DIR}","${PROJECT_BINARY_DIR}"];
pub const LINK_DIRECTORIES:[&str;1]=["${PROJECT_BINARY_DIR}/lemon"];
pub const EXECUTABLES:[ToolTarget;3]=[
 ToolTarget{name:"lgf-gen",source:"lgf-gen.cc",link_library:"lemon"},
 ToolTarget{name:"dimacs-to-lgf",source:"dimacs-to-lgf.cc",link_library:"lemon"},
 ToolTarget{name:"dimacs-solver",source:"dimacs-solver.cc",link_library:"lemon"}];
pub const INSTALL_COMPONENT:&str="bin";
pub const INSTALL_DESTINATION:&str="bin";
/// Installed additionally on non-Windows platforms.
pub const NON_WINDOWS_PROGRAMS:[&str;1]=
 ["${CMAKE_CURRENT_SOURCE_DIR}/lemon-0.x-to-1.x.sh"];
pub fn render_cmake()->String{
 let mut s=String::new();
 s.push_str("INCLUDE_DIRECTORIES(\n");
 for d in INCLUDE_DIRECTORIES{s.push_str(&format!("  {d}\n"));}
 s.push_str(")\n\nLINK_DIRECTORIES(\n");
 for d in LINK_DIRECTORIES{s.push_str(&format!("  {d}\n"));}
 s.push_str(")\n\n");
 for t in EXECUTABLES{
  s.push_str(&format!("ADD_EXECUTABLE({} {})\n",t.name,t.source));
  s.push_str(&format!("TARGET_LINK_LIBRARIES({} {})\n\n",t.name,t.link_library));}
 s.push_str("INSTALL(\n  TARGETS");
 for t in EXECUTABLES{s.push(' ');s.push_str(t.name);}
 s.push_str(&format!("\n  RUNTIME DESTINATION {INSTALL_DESTINATION}\n"));
 s.push_str(&format!("  COMPONENT {INSTALL_COMPONENT}\n)\n\n"));
 s.push_str("IF(NOT WIN32)\n  INSTALL(\n    PROGRAMS ");
 s.push_str(NON_WINDOWS_PROGRAMS[0]);
 s.push_str(&format!("\n    DESTINATION {INSTALL_DESTINATION}\n"));
 s.push_str(&format!("    COMPONENT {INSTALL_COMPONENT}\n  )\nENDIF()\n"));
 s}
#[cfg(test)]mod tests{use super::*;
 #[test]fn cmake(){let s=render_cmake();
  assert!(s.contains("ADD_EXECUTABLE(lgf-gen lgf-gen.cc)"));
  assert!(s.contains("ADD_EXECUTABLE(dimacs-solver dimacs-solver.cc)"));
  assert!(s.contains("IF(NOT WIN32)"));}}
