//! Bridge port of `source/blender/python/generic/CMakeLists.txt`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written";


//! Build description for the `bf_python_ext` library, as data.
pub const LIBRARY_NAME:&str="bf_python_ext";
pub const INCLUDE_DIRS:[&str;2]=[".","../../makesrna"];
pub const SOURCES:[&str;9]=["bl_math_py_api.cc","blf_py_api.cc","bpy_threads.cc","idprop_py_api.cc","idprop_py_ui_api.cc","imbuf_py_api.cc","py_capi_rna.cc","py_capi_utils.cc","python_compat.cc"];
pub const HEADERS:[&str;9]=["bl_math_py_api.hh","blf_py_api.hh","idprop_py_api.hh","idprop_py_ui_api.hh","imbuf_py_api.hh","py_capi_rna.hh","py_capi_utils.hh","python_compat.hh","python_utildefines.hh"];
pub const LINK_LIBS:[&str;8]=["bf::blenkernel","bf::blenlib","bf::dna","bf::gpu","bf::intern::clog","bf::intern::guardedalloc","bf::dependencies::optional::python","bf::dependencies::epoxy"];
/// `WITH_PYTHON_MODULE` adds a compile definition when enabled.
pub fn compile_definitions(with_python_module:bool)->Vec<&'static str>{if with_python_module{vec!["WITH_PYTHON_MODULE"]}else{Vec::new()}}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct LibraryDef{pub name:&'static str,pub sources:Vec<&'static str>,pub includes:&'static [&'static str],pub libs:&'static [&'static str],pub definitions:Vec<&'static str>}
pub fn library_def(with_python_module:bool)->LibraryDef{
    let mut sources=SOURCES.to_vec();sources.extend(HEADERS);
    LibraryDef{name:LIBRARY_NAME,sources,includes:&INCLUDE_DIRS,libs:&LINK_LIBS,definitions:compile_definitions(with_python_module)}
}
#[cfg(test)] mod tests{use super::*;#[test]fn def(){let d=library_def(true);assert_eq!(d.sources.len(),18);assert_eq!(d.definitions,vec!["WITH_PYTHON_MODULE"]);assert!(library_def(false).definitions.is_empty());}}
