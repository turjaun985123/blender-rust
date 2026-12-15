//! Build description for bf_intern_mantaflow as data.
//! Write-only conversion; not built or tested (standing order).
pub const ORIGINAL_PATH: &str = "intern/mantaflow/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written";

pub const LIBRARY: &str = "bf_intern_mantaflow";
pub const INCLUDE_DIRS: &[&str] = &["extern", "intern/strings"];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &["../../extern/mantaflow/helper/util", "../../extern/mantaflow/helper/pwrapper", "../../extern/mantaflow/preprocessed"];
pub const SOURCES: &[&str] = &["intern/manta_python_API.cpp","intern/manta_fluid_API.cpp","intern/MANTA_main.cpp","extern/manta_python_API.h","extern/manta_fluid_API.h","intern/MANTA_main.h","intern/strings/fluid_script.h","intern/strings/smoke_script.h","intern/strings/liquid_script.h"];
pub const LIBRARIES: &[&str] = &["bf::blenlib","bf::dna","bf::intern::guardedalloc","bf::dependencies::optional::openvdb","bf::dependencies::optional::tbb","extern_mantaflow","bf::dependencies::optional::python","bf::dependencies::zlib"];
/// Defines: WITH_FLUID=1 always, OPENVDB 1/0, WITH_PYTHON always (Python required).
pub fn defines(with_openvdb: bool) -> Vec<&'static str> { vec!["WITH_FLUID=1", if with_openvdb {"OPENVDB=1"} else {"OPENVDB=0"}, "WITH_PYTHON"] }
/// On Windows the /w34100 suppression is removed (extern headers warn C4100).
pub fn removed_cxx_flags(windows: bool) -> &'static [&'static str] { if windows {&["/w34100"]} else {&[]} }
#[cfg(test)] mod tests { use super::*; #[test] fn t(){ assert_eq!(SOURCES.len(),9); assert_eq!(defines(false)[1],"OPENVDB=0"); assert!(removed_cxx_flags(true).len()==1); } }
