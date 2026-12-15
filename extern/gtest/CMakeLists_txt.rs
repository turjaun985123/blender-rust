//! Port of upstream Blender file `extern/gtest/CMakeLists.txt` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 65 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gtest/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 65;
pub const STATUS: &str = "written";

//! Build description data (CMakeLists.txt): targets and options.
pub const PROJECT_NAME:&str="googletest-distribution";
pub const CMAKE_MINIMUM_REQUIRED:&str="3.13";
#[derive(Clone,Debug)] pub struct CmakeOption{pub name:&'static str,pub description:&'static str,pub default:bool}
pub const OPTIONS:&[CmakeOption]=&[
 CmakeOption{name:"BUILD_GMOCK",description:"Builds the googlemock subproject",default:true},
 CmakeOption{name:"INSTALL_GTEST",description:"Enable installation of googletest",default:true},
 CmakeOption{name:"gtest_force_shared_crt",description:"Use shared (DLL) run-time lib",default:false},
 CmakeOption{name:"gtest_build_tests",description:"Build all of gtest's own tests",default:false},
 CmakeOption{name:"gtest_build_samples",description:"Build gtest's sample programs",default:false},
 CmakeOption{name:"gtest_disable_pthreads",description:"Disable uses of pthreads",default:false},
 CmakeOption{name:"gtest_hide_internal_symbols",description:"Build gtest with internal symbols hidden",default:false}];
pub const SUBDIRECTORIES:&[&str]=&["googletest","googlemock"];
pub fn default_option(name:&str)->Option<bool>{OPTIONS.iter().find(|o|o.name==name).map(|o|o.default)}
pub fn enabled_subdirectories(build_gmock:bool)->Vec<&'static str>{
 if build_gmock{SUBDIRECTORIES.to_vec()}else{vec!["googletest"]}}
#[cfg(test)] mod tests{use super::*;#[test]fn cmake(){assert_eq!(default_option("BUILD_GMOCK"),Some(true));assert_eq!(enabled_subdirectories(false).len(),1);}}
